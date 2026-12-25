//! What Mazu keeps. Plain files hold the work. SQLite holds usage, search and the GitHub cache, and can be rebuilt.
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub path: String,
    pub repo: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// A held tool call. Someone is waiting on it, so it dies with the process.
    Gate,
    /// An ensemble passed its checks and wants a yes.
    End,
    /// An ensemble hit a limit.
    More,
    /// The lead asked something.
    Lead,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Ask {
    pub id: String,
    pub kind: Kind,
    pub who: String,
    pub q: String,
    pub why: String,
    pub yes: String,
    pub no: String,
    pub file: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Work,
    Check,
    Decide,
    Done,
    Stopped,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Run {
    pub ensemble: String,
    pub number: u32,
    pub task: String,
    pub phase: Phase,
    pub round: u32,
    pub rounds: u32,
    pub seconds: u64,
    pub seconds_allowed: u64,
    pub tokens: u64,
    pub tokens_allowed: u64,
    pub summary: String,
    pub findings: String,
    /// The turn in this phase was cut short, so carry on instead of starting it over.
    pub resume: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Session {
    pub id: String,
    pub project: String,
    pub title: String,
    pub created: u64,
    pub updated: u64,
    pub settled: bool,
    pub asks: Vec<Ask>,
    pub run: Option<Run>,
    /// The commit the session's own branch started from.
    pub base: Option<String>,
    /// Messages the lead has not dealt with yet.
    pub pending: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Message {
    pub at: u64,
    /// "you", "mazu", or "note" for things Mazu's code did.
    pub who: String,
    pub text: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Used {
    pub at: u64,
    pub project: String,
    pub session: String,
    pub who: String,
    pub model: String,
    pub input: u64,
    pub cached: u64,
    pub output: u64,
    pub cost: f64,
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Short and unique on this machine.
pub fn new_id() -> String {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let ms = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    let mut n = ms * 16 + N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 16;
    let mut s = Vec::new();
    while n > 0 {
        s.push(b"0123456789abcdefghijklmnopqrstuvwxyz"[(n % 36) as usize]);
        n /= 36;
    }
    s.reverse();
    String::from_utf8(s).expect("ascii")
}

pub fn slug(s: &str, max: usize) -> String {
    let mut o = String::new();
    for c in s.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            o.push(c);
        } else if !o.is_empty() && !o.ends_with('-') {
            o.push('-');
        }
        if o.len() >= max {
            break;
        }
    }
    let o = o.trim_matches('-');
    if o.is_empty() { "session".into() } else { o.into() }
}

/// Write to a side file first, so a crash never leaves half a file.
pub fn write(path: &Path, text: &str) -> Result<(), String> {
    let e = |e: std::io::Error| format!("Couldn't save {}: {e}", path.display());
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(e)?;
    }
    let tmp = path.with_extension("saving");
    std::fs::write(&tmp, text).map_err(e)?;
    std::fs::rename(&tmp, path).map_err(e)
}

pub fn write_json(path: &Path, v: &impl Serialize) -> Result<(), String> {
    write(path, &serde_json::to_string_pretty(v).map_err(|e| e.to_string())?)
}

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

pub fn append(path: &Path, v: &impl Serialize) -> Result<(), String> {
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).map_err(|e| e.to_string())?;
    writeln!(f, "{}", serde_json::to_string(v).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

pub fn read_lines<T: DeserializeOwned>(path: &Path) -> Vec<T> {
    std::fs::read_to_string(path).unwrap_or_default().split('\n').filter_map(|l| serde_json::from_str(l).ok()).collect()
}

pub fn open_db(path: &Path) -> Result<(Connection, bool), String> {
    let open = || -> rusqlite::Result<(Connection, bool)> {
        let c = Connection::open(path)?;
        c.pragma_update(None, "journal_mode", "WAL")?;
        let fresh: i64 = c.query_row("SELECT count(*) FROM sqlite_master WHERE name = 'usage'", [], |r| r.get(0))?;
        c.execute_batch(
            "CREATE TABLE IF NOT EXISTS usage(at INTEGER, project TEXT, session TEXT, who TEXT, model TEXT, input INTEGER, cached INTEGER, output INTEGER, cost REAL);
             CREATE INDEX IF NOT EXISTS usage_at ON usage(at);
             CREATE TABLE IF NOT EXISTS cache(key TEXT PRIMARY KEY, at INTEGER, body TEXT);
             CREATE VIRTUAL TABLE IF NOT EXISTS chat USING fts5(session UNINDEXED, text, tokenize='porter unicode61');",
        )?;
        Ok((c, fresh == 0))
    };
    // The database only holds copies, so a damaged one is replaced and filled again from the files.
    open().or_else(|_| {
        let _ = std::fs::rename(path, path.with_extension("damaged"));
        open()
    }).map_err(|e| format!("Couldn't open {}: {e}", path.display()))
}

pub fn add_usage(c: &Connection, u: &Used) {
    let _ = c.execute(
        "INSERT INTO usage VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
        params![u.at as i64, u.project, u.session, u.who, u.model, u.input as i64, u.cached as i64, u.output as i64, u.cost],
    );
}

pub fn add_text(c: &Connection, session: &str, text: &str) {
    let _ = c.execute("INSERT INTO chat VALUES(?1,?2)", params![session, text]);
}
