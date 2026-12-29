//! What Lala keeps. Plain files hold the work. SQLite holds usage, search and the GitHub cache, and can be rebuilt.
use crate::guard::Rule;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::io::{ErrorKind, Write};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub path: String,
    pub repo: Option<String>,
    /// Pi trusts this project's own skills, plugins and MCP servers. Pi keeps the decision; this is a copy.
    #[serde(default)]
    pub trusted: bool,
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
    /// A plugin asked something. Like a held tool call, it dies with the process.
    Plugin,
    /// The lead wrote a plan and wants a yes before anyone starts.
    Plan,
    /// The lead wants to keep a fact for later sessions. Nobody waits for the answer.
    Memory,
    /// The user wants to save or share work that holds files git ignores. Nobody waits for the answer.
    Ignored,
}

impl Kind {
    /// A tool or plugin can only receive the answer while its call is still running.
    pub fn survives_restart(self) -> bool {
        match self {
            Self::Gate | Self::Plugin => false,
            Self::End | Self::More | Self::Lead | Self::Plan | Self::Memory | Self::Ignored => true,
        }
    }
}

/// How much agents may do without asking.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Every change and every command that isn't plainly reading waits for a yes.
    Ask,
    /// Risky things wait for a yes.
    #[default]
    Auto,
    /// Nobody changes anything. The lead writes a plan first.
    Plan,
    /// Agents need no permission for any step.
    Full,
}

impl Mode {
    pub fn word(self) -> &'static str {
        match self {
            Mode::Ask => "ask",
            Mode::Auto => "auto",
            Mode::Plan => "plan",
            Mode::Full => "full",
        }
    }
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
    /// Choices to pick one from, instead of yes and no.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
    /// Set when the answer is typed. It holds the text to start from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    /// Why the judge didn't let it go by itself.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// What one click could allow for good.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub always: Option<Rule>,
    /// Which files git ignores the question named, as one short string. A yes covers those and no others.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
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

/// One member of an ensemble and the name it goes by in this session.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Named {
    pub role: String,
    pub name: String,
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
    /// Hash of the report handed over in this round, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report_hash: Option<String>,
    pub findings: String,
    /// The turn in this phase was cut short, so carry on instead of starting it over.
    pub resume: bool,
    /// The session's own copy held nothing the user hadn't accepted when it started. Without this, saving always takes a yes.
    #[serde(default)]
    pub clean: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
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
    /// Missing saved ignore rules are an error once a session has had them.
    #[serde(default)]
    pub has_rules: bool,
    /// The commit the session's own copy was on after the last yes to it: the user accepted or saved the work or brought it in,
    /// or an ensemble that doesn't have to ask finished. None is the base.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agreed: Option<String>,
    /// Messages the lead has not dealt with yet.
    pub pending: Vec<Said>,
    #[serde(default, flatten)]
    pub choice: Choice,
    #[serde(default)]
    pub mode: Mode,
    #[serde(default)]
    pub pinned: bool,
    /// What the members of each ensemble are called here. One that isn't in it goes by its roles.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub crews: BTreeMap<String, Vec<Named>>,
    /// How many tokens the lead's memory holds.
    #[serde(default)]
    pub context: u64,
}

impl Session {
    /// The names of an ensemble's worker and checker. Empty means they go by their roles.
    pub fn crew(&self, ensemble: &str) -> &[Named] {
        self.crews.get(ensemble).map_or(&[], Vec::as_slice)
    }
}

/// A message for the lead, with its pictures as files in the session folder.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(from = "SaidBefore")]
pub struct Said {
    pub text: String,
    pub pictures: Vec<String>,
}

/// Version 0.1 kept only the text.
#[derive(Deserialize)]
#[serde(untagged)]
enum SaidBefore {
    Text(String),
    Whole { text: String, pictures: Vec<String> },
}

impl From<SaidBefore> for Said {
    fn from(s: SaidBefore) -> Self {
        match s {
            SaidBefore::Text(text) => Said { text, pictures: vec![] },
            SaidBefore::Whole { text, pictures } => Said { text, pictures },
        }
    }
}

/// Which model, and how hard it thinks. Empty means Pi's own default.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Choice {
    /// provider/model
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub thinking: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Message {
    pub at: u64,
    /// "you", "lala", "note" for things Lala's code did, or "run" for a command the user ran.
    #[serde(deserialize_with = "said_by")]
    pub who: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pictures: Vec<String>,
}

/// Chats from before this app had its name call the lead "mazu".
fn said_by<'a, D: serde::Deserializer<'a>>(d: D) -> Result<String, D::Error> {
    String::deserialize(d).map(|w| if w == "mazu" { "lala".into() } else { w })
}

/// Where a session stood when the lead began a turn, so the user can go back to it.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Mark {
    /// How many messages the chat had, up to and without the ones this turn answers.
    pub chat: usize,
    /// The last entry in the lead's memory.
    pub memory: Option<String>,
    /// A commit that holds the session's files as they were.
    pub files: Option<String>,
    pub run: Option<Run>,
    #[serde(default)]
    pub agreed: Option<String>,
    /// The notes as they were: each path, and the name its text is kept under in `kept`.
    #[serde(default)]
    pub notes: Option<Vec<(String, String)>>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Used {
    pub at: u64,
    pub project: String,
    pub session: String,
    pub who: String,
    #[serde(default)]
    pub provider: String,
    pub model: String,
    /// A subscription paid for it, so the cost is only what an API key would have been charged.
    #[serde(default)]
    pub plan: bool,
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

/// Raise this when the tables change, or what may be in them. They are only copies, so the file is made again from the others.
const SHAPE: i64 = 3;

/// The second answer is true when the tables are new and empty. Fill them and then COMMIT: a start that is cut short before
/// that leaves nothing that counts, and the next one begins again.
pub fn open_db(path: &Path) -> Result<(Connection, bool), String> {
    let open = || -> rusqlite::Result<(Connection, i64)> {
        let c = Connection::open(path)?;
        c.pragma_update(None, "journal_mode", "WAL")?;
        let shape = c.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        Ok((c, shape))
    };
    if let Ok((c, SHAPE)) = open() {
        return Ok((c, false));
    }
    // An old or damaged one is replaced as a whole.
    drop_db(path)?;
    let new = || {
        let (c, _) = open()?;
        c.execute_batch(&format!(
            "BEGIN;
             CREATE TABLE usage(at INTEGER, project TEXT, session TEXT, who TEXT, provider TEXT, model TEXT, plan INTEGER, input INTEGER, cached INTEGER, output INTEGER, cost REAL);
             CREATE INDEX usage_at ON usage(at);
             CREATE TABLE cache(key TEXT PRIMARY KEY, at INTEGER, body TEXT);
             CREATE VIRTUAL TABLE chat USING fts5(session UNINDEXED, text, tokenize='porter unicode61');
             CREATE TABLE todo(session TEXT, at INTEGER);
             PRAGMA user_version = {SHAPE};"
        ))?;
        Ok((c, true))
    };
    new().map_err(|e: rusqlite::Error| format!("Couldn't open {}: {e}", path.display()))
}

/// Throw a database away. It only holds copies. The file itself goes last, so when this is cut short, the next start does it again.
pub fn drop_db(path: &Path) -> Result<(), String> {
    ["db-journal", "db-wal", "db-shm", "db"].iter().try_for_each(|end| remove(&path.with_extension(end)))
}

/// Remove a file if it is there. On Windows a virus scanner or a backup can hold it for a moment, so this tries for two seconds.
pub fn remove(file: &Path) -> Result<(), String> {
    let start = Instant::now();
    loop {
        match std::fs::remove_file(file) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
            Err(e) if start.elapsed() > Duration::from_secs(2) => {
                return Err(format!("Lala has to make {} again and can't remove it, because another program is using it. Close that program or restart the computer, then open Lala again. ({e})", file.display()));
            }
            Err(_) => std::thread::sleep(Duration::from_millis(50)),
            Ok(()) => return Ok(()),
        }
    }
}

pub fn add_usage(c: &Connection, u: &Used) {
    let _ = c.execute(
        "INSERT INTO usage VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
        params![u.at as i64, u.project, u.session, u.who, u.provider, u.model, u.plan, u.input as i64, u.cached as i64, u.output as i64, u.cost],
    );
}

pub fn add_text(c: &Connection, session: &str, text: &str) {
    let _ = c.execute("INSERT INTO chat VALUES(?1,?2)", params![session, text]);
}

/// Search doesn't know this session's chat yet. `fill_next` adds it.
pub fn fill_later(c: &Connection, session: &str, at: u64) {
    let _ = c.execute("INSERT INTO todo VALUES(?1,?2)", params![session, at as i64]);
}

/// Add the newest chat that search doesn't know yet. False when there is none left.
pub fn fill_next(c: &Connection, sessions: &Path) -> bool {
    let Ok(id) = c.query_row("SELECT session FROM todo ORDER BY at DESC LIMIT 1", [], |r| r.get::<_, String>(0)) else { return false };
    let add = || {
        let t = c.unchecked_transaction()?;
        read_lines::<Message>(&sessions.join(&id).join("chat.jsonl")).iter().for_each(|m| add_text(&t, &id, &m.text));
        t.execute("DELETE FROM todo WHERE session = ?1", [&id])?;
        t.commit()
    };
    add().is_ok()
}
