//! Real Pi processes, a pretend model, and the promises Mazu makes: loops end, limits hold, pushes wait for a yes.
use mazu_core::store::{Kind, Phase};
use mazu_core::{Mazu, tools};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

struct World {
    _dir: tempfile::TempDir,
    home: PathBuf,
    repo: PathBuf,
    model: Child,
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = self.model.kill();
        let _ = self.model.wait();
    }
}

fn world() -> World {
    assert!(std::env::var_os("MAZU_PI").is_some(), "Run these with dev/test, which sets MAZU_PI to the pinned Pi.");
    let dir = tempfile::tempdir().unwrap();
    let at = |p: &str| dir.path().join(p);
    let mut model = Command::new("node").arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fake-model.mjs")).stdout(Stdio::piped()).spawn().unwrap();
    let mut port = String::new();
    BufReader::new(model.stdout.take().unwrap()).read_line(&mut port).unwrap();
    std::fs::create_dir_all(at("pi")).unwrap();
    std::fs::create_dir_all(at("mazu")).unwrap();
    std::fs::write(at("pi/models.json"), format!(r#"{{"providers":{{"fake":{{"baseUrl":"http://127.0.0.1:{}/v1","apiKey":"none","api":"openai-completions","models":[{{"id":"fake-1","name":"Fake"}}]}}}}}}"#, port.trim())).unwrap();
    std::fs::write(at("mazu/settings.json"), serde_json::json!({"model": "fake/fake-1", "pi_dir": at("pi")}).to_string()).unwrap();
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
    World { home: at("mazu"), repo, model, _dir: dir }
}

impl World {
    fn open(&self) -> Arc<Mazu> {
        Mazu::open(&self.home).unwrap()
    }
    fn run(&self, m: &Arc<Mazu>, task: &str) -> String {
        m.new_run(&m.add_project(&self.repo).unwrap().id, "build", task).unwrap()
    }
    fn limits(&self, m: &Arc<Mazu>, from: &str, to: &str) {
        let f = m.home.join("ensembles/build.toml");
        let t = std::fs::read_to_string(&f).unwrap();
        assert!(t.contains(from));
        std::fs::write(f, t.replace(from, to)).unwrap();
    }
}

fn until(m: &Mazu, id: &str, what: &str, f: impl Fn(&Mazu) -> bool) {
    let t = Instant::now();
    while !f(m) {
        assert!(t.elapsed() < Duration::from_secs(90), "waited too long for {what}: {:#?}\n{:#?}", m.session(id).unwrap(), m.chat(id, None).1);
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn asked(m: &Mazu, id: &str, kind: Kind) -> mazu_core::store::Ask {
    until(m, id, &format!("a {kind:?} question"), |m| m.session(id).unwrap().asks.iter().any(|a| a.kind == kind));
    m.session(id).unwrap().asks.into_iter().find(|a| a.kind == kind).unwrap()
}

fn note(m: &Mazu, id: &str, f: &str) -> String {
    std::fs::read_to_string(m.dir(id).join(f)).unwrap_or_else(|_| panic!("{f} is missing"))
}

fn phase(m: &Mazu, id: &str) -> Phase {
    m.session(id).unwrap().run.unwrap().phase
}

#[test]
fn a_session_goes_from_a_message_to_accepted_work() {
    let w = world();
    let m = w.open();
    let id = m.new_session(&m.add_project(&w.repo).unwrap().id, "Make hello.txt. It should fail once. case-full").unwrap();
    let q = asked(&m, &id, Kind::End);
    assert!(m.settle(&id, true).is_err(), "an open question must block settling");
    assert!(note(&m, &id, "goal.md").contains("hello.txt exists"));
    assert!(!w.home.join("sessions/escape.md").exists(), "a note must not leave its folder");
    assert!(note(&m, &id, "evidence/round-1.md").contains("Not passed."));
    assert!(note(&m, &id, "evidence/round-2.md").contains("Passed."));
    assert_eq!(m.files(&id).unwrap().changed, ["hello.txt"]);
    assert!(!w.repo.join("hello.txt").exists(), "the user's own copy must stay untouched");
    m.answer(&id, &q.id, true).unwrap();
    until(&m, &id, "the lead to report", |m| !m.busy() && m.chat(&id, None).1.last().unwrap().text == "All done.");
    assert_eq!(phase(&m, &id), Phase::Done);
    let show = tools::git(&w.repo, &["show", &format!("mazu/{id}:hello.txt")]).unwrap();
    assert_eq!(show, "hello 2");
    assert_eq!(tools::git(&w.repo, &["ls-remote", "origin"]).unwrap(), "", "nothing may be pushed");
    let u = m.usage(1);
    assert!(u["agents"].as_array().unwrap().iter().any(|a| a["name"] == "Builder" && a["output"].as_i64().unwrap() > 0), "{u}");
    m.settle(&id, true).unwrap();
    assert!(!m.own(&id).exists(), "a clean copy is removed when settled");
    m.settle(&id, false).unwrap();
    assert_eq!(m.files(&id).unwrap().changed, ["hello.txt"], "undo brings the copy back with its work");
    m.settle(&id, true).unwrap();
    assert_eq!(m.search("hello"), std::slice::from_ref(&id));
    m.say(&id, "One more thing").unwrap();
    assert!(!m.session(&id).unwrap().settled, "a new message brings it back");
    m.stop_all();
    until(&m, &id, "everything to stop", |m| !m.busy());
}

#[test]
fn a_loop_that_never_passes_stops_and_asks() {
    let w = world();
    let m = w.open();
    w.limits(&m, "rounds = 4", "rounds = 2");
    let id = w.run(&m, "always fail case-rounds");
    let q = asked(&m, &id, Kind::More);
    assert!(q.q.contains("all its rounds"), "{}", q.q);
    until(&m, &id, "it to rest", |m| !m.busy());
    assert!(!m.dir(&id).join("evidence/round-3.md").exists());
    m.answer(&id, &q.id, true).unwrap();
    let q = asked(&m, &id, Kind::More);
    assert!(m.dir(&id).join("evidence/round-4.md").exists() && !m.dir(&id).join("evidence/round-5.md").exists());
    m.answer(&id, &q.id, false).unwrap();
    assert_eq!(phase(&m, &id), Phase::Stopped);
}

#[test]
fn a_token_limit_stops_it_mid_turn() {
    let w = world();
    let m = w.open();
    w.limits(&m, "tokens = 2_000_000", "tokens = 1500");
    let id = w.run(&m, "case-tokens");
    assert!(asked(&m, &id, Kind::More).q.contains("all its tokens"));
}

#[test]
fn a_push_waits_for_a_yes() {
    for yes in [false, true] {
        let w = world();
        let m = w.open();
        let id = w.run(&m, "push it case-push");
        let q = asked(&m, &id, Kind::Gate);
        assert_eq!(q.why, "git push origin HEAD");
        assert_eq!(tools::git(&w.repo, &["ls-remote", "origin"]).unwrap(), "");
        m.answer(&id, &q.id, yes).unwrap();
        asked(&m, &id, Kind::End);
        assert_eq!(!tools::git(&w.repo, &["ls-remote", "origin"]).unwrap().is_empty(), yes);
    }
}

#[test]
fn a_file_outside_the_project_waits_for_a_yes() {
    let w = world();
    let m = w.open();
    let id = w.run(&m, "wander case-wander");
    let q = asked(&m, &id, Kind::Gate);
    assert!(q.q.contains("outside this project"), "{}", q.q);
    m.answer(&id, &q.id, false).unwrap();
    asked(&m, &id, Kind::End);
    assert!(!w.home.join("wandered.txt").exists());
}

#[test]
fn a_checker_that_changes_files_or_says_nothing_never_passes() {
    for (task, says) in [("meddle case-meddle", "changed the project while checking"), ("silent case-silent", "without a verdict")] {
        let w = world();
        let m = w.open();
        w.limits(&m, "rounds = 4", "rounds = 1");
        let id = w.run(&m, task);
        asked(&m, &id, Kind::More);
        assert!(note(&m, &id, "evidence/round-1.md").contains(says));
    }
}

#[test]
fn a_worker_that_forgets_to_hand_over_is_reminded() {
    let w = world();
    let m = w.open();
    let id = w.run(&m, "forget case-forget");
    asked(&m, &id, Kind::End);
}

#[test]
fn a_question_from_the_lead_survives_a_restart() {
    let w = world();
    let m = w.open();
    let id = m.new_session(&m.add_project(&w.repo).unwrap().id, "ask first case-ask").unwrap();
    asked(&m, &id, Kind::Lead);
    until(&m, &id, "the lead to rest", |m| !m.busy());
    drop(m);
    let m = w.open();
    let q = asked(&m, &id, Kind::Lead);
    m.answer(&id, &q.id, false).unwrap();
    until(&m, &id, "the lead to hear it", |m| m.chat(&id, None).1.last().unwrap().text == "Noted: Coffee");
}

#[test]
fn writing_back_counts_as_an_answer() {
    let w = world();
    let m = w.open();
    let p = m.add_project(&w.repo).unwrap().id;
    let id = m.new_session(&p, "ask first case-write").unwrap();
    asked(&m, &id, Kind::Lead);
    m.say(&id, "Neither. Water.").unwrap();
    assert!(m.session(&id).unwrap().asks.is_empty(), "the lead's question closes when the user writes back");
    until(&m, &id, "the lead to rest", |m| !m.busy());

    let id = m.new_session(&p, "Make hello.txt case-again").unwrap();
    let first = asked(&m, &id, Kind::End);
    until(&m, &id, "everyone to rest", |m| !m.busy());
    m.say(&id, "Change it, louder").unwrap();
    until(&m, &id, "a new question about the new work", |m| m.session(&id).unwrap().asks.iter().any(|a| a.kind == Kind::End && a.id != first.id));
    let s = m.session(&id).unwrap();
    assert_eq!((s.asks.len(), s.run.unwrap().number), (1, 2), "the question about the old work is gone");
}

#[test]
fn an_ensemble_is_never_pointed_at_the_users_own_copy() {
    let w = world();
    let m = w.open();
    let p = m.add_project(&w.repo).unwrap();
    let id = m.new_run(&p.id, "build", &format!("Look at {0}/README.md, not {0}-two. case-path", p.path)).unwrap();
    asked(&m, &id, Kind::End);
    let task = m.session(&id).unwrap().run.unwrap().task;
    assert_eq!(task, format!("Look at {}/README.md, not {}-two. case-path", m.own(&id).display(), p.path));
}

#[test]
fn stop_reaches_what_an_agent_started() {
    let w = world();
    let m = w.open();
    let sleeping = || std::fs::read_dir("/proc").into_iter().flatten().flatten().filter(|e| std::fs::read(e.path().join("cmdline")).is_ok_and(|c| c == b"sleep\x0047\0")).filter(|e| std::fs::read_link(e.path().join("cwd")).is_ok_and(|d| d.starts_with(&w.home))).count();
    let id = w.run(&m, "slow case-stop");
    until(&m, &id, "the slow command", |m| m.view().agents.iter().any(|a| a.doing.contains("sleep 47")));
    assert!(m.settle(&id, true).is_err(), "working agents must block settling");
    if cfg!(target_os = "linux") {
        until(&m, &id, "the command to start", |_| sleeping() == 1);
    }
    m.stop(&id);
    until(&m, &id, "it to stop", |m| !m.busy());
    assert_eq!(phase(&m, &id), Phase::Stopped);
    assert_eq!(sleeping(), 0, "the command must be gone too");
}

#[test]
fn a_killed_mazu_picks_up_where_it_was() {
    let w = world();
    let mut c = Command::new(env!("CARGO_BIN_EXE_mazu")).args(["run", w.repo.to_str().unwrap(), "build", "slow fail once case-kill"]).env("MAZU_HOME", &w.home).stdin(Stdio::null()).stdout(Stdio::null()).spawn().unwrap();
    let t = Instant::now();
    let id = loop {
        assert!(t.elapsed() < Duration::from_secs(60));
        std::thread::sleep(Duration::from_millis(100));
        if let Some(d) = std::fs::read_dir(w.home.join("work")).ok().and_then(|mut d| d.next()?.ok())
            && d.path().join("hello.txt").exists()
        {
            break d.file_name().into_string().unwrap();
        }
    };
    assert!(Mazu::open(&w.home).is_err(), "two copies must not share one folder");
    std::thread::sleep(Duration::from_secs(1));
    c.kill().unwrap();
    c.wait().unwrap();
    let m = w.open();
    assert_eq!(phase(&m, &id), Phase::Work);
    m.resume();
    asked(&m, &id, Kind::End);
    assert!(note(&m, &id, "evidence/round-2.md").contains("Passed."));
}
