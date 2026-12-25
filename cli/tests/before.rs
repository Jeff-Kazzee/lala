//! This app was called Mazu before. Whoever used it then keeps everything: these tests open a made-up old ~/Mazu.
use lala_core::store::{Kind, Phase};
use lala_core::{Lala, files, tools};
use serde_json::json;
use std::path::Path;
use std::process::Command;

mod world;
use world::{World, asked, note, until, world};

const ID: &str = "tide-tables-old1";

/// A home folder the way the last Mazu left it: one session with a chat, a run, its own copy of the project and a point to go back to.
fn old() -> (World, String) {
    let mut w = world();
    w.home = w._dir.path().join("user/Mazu");
    let (home, own, dir) = (w.home.clone(), w.home.join("work").join(ID), w.home.join("sessions").join(ID));
    std::fs::create_dir_all(dir.join("evidence")).unwrap();
    std::fs::create_dir_all(home.join("ensembles")).unwrap();
    std::fs::create_dir_all(home.join("work")).unwrap();
    let put = |p: &str, t: String| std::fs::write(home.join(p), t).unwrap();
    let git = |d: &Path, a: &[&str]| tools::git(d, a).unwrap();
    let base = git(&w.repo, &["rev-parse", "HEAD"]);
    let branch = format!("mazu/{ID}");
    git(&w.repo, &["worktree", "add", "-q", "-b", &branch, own.to_str().unwrap()]);
    let point = git(&own, &["commit-tree", "HEAD^{tree}", "-p", "HEAD", "-m", "Mazu's copy of the files"]);
    git(&own, &["update-ref", &format!("refs/mazu/{ID}/0"), &point]);
    std::fs::write(own.join("tides.txt"), "high at six\n").unwrap();
    git(&own, &["add", "-A"]);
    git(&own, &["commit", "-q", "-m", "Tide tables"]);
    for f in ["mazu.lock", "mazu.db", "mazu.ts"] {
        put(f, String::new());
    }
    put("settings.json", json!({"mode": "auto", "notify": false, "names": "kinds of tea", "pi_dir": w._dir.path().join("pi")}).to_string());
    put("projects.json", json!([{"id": "p1", "name": "Tides", "path": files::plain(&w.repo.canonicalize().unwrap()), "repo": null}]).to_string());
    put("schedules.json", json!([{"id": "s1", "project": "p1", "text": "count the days", "every": "day", "at": "09:00", "on": false, "next": 1}]).to_string());
    put("allowed.json", json!([{"kind": "run", "text": "make tides *", "project": "p1"}]).to_string());
    put("hooks.json", "[]".into());
    put("ensembles/build.toml", include_str!("../../core/assets/build.toml").replace("rounds = 4", "rounds = 3"));
    put("ensembles/mine.toml", include_str!("../../core/assets/build.toml").replace("name = \"Build\"", "name = \"Mine\""));
    let run = json!({"ensemble": "build", "number": 1, "task": "Tide tables", "phase": "done", "round": 1, "rounds": 3, "seconds": 9, "seconds_allowed": 900, "tokens": 9, "tokens_allowed": 90000, "summary": "Tide tables", "findings": "", "resume": false});
    put(&format!("sessions/{ID}/session.json"), json!({
        "id": ID, "project": "p1", "title": "Tide tables", "created": 5, "updated": 6, "settled": false, "base": base, "pending": [], "run": run,
        "asks": [{"id": "a1", "kind": "lead", "who": "Mazu", "q": "Which harbour?", "why": "", "yes": "The near one", "no": "The far one", "file": null}],
        "crews": {"build": [{"role": "Builder", "name": "Lala"}, {"role": "Checker", "name": "Tern"}]},
    }).to_string());
    put(&format!("sessions/{ID}/chat.jsonl"), [json!({"at": 5, "who": "you", "text": "Write the tide tables"}), json!({"at": 6, "who": "mazu", "text": "Here is the pagoda clock."})].map(|l| format!("{l}\n")).concat());
    put(&format!("sessions/{ID}/marks.jsonl"), format!("{}\n", json!({"chat": 0, "memory": null, "files": point, "run": null, "notes": []})));
    put(&format!("sessions/{ID}/usage.jsonl"), format!("{}\n", json!({"at": lala_core::store::now(), "project": "p1", "session": ID, "who": "Mazu", "provider": "fake", "model": "fake-1", "input": 700, "cached": 0, "output": 7, "cost": 0.0})));
    put(&format!("sessions/{ID}/evidence/round-1.md"), "Passed.\n".into());
    (w, branch)
}

#[test]
fn an_old_mazu_opens_with_everything_in_it() {
    let (w, branch) = old();
    let m = w.open();
    let v = m.view();
    assert_eq!((v.projects.len(), v.sessions.len(), v.settings.names.as_str(), v.settings.notify), (1, 1, "kinds of tea", false));
    assert_eq!((m.schedules().len(), m.allowed().len()), (1, 1));
    assert_eq!(m.chat(ID, None).1.iter().map(|c| c.who.as_str()).collect::<Vec<_>>(), ["you", "lala"], "the lead has its new name in old chats too");
    assert_eq!(m.search("pagoda"), [ID]);
    assert_eq!(m.usage(false)["keys"][0]["tokens"], 707, "what it cost is still known");
    assert!(note(&m, ID, "evidence/round-1.md").contains("Passed"));
    assert_eq!(m.files(ID).unwrap().changed, ["tides.txt"]);
    let c = m.changes(ID).unwrap().unwrap();
    assert_eq!((c.branch.as_str(), c.ahead, c.loose), (branch.as_str(), 1, 0));
    assert_eq!(m.only_here(ID).unwrap(), (1, 0));
    let s = m.session(ID).unwrap();
    assert_eq!((s.asks[0].who.as_str(), s.crew("build")[0].name.as_str(), s.crew("build")[1].name.as_str()), ("Lala", "Builder", "Tern"), "only the lead is called Lala");
    // Each app makes its database again when the other one was here, so neither misses a thing.
    assert!(w.home.join("lala.db").exists() && !w.home.join("mazu.db").exists());
    drop(m);
    let file = w.home.join("sessions").join(ID).join("chat.jsonl");
    std::fs::write(&file, std::fs::read_to_string(&file).unwrap() + &json!({"at": 7, "who": "mazu", "text": "Said by the old lighthouse."}).to_string() + "\n").unwrap();
    std::fs::write(w.home.join("mazu.db"), "").unwrap();
    assert_eq!(w.open().search("lighthouse"), [ID]);
}

#[test]
fn an_old_session_carries_on_with_its_own_branch() {
    let (w, branch) = old();
    let m = w.open();
    let git = |a: &[&str]| tools::git(&w.repo, a).unwrap();
    m.answer(ID, "a1", true).unwrap();
    until(&m, ID, "the lead to answer", |m| !m.busy());
    m.send_ensemble(ID, "build", "Make hello.txt. case-old", &[]).unwrap();
    let q = asked(&m, ID, Kind::End);
    m.answer(ID, &q.id, true).unwrap();
    until(&m, ID, "it to finish", |m| !m.busy() && m.session(ID).unwrap().run.unwrap().phase == Phase::Done);
    assert!(m.chat(ID, None).1.iter().any(|c| c.text.contains(&format!("saved on the branch {branch}."))), "{:?}", m.chat(ID, None).1);
    assert_eq!(git(&["show", &format!("{branch}:tides.txt")]), "high at six");
    assert!(git(&["show", &format!("{branch}:hello.txt")]).starts_with("hello"));
    assert_eq!(git(&["for-each-ref", "refs/heads/lala"]), "", "it gets no second branch");
    m.push(ID).unwrap();
    assert!(m.changes(ID).unwrap().unwrap().pushed);
    assert!(git(&["ls-remote", "origin"]).ends_with(&format!("refs/heads/{branch}")));
    m.settle(ID, true).unwrap();
    assert!(!m.own(ID).exists());
    m.settle(ID, false).unwrap();
    assert_eq!(m.files(ID).unwrap().changed, ["hello.txt", "tides.txt"], "settling and back keeps the work");
    // Going back makes a new session, and new ones have the new name.
    let back = m.fork(ID, Some(0)).unwrap();
    assert_eq!(m.changes(&back).unwrap().unwrap().branch, format!("lala/{back}"));
    assert!(!m.own(&back).join("tides.txt").exists(), "the files are as they were then");
    m.delete(&back).unwrap();
    m.merge(ID).unwrap();
    assert!(w.repo.join("tides.txt").exists() && w.repo.join("hello.txt").exists());
}

#[test]
fn an_old_session_can_be_deleted_cleanly() {
    let (w, _) = old();
    let m = w.open();
    m.delete(ID).unwrap();
    assert!(!m.dir(ID).exists() && !m.own(ID).exists());
    let git = |a: &[&str]| tools::git(&w.repo, a).unwrap();
    assert_eq!(git(&["for-each-ref", "refs/heads/mazu", "refs/mazu", "refs/heads/lala", "refs/lala"]), "");
    assert_eq!(git(&["worktree", "list"]).lines().count(), 1);
    assert_eq!(git(&["status", "--porcelain"]), "");
}

#[test]
fn an_old_mazu_and_lala_never_share_a_folder() {
    let (w, _) = old();
    // What an old Mazu does when it starts.
    let theirs = std::fs::File::create(w.home.join("mazu.lock")).unwrap();
    theirs.try_lock().unwrap();
    assert!(Lala::open(&w.home).is_err_and(|e| e.contains("already open")), "Mazu was here first");
    drop(theirs);
    let _m = w.open();
    assert!(std::fs::File::create(w.home.join("mazu.lock")).unwrap().try_lock().is_err(), "Lala was here first");
}

#[test]
fn lala_finds_an_old_folder_by_itself() {
    let (w, _) = old();
    let user = w.home.parent().unwrap();
    let list = |set: Option<&Path>| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_lala"));
        c.arg("list").env("HOME", user).env("USERPROFILE", user).env_remove("LALA_HOME").env_remove("MAZU_HOME").envs(set.map(|d| ("MAZU_HOME", d)));
        let out = c.output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    assert!(list(None).contains("Tide tables"));
    assert!(!user.join("Lala").exists(), "nothing is moved or started anew");
    std::fs::rename(&w.home, user.join("elsewhere")).unwrap();
    assert!(!list(None).contains("Tide tables") && user.join("Lala").is_dir());
    assert!(list(Some(&user.join("elsewhere"))).contains("Tide tables"), "MAZU_HOME still counts");
}
