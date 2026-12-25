//! A throwaway project, a pretend model and Pi's own folder for the tests to share.
use lala_core::store::{Kind, Phase};
use lala_core::{Lala, tools};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub struct World {
    pub _dir: tempfile::TempDir,
    pub home: PathBuf,
    pub repo: PathBuf,
    pub model: Child,
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = self.model.kill();
        let _ = self.model.wait();
    }
}

pub fn world() -> World {
    assert!(std::env::var_os("LALA_PI").is_some(), "Run these with dev/test, which sets LALA_PI to the pinned Pi.");
    let dir = tempfile::tempdir().unwrap();
    let at = |p: &str| dir.path().join(p);
    let mut model = Command::new("node").arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fake-model.mjs")).stdout(Stdio::piped()).spawn().unwrap();
    let mut port = String::new();
    BufReader::new(model.stdout.take().unwrap()).read_line(&mut port).unwrap();
    std::fs::create_dir_all(at("pi")).unwrap();
    std::fs::create_dir_all(at("lala")).unwrap();
    std::fs::write(at("pi/models.json"), format!(r#"{{"providers":{{"fake":{{"baseUrl":"http://127.0.0.1:{}/v1","apiKey":"none","api":"openai-completions","models":[{{"id":"fake-1","name":"Fake","input":["text","image"]}},{{"id":"fake-2","name":"Fake Two","reasoning":true}}]}}}}}}"#, port.trim())).unwrap();
    std::fs::write(at("pi/settings.json"), r#"{"defaultProvider":"fake","defaultModel":"fake-1","compaction":{"keepRecentTokens":1}}"#).unwrap();
    std::fs::write(at("lala/settings.json"), serde_json::json!({"pi_dir": at("pi")}).to_string()).unwrap();
    let repo = at("repo");
    let git = |d: &Path, a: &[&str]| tools::git(d, a).unwrap();
    git(dir.path(), &["init", "-q", "--bare", "remote.git"]);
    git(dir.path(), &["init", "-q", "-b", "main", "repo"]);
    let remote = at("remote.git");
    for a in [&["config", "user.name", "Test"][..], &["config", "user.email", "test@example.com"], &["remote", "add", "origin", remote.to_str().unwrap()]] {
        git(&repo, a);
    }
    std::fs::write(repo.join("README.md"), "test\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "first"]);
    World { home: at("lala"), repo, model, _dir: dir }
}

impl World {
    pub fn open(&self) -> Arc<Lala> {
        // After a drop, the last agent's thread may hold the old one a moment longer.
        let t = Instant::now();
        loop {
            match Lala::open(&self.home) {
                Err(e) if t.elapsed() < Duration::from_secs(5) && e.contains("already open") => std::thread::sleep(Duration::from_millis(50)),
                m => return m.unwrap(),
            }
        }
    }
    pub fn run(&self, m: &Arc<Lala>, task: &str) -> String {
        m.new_run(&m.add_project(&self.repo).unwrap().id, "build", task).unwrap()
    }
    #[allow(dead_code)] // one of the two test files doesn't need it
    pub fn limits(&self, m: &Arc<Lala>, from: &str, to: &str) {
        let f = m.home.join("ensembles/build.toml");
        let t = std::fs::read_to_string(&f).unwrap();
        assert!(t.contains(from));
        std::fs::write(f, t.replace(from, to)).unwrap();
    }
}

pub fn until(m: &Lala, id: &str, what: &str, f: impl Fn(&Lala) -> bool) {
    let t = Instant::now();
    while !f(m) {
        assert!(t.elapsed() < Duration::from_secs(90), "waited too long for {what}: {:#?}\n{:#?}", m.session(id).unwrap(), m.chat(id, None).1);
        std::thread::sleep(Duration::from_millis(50));
    }
}

pub fn asked(m: &Lala, id: &str, kind: Kind) -> lala_core::store::Ask {
    until(m, id, &format!("a {kind:?} question"), |m| m.session(id).unwrap().asks.iter().any(|a| a.kind == kind));
    m.session(id).unwrap().asks.into_iter().find(|a| a.kind == kind).unwrap()
}

pub fn note(m: &Lala, id: &str, f: &str) -> String {
    std::fs::read_to_string(m.dir(id).join(f)).unwrap_or_else(|_| panic!("{f} is missing"))
}

pub fn phase(m: &Lala, id: &str) -> Phase {
    m.session(id).unwrap().run.unwrap().phase
}
