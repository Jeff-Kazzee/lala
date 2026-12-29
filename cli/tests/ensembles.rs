//! Real Pi processes, a pretend model, and the promises Lala makes: loops end, limits hold, pushes wait for a yes.
use lala_core::store::{Kind, Mode, Phase};
use lala_core::{Lala, Settings, tools};
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

mod world;
use world::{asked, note, phase, until, world};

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
    let show = tools::git(&w.repo, &["show", &format!("lala/{id}:hello.txt")]).unwrap();
    assert_eq!(show, "hello 2");
    assert_eq!(tools::git(&w.repo, &["ls-remote", "origin"]).unwrap(), "", "nothing may be pushed");
    let u = m.usage(false);
    assert!(u["keys"][0]["provider"] == "fake" && u["keys"][0]["tokens"].as_i64().unwrap() > 0, "{u}");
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
fn refused_work_is_not_saved_by_an_ensemble_that_only_reads() {
    let w = world();
    let m = w.open();
    let id = m.new_session(&m.add_project(&w.repo).unwrap().id, "Make hello.txt. case-refused").unwrap();
    let q = asked(&m, &id, Kind::End);
    until(&m, &id, "the lead to rest", |m| !m.busy());
    m.answer(&id, &q.id, false).unwrap();
    assert_eq!(phase(&m, &id), Phase::Stopped);
    let git = |a: &[&str]| tools::git(&m.own(&id), a).unwrap();
    m.send_ensemble(&id, "research", "Look around. case-look", &[]).unwrap();
    until(&m, &id, "the lead to hear of it", |m| !m.busy() && m.chat(&id, None).1.last().unwrap().text == "All done.");
    assert_eq!(phase(&m, &id), Phase::Done);
    assert_eq!((git(&["log", "--format=%s", "main..HEAD"]).as_str(), git(&["status", "--porcelain"]).as_str()), ("", "?? hello.txt"), "the user said no, so it must not be saved");
    assert!(m.chat(&id, None).1.iter().any(|c| c.text == "Research finished in 1 round. The session's own copy has changes that are not saved."));
    let told: String = std::fs::read_dir(m.dir(&id).join("agents")).unwrap().map(|f| f.unwrap().path()).filter(|f| f.to_string_lossy().ends_with("_lead.jsonl")).map(|f| std::fs::read_to_string(f).unwrap()).collect();
    assert!(told.contains("changes that are not saved") && !told.contains("accepted"), "{told}");
    // A yes later always saves it, also when the worker has only `bash` to write with.
    let research = m.home.join("ensembles/research.toml");
    std::fs::write(&research, std::fs::read_to_string(&research).unwrap().replace("ask_at_end = false", "ask_at_end = true")).unwrap();
    for kind in ["research", "build"] {
        std::fs::write(m.own(&id).join(kind), "by bash").unwrap();
        m.send_ensemble(&id, kind, &format!("Again. case-yes-{kind}"), &[]).unwrap();
        let q = asked(&m, &id, Kind::End);
        m.answer(&id, &q.id, true).unwrap();
        until(&m, &id, "everyone to rest", |m| !m.busy());
        assert_eq!((phase(&m, &id), git(&["status", "--porcelain"]).as_str()), (Phase::Done, ""), "{kind}");
    }
    assert!(git(&["log", "--name-only", "--format=", "main..HEAD"]).contains("hello.txt"));
}

/// A crew that writes files and never asks at the end. It has one round.
fn quiet(m: &Lala) {
    let t = std::fs::read_to_string(m.home.join("ensembles/build.toml")).unwrap();
    std::fs::write(m.home.join("ensembles/quiet.toml"), t.replace("name = \"Build\"", "name = \"Quiet\"").replace("ask_at_end = true", "ask_at_end = false").replace("rounds = 4", "rounds = 1")).unwrap();
}

/// What is saved on the session's branch, and what still lies unsaved in its copy.
fn saved(m: &Lala, id: &str) -> (String, String) {
    let git = |a: &[&str]| tools::git(&m.own(id), a).unwrap();
    (git(&["log", "--name-only", "--format=", "main..HEAD"]), git(&["status", "--porcelain", "-uall"]))
}

/// Everyone is done. The quiet crew asked this once, said why, and saved nothing.
fn held(m: &Lala, id: &str, before: &str) -> lala_core::store::Ask {
    until(m, id, "everyone to rest", |m| !m.busy());
    assert_eq!(saved(m, id).0, before, "nobody said yes to this");
    let q = m.session(id).unwrap().asks.into_iter().find(|a| a.kind == Kind::End).expect("it has to ask");
    assert!(q.q == "Accept what Quiet did?" && q.why.contains("already held work that Lala has no yes for when Quiet started"), "{q:?}");
    q
}

#[test]
fn refused_work_is_not_saved_by_an_ensemble_that_never_asks() {
    let w = world();
    let m = w.open();
    quiet(&m);
    let id = m.new_session(&m.add_project(&w.repo).unwrap().id, "Make hello.txt. case-no").unwrap();
    let q = asked(&m, &id, Kind::End);
    until(&m, &id, "the lead to rest", |m| !m.busy());
    m.answer(&id, &q.id, false).unwrap();
    std::fs::rename(m.own(&id).join("hello.txt"), m.own(&id).join("refused.txt")).unwrap();
    // The second one starts on what the first one had to leave.
    for n in ["one", "two"] {
        m.send_ensemble(&id, "quiet", &format!("Again. case-no-{n}"), &[]).unwrap();
        let q = held(&m, &id, "");
        m.answer(&id, &q.id, n == "two").unwrap();
        until(&m, &id, "everyone to rest", |m| !m.busy());
        assert_eq!(phase(&m, &id), if n == "two" { Phase::Done } else { Phase::Stopped });
    }
    assert_eq!(saved(&m, &id), ("hello.txt\nrefused.txt".into(), String::new()), "a yes saves all of it");
    let told: String = std::fs::read_dir(m.dir(&id).join("agents")).unwrap().map(|f| f.unwrap().path()).filter(|f| f.to_string_lossy().ends_with("_lead.jsonl")).map(|f| std::fs::read_to_string(f).unwrap()).collect();
    assert!(told.contains("and the user accepted it"), "{told}");
}

#[test]
fn an_ensemble_that_never_asks_saves_its_own_work_in_a_clean_copy() {
    let w = world();
    let m = w.open();
    quiet(&m);
    let id = m.new_run(&m.add_project(&w.repo).unwrap().id, "quiet", "case-clean").unwrap();
    until(&m, &id, "it to finish", |m| !m.busy());
    assert_eq!((phase(&m, &id), saved(&m, &id)), (Phase::Done, ("hello.txt".into(), String::new())));
    // Also as a later one in the session, once the copy is clean again.
    tools::git(&m.own(&id), &["rm", "-q", "hello.txt"]).unwrap();
    m.commit(&id, "away").unwrap();
    m.send_ensemble(&id, "quiet", "case-clean-again", &[]).unwrap();
    until(&m, &id, "it to finish", |m| !m.busy());
    assert_eq!((phase(&m, &id), saved(&m, &id).1.as_str()), (Phase::Done, ""));
    assert!(m.own(&id).join("hello.txt").exists() && !m.chat(&id, None).1.iter().any(|c| c.text.starts_with("Accept what")), "nobody was asked");
}

#[test]
fn what_a_stopped_ensemble_left_waits_for_a_yes() {
    let w = world();
    let m = w.open();
    quiet(&m);
    let p = m.add_project(&w.repo).unwrap().id;
    // Stopped by the user, or out of rounds and told to stop there.
    for task in ["slow case-left-stop", "always fail case-left-limit"] {
        let id = m.new_run(&p, "quiet", task).unwrap();
        if task.starts_with("slow") {
            until(&m, &id, "the slow command", |m| m.view().agents.iter().any(|a| a.doing.contains("sleep 47")));
            m.stop(&id);
        } else {
            m.answer(&id, &asked(&m, &id, Kind::More).id, false).unwrap();
        }
        until(&m, &id, "it to stop", |m| !m.busy());
        assert_eq!(phase(&m, &id), Phase::Stopped);
        m.send_ensemble(&id, "quiet", &format!("Again. {}-again", &task[task.find("case").unwrap()..]), &[]).unwrap();
        held(&m, &id, "");
    }
}

#[test]
fn what_the_user_left_in_the_copy_waits_for_a_yes() {
    let w = world();
    let m = w.open();
    quiet(&m);
    // Git can be told not to mention new files. They count all the same.
    tools::git(&w.repo, &["config", "status.showUntrackedFiles", "no"]).unwrap();
    let id = m.new_run(&m.add_project(&w.repo).unwrap().id, "quiet", "case-mine").unwrap();
    until(&m, &id, "it to finish", |m| !m.busy());
    assert_eq!(saved(&m, &id).0, "hello.txt", "a clean copy needs no yes");
    std::fs::write(m.own(&id).join("mine.txt"), "mine").unwrap();
    m.send_ensemble(&id, "quiet", "Again. case-mine-again", &[]).unwrap();
    let q = held(&m, &id, "hello.txt");
    m.answer(&id, &q.id, false).unwrap();
    assert_eq!(std::fs::read_to_string(m.own(&id).join("mine.txt")).unwrap(), "mine");
}

#[test]
fn a_file_git_ignored_before_waits_for_a_yes() {
    let w = world();
    let m = w.open();
    quiet(&m);
    std::fs::write(w.repo.join(".gitignore"), "kept*\n").unwrap();
    tools::git(&w.repo, &["add", "-A"]).unwrap();
    tools::git(&w.repo, &["commit", "-q", "-m", "ignore"]).unwrap();
    let id = m.new_run(&m.add_project(&w.repo).unwrap().id, "quiet", "case-ignored").unwrap();
    until(&m, &id, "it to finish", |m| !m.busy());
    std::fs::create_dir(m.own(&id).join("kept")).unwrap();
    std::fs::write(m.own(&id).join("kept/a.txt"), "a").unwrap();
    std::fs::write(m.own(&id).join("kept b.txt"), "b").unwrap();
    // As long as Git still ignores it, it isn't in the way.
    tools::git(&m.own(&id), &["rm", "-q", "hello.txt"]).unwrap();
    m.commit(&id, "away").unwrap();
    m.send_ensemble(&id, "quiet", "case-ignored-still", &[]).unwrap();
    until(&m, &id, "it to finish", |m| !m.busy());
    assert_eq!((phase(&m, &id), saved(&m, &id).1.as_str()), (Phase::Done, ""));
    let before = saved(&m, &id).0;
    m.send_ensemble(&id, "quiet", "unignore case-ignored-no-more", &[]).unwrap();
    let q = named(&m, &id, &["kept/a.txt", "kept b.txt"]);
    assert_eq!(saved(&m, &id).0, before, "nobody said yes to this");
    m.answer(&id, &q.id, true).unwrap();
    assert!(saved(&m, &id).0.contains("kept/a.txt"), "a yes saves it");
    // The same when it makes the commit itself.
    std::fs::write(m.own(&id).join(".gitignore"), "late*\n").unwrap();
    m.commit(&id, "ignore").unwrap();
    std::fs::write(m.own(&id).join("late.txt"), "late").unwrap();
    assert!(quietly(&m, &id, "unignore commits case-ignored-commit").is_some());
}

/// The question at the end, which has to name these files that git ignores.
fn named(m: &Lala, id: &str, files: &[&str]) -> lala_core::store::Ask {
    until(m, id, "everyone to rest", |m| !m.busy());
    let q = m.session(id).unwrap().asks.into_iter().find(|a| a.kind == Kind::End).expect("it has to ask");
    assert!(q.why.starts_with("Look first: this work holds ") && files.iter().all(|f| q.why.contains(&format!("`{f}`"))) && q.about.is_some(), "{q:?}");
    q
}

/// A project that ignores .env, late* and out/, with one file in out/ that is in git all the same.
fn ignoring(w: &world::World) {
    std::fs::write(w.repo.join(".gitignore"), "late*\n!late.example\n.env\nout/\n").unwrap();
    std::fs::create_dir(w.repo.join("out")).unwrap();
    std::fs::write(w.repo.join("out/shipped.js"), "1\n").unwrap();
    for a in [&["add", "-A"][..], &["add", "-f", "out/shipped.js"], &["commit", "-q", "-m", "ignore"]] {
        tools::git(&w.repo, a).unwrap();
    }
}

/// A key that opens nothing.
const KEY: &str = "TOKEN=fictional-0000";
/// Commit .env by force, then delete it.
const FORGETS: &str = "echo TOKEN=fictional-0000 | tee .env && git add -f .env && git commit -q -m one && git rm -q -f .env && git commit -q -m two";

/// Whether the key can be read in what the session's branch would share.
fn leaks(w: &world::World, id: &str) -> bool {
    tools::git(&w.repo, &["--no-replace-objects", "log", "-m", "-p", "--format=", &format!("main..lala/{id}")]).unwrap().contains(KEY)
}

#[test]
fn an_ignored_file_in_the_history_waits_for_a_yes_even_if_it_is_gone() {
    let w = world();
    ignoring(&w);
    let m = w.open();
    quiet(&m);
    let p = m.add_project(&w.repo).unwrap().id;
    let put = "echo TOKEN=fictional-0000 | tee";
    for (n, how, file) in [
        ("deleted", FORGETS.to_string(), ".env"),
        ("still-there", format!("{put} .env && git add -f .env && git commit -q -m one"), ".env"),
        ("only-staged", format!("{put} .env && git add -f .env"), ".env"),
        ("in-a-folder", format!("mkdir -p out/a && {put} out/a/key && git add -f out/a/key && git commit -q -m one && git rm -q out/a/key && git commit -q -m two"), "out/a/key"),
        ("rule-gone", format!("git rm -q .gitignore && {put} .env && git add .env && git commit -q -m one && git rm -q .env && git checkout -q HEAD~1 -- .gitignore && git commit -q -m two"), ".env"),
        ("rule-later", format!("{put} new.key && git add new.key && git commit -q -m one && git rm -q new.key && echo new.key | tee -a .gitignore && git add -A && git commit -q -m two"), "new.key"),
        ("rule-between", format!("echo new.key | tee sub.txt .gitignore && git add -A && git commit -q -m one && {put} new.key && git add -f new.key && git commit -q -m two && git rm -q new.key && git checkout -q HEAD~2 -- .gitignore && git commit -q -m three"), "new.key"),
        ("branch-ahead", format!("{put} .env && git add -f .env && git commit -q -m one && git rm -q .env && git commit -q -m two && git checkout -q --detach HEAD~2"), ".env"),
        ("in-a-merge", format!("git merge -q --no-commit --no-ff $(git commit-tree -p HEAD -m side HEAD^{{tree}}) ; {put} .env && git add -f .env && git commit -q -m merge && git rm -q .env && git commit -q -m two"), ".env"),
        ("replaced", format!("{FORGETS} && git replace HEAD~1 HEAD~2"), ".env"),
    ] {
        let id = m.new_run(&p, "quiet", &format!("does <{how}> case-{n}")).unwrap();
        let q = named(&m, &id, &[file]);
        assert!(n == "only-staged" || leaks(&w, &id), "{n}: the test itself is wrong");
        assert_eq!(m.session(&id).unwrap().agreed, None, "{n}: nobody said yes");
        m.answer(&id, &q.id, false).unwrap();
        assert!(m.push(&id).is_err() && m.merge(&id).is_err(), "{n}");
        // The next one doesn't let it pass either.
        assert!(quietly(&m, &id, &format!("case-{n}-next")).is_some_and(|q| q.why.contains(file)), "{n}");
    }
    assert_eq!(tools::git(&w.repo, &["ls-remote", "origin"]).unwrap(), "");
}

#[test]
fn a_rule_the_user_has_not_committed_counts_too() {
    let w = world();
    let m = w.open();
    quiet(&m);
    std::fs::write(w.repo.join(".gitignore"), "*.key\n").unwrap();
    let id = m.new_run(&m.add_project(&w.repo).unwrap().id, "quiet", "does <echo TOKEN=fictional-0000 | tee my.key && git add -A && git commit -q -m one && git rm -q my.key && git commit -q -m two> case-own-rule").unwrap();
    named(&m, &id, &["my.key"]);
}

#[test]
fn a_rule_from_the_beginning_counts_when_everyone_has_taken_it_out() {
    let w = world();
    ignoring(&w);
    let m = w.open();
    quiet(&m);
    let id = m.new_run(&m.add_project(&w.repo).unwrap().id, "quiet", &format!("does <git rm -q .gitignore && {FORGETS}> case-old-rule")).unwrap();
    let q = named(&m, &id, &[".env"]);
    m.answer(&id, &q.id, false).unwrap();
    std::fs::remove_file(w.repo.join(".gitignore")).unwrap();
    assert!(m.push(&id).is_err());
    assert!(m.session(&id).unwrap().asks.iter().any(|a| a.kind == Kind::Ignored && a.why.contains("`.env`")));
}

#[test]
fn a_yes_covers_the_ignored_files_it_named_and_no_others() {
    let w = world();
    ignoring(&w);
    let m = w.open();
    quiet(&m);
    let id = m.new_run(&m.add_project(&w.repo).unwrap().id, "quiet", &format!("does <{FORGETS}> case-stay")).unwrap();
    let q = named(&m, &id, &[".env"]);
    m.answer(&id, &q.id, true).unwrap();
    assert_eq!(phase(&m, &id), Phase::Done);
    assert!(quietly(&m, &id, "case-stay-next").is_none(), "it was asked and answered");
    assert!(m.push(&id).is_err());
    let share = m.prepare_share(&id, false).unwrap();
    assert!(share.warning.contains(".env") && !share.warning.contains(KEY));
    m.share(&id, None, Some(&share.ticket)).unwrap();
    // The same name with something else in it.
    assert!(quietly(&m, &id, "does <echo TOKEN=fictional-1111 | tee .env && git add -f .env && git commit -q -m three && git rm -q .env && git commit -q -m four> case-stay-other").is_some());
    let q = named(&m, &id, &[".env"]);
    // Something new since the question was put: the yes wasn't for that.
    std::fs::write(m.own(&id).join("late.txt"), "late").unwrap();
    tools::git(&m.own(&id), &["add", "-f", "late.txt"]).unwrap();
    m.answer(&id, &q.id, true).unwrap();
    assert_eq!(phase(&m, &id), Phase::Decide);
    let q = named(&m, &id, &[".env", "late.txt"]);
    assert!(!saved(&m, &id).0.contains("late.txt"), "not saved yet");
    m.answer(&id, &q.id, true).unwrap();
    assert!(phase(&m, &id) == Phase::Done && saved(&m, &id).0.contains("late.txt"));
    assert!(quietly(&m, &id, "case-stay-last").is_none());
}

#[test]
fn a_session_from_before_is_looked_at_again() {
    let w = world();
    ignoring(&w);
    let m = w.open();
    quiet(&m);
    let p = m.add_project(&w.repo).unwrap().id;
    // One was accepted by an older Lala, which said nothing about it. The other one's question is still open.
    let was = m.new_run(&p, "quiet", &format!("does <{FORGETS}> case-was")).unwrap();
    named(&m, &was, &[".env"]);
    let open = m.new_run(&p, "build", &format!("does <{FORGETS}> case-open")).unwrap();
    named(&m, &open, &[".env"]);
    let head = |m: &Lala, id: &str| tools::git(&m.own(id), &["rev-parse", "HEAD"]).unwrap();
    let agreed = head(&m, &was);
    m.close();
    drop(m);
    let change = |id: &str, f: &dyn Fn(&mut serde_json::Value)| {
        let file = w.home.join("sessions").join(id).join("session.json");
        let mut s: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        f(&mut s);
        s.as_object_mut().unwrap().remove("has_rules");
        std::fs::remove_file(file.with_file_name("ignore-rules.json")).unwrap();
        std::fs::write(file, s.to_string()).unwrap();
    };
    change(&was, &|s| (s["asks"], s["agreed"], s["run"]["phase"]) = (serde_json::json!([]), agreed.clone().into(), "done".into()));
    change(&open, &|s| {
        s["asks"][0].as_object_mut().unwrap().remove("about");
        s["asks"][0]["why"] = "Wrote hello.txt. The one check passed.".into();
    });
    let m = w.open();
    let main = || tools::git(&w.repo, &["rev-parse", "main"]).unwrap();
    let before = main();
    // The old yes doesn't count for what it didn't say.
    let q = m.session(&open).unwrap().asks[0].clone();
    m.answer(&open, &q.id, true).unwrap();
    assert_eq!((phase(&m, &open), m.session(&open).unwrap().agreed), (Phase::Decide, None));
    let q = named(&m, &open, &[".env"]);
    m.answer(&open, &q.id, true).unwrap();
    assert_eq!(phase(&m, &open), Phase::Done);
    // And the accepted one stays here until the user knows.
    tools::git(&m.own(&was), &["checkout", "-q", "."]).unwrap();
    let _ = std::fs::remove_file(m.own(&was).join("hello.txt"));
    for go in [Lala::merge as fn(&Lala, &str) -> Result<(), String>, Lala::push, |m, id| m.pull_request(id, "").map(drop), |m, id| m.commit(id, "more")] {
        assert!(go(&m, &was).unwrap_err().contains("holds files Git ignores"));
    }
    let asks = m.session(&was).unwrap().asks;
    assert!(asks.len() == 1 && asks[0].kind == Kind::Ignored && asks[0].why.contains("`.env`"), "one question is enough: {asks:?}");
    m.answer(&was, &asks[0].id, false).unwrap();
    assert!(m.merge(&was).is_err() && main() == before);
    assert_eq!(tools::git(&w.repo, &["ls-remote", "origin"]).unwrap(), "", "nothing left this computer");
    // Taken out of the history, nothing is in the way any more, and the rest of the work is still there.
    std::fs::write(m.own(&was).join("work.txt"), "work").unwrap();
    let fork = m.fork(&was, None).unwrap();
    let base = m.session(&was).unwrap().base.unwrap();
    for a in [&["reset", "-q", "--soft", &base][..], &["add", "-A"], &["commit", "-q", "-m", "all"]] {
        tools::git(&m.own(&was), a).unwrap();
    }
    m.merge(&was).unwrap();
    assert!(w.repo.join("work.txt").exists());
    assert!(!tools::git(&w.repo, &["log", "-m", "-p", "main"]).unwrap().contains(KEY));
    // Or the user wants it so. A copy of the session knows no yes that was never given.
    std::fs::remove_file(m.own(&fork).join("work.txt")).unwrap();
    assert!(m.push(&fork).is_err());
    let q = m.session(&fork).unwrap().asks[0].clone();
    m.answer(&fork, &q.id, true).unwrap();
    assert!(m.push(&fork).is_err());
    let share = m.prepare_share(&fork, false).unwrap();
    assert!(share.warning.contains(".env") && !share.warning.contains(KEY));
    m.share(&fork, None, Some(&share.ticket)).unwrap();
    assert!(origin(&w, &["log", "-p", "--all", "--", ".env"]).contains(KEY));
}

#[test]
fn work_that_git_does_not_ignore_goes_through_without_a_question() {
    let w = world();
    ignoring(&w);
    let m = w.open();
    quiet(&m);
    // In git already, taken out of a rule again, names that look like something else, and a link where a folder was.
    let names = if cfg!(unix) { "'[id].tsx' :x ' a b '" } else { "'[id].tsx'" };
    let link = if cfg!(unix) { "ln -s README.md d" } else { "echo 4 | tee d" };
    let odd = format!("echo 2 | tee out/shipped.js late.example {names} && mkdir d && echo 3 | tee d/one && git add -A && git commit -q -m one && git rm -q -r d && {link} && git add -A && git commit -q -m two");
    let id = m.new_run(&m.add_project(&w.repo).unwrap().id, "quiet", &format!("does <{odd}> case-plain")).unwrap();
    until(&m, &id, "it to finish", |m| !m.busy());
    assert_eq!((phase(&m, &id), m.session(&id).unwrap().asks.len()), (Phase::Done, 0), "{:?}", m.session(&id).unwrap().asks);
    assert_eq!(tools::git(&w.repo, &["show", &format!("lala/{id}:out/shipped.js")]).unwrap(), "2");
    m.push(&id).unwrap();
    m.merge(&id).unwrap();
    assert!(w.repo.join("late.example").exists() && w.repo.join("hello.txt").exists());
    // An ignored file that only lies in the copy is in nobody's way, and stays there.
    std::fs::write(m.own(&id).join(".env"), KEY).unwrap();
    assert!(quietly(&m, &id, "case-plain-next").is_none());
    assert!(m.own(&id).join(".env").exists() && !leaks(&w, &id));
}

#[test]
fn a_crew_that_only_reads_says_so_and_a_push_of_its_own_waits_for_the_user() {
    let w = world();
    ignoring(&w);
    let m = w.open();
    let p = m.add_project(&w.repo).unwrap().id;
    let id = m.new_run(&p, "research", &format!("does <{FORGETS}> case-looks")).unwrap();
    until(&m, &id, "it to finish", |m| !m.busy());
    assert!(m.chat(&id, None).1.iter().any(|c| c.text.starts_with("Look first: this work holds `.env`")), "{:?}", m.chat(&id, None).1);
    // The judge would let this push go, and so would a rule. Neither knows what is in it.
    for rule in [false, true] {
        if rule {
            m.allow(lala_core::guard::Rule { kind: lala_core::guard::What::Run, text: "git push origin HEAD".into(), project: None }).unwrap();
        }
        let id = m.new_run(&p, "build", &format!("does <{FORGETS}> you may push case-sends-{rule}")).unwrap();
        let q = asked(&m, &id, Kind::Gate);
        assert!(q.why.contains("git push origin HEAD") && q.note.starts_with("Look first: this work holds .env,") && q.always.is_none(), "{q:?}");
        m.answer(&id, &q.id, false).unwrap();
        let q = named(&m, &id, &[".env"]);
        m.answer(&id, &q.id, false).unwrap();
        // A shell merge in another folder can't be pinned. Direct the agent to the checked button.
        m.send_ensemble(&id, "build", &format!("does <git -C $LALA_PROJECT merge -q lala/{id}> case-brings-{rule}"), &[]).unwrap();
        named(&m, &id, &[".env"]);
        assert!(m.chat(&id, None).1.iter().any(|c| c.text.contains("use Bring into")));
    }
    assert_eq!(tools::git(&w.repo, &["ls-remote", "origin"]).unwrap(), "");
    assert!(!tools::git(&w.repo, &["log", "-p", "main"]).unwrap().contains(KEY));
}

#[test]
fn an_ignored_file_can_not_leave_by_another_command_either() {
    let w = world();
    ignoring(&w);
    let m = w.open();
    let p = m.add_project(&w.repo).unwrap().id;
    let main = tools::git(&w.repo, &["rev-parse", "main"]).unwrap();
    let still = |why: &str| assert!(tools::git(&w.repo, &["rev-parse", "main"]).unwrap() == main && tools::git(&w.repo, &["ls-remote", "origin"]).unwrap().is_empty(), "{why}");
    // Made and sent in one call. The judge would say yes and so does a rule, but there was nothing to look at yet.
    // The last two are the user's own short names for it, one behind the other.
    tools::git(&w.repo, &["config", "alias.ship", &format!("!f() {{ {FORGETS}; git push origin HEAD; }}; f")]).unwrap();
    tools::git(&w.repo, &["config", "alias.go", "ship"]).unwrap();
    let out = ["git push origin HEAD", "git update-ref refs/heads/main HEAD", "gh repo create x --source . --push", "git ship", "git go", "echo allowed.json && git push origin HEAD"];
    for (n, send) in out.iter().enumerate() {
        let all = if n < 3 { format!("{FORGETS} && {send}") } else { send.to_string() };
        m.allow(lala_core::guard::Rule { kind: lala_core::guard::What::Run, text: all.clone(), project: None }).unwrap();
        let id = m.new_run(&p, "build", &format!("does <{all}> case-at-once-{n}")).unwrap();
        until(&m, &id, "everyone to rest", |m| !m.busy());
        let q = m.session(&id).unwrap().asks.remove(0);
        assert!(q.kind == Kind::End && !q.why.contains(".env") && !leaks(&w, &id), "it didn't run, and nobody had to answer: {q:?}");
        still(send);
    }
    tools::git(&w.repo, &["branch", "other"]).unwrap();
    tools::git(&w.repo, &["config", "alias.up", "push origin"]).unwrap();
    // The supported pushes must name the affected files. The others stop even with a saved rule.
    let id = m.new_run(&p, "build", &format!("does <{FORGETS} && git branch aside && git reset -q --hard HEAD~2> case-aside")).unwrap();
    let q = asked(&m, &id, Kind::End);
    assert!(!q.why.contains("Look first"), "the session's own branch is clean: {q:?}");
    m.answer(&id, &q.id, false).unwrap();
    let named = ["git push origin aside", "git up aside", "git push origin HEAD aside:other", "git push origin $(git rev-parse aside):refs/heads/x", "git update-ref refs/heads/main aside", "git branch -f other aside", "git pull . aside:main", "git checkout -q other && git merge -q aside"];
    // These don't say that it goes along. The last three only have it from the project's settings.
    let silent = ["git push --all origin", "git push origin 'refs/heads/*:refs/heads/*'", "B=aside; git push origin $B", "git push origin", "git push", "git push -q origin"];
    let last = ["git checkout -q other", "git merge -q aside", "git push --mirror origin"];
    for (n, send) in named.iter().chain(&silent).chain(&last).enumerate() {
        for (at, key, value) in [("git push origin", "remote.origin.push", "aside"), ("git push", "remote.origin.push", "refs/heads/*:refs/heads/*"), ("git push -q origin", "push.default", "matching")] {
            if *send == at {
                tools::git(&w.repo, &["config", key, value]).unwrap();
            }
        }
        if *send == "git push --mirror origin" {
            // That one takes everything along, also what is no branch.
            for a in [["update-ref", "refs/backup/saved", "aside"], ["branch", "-qD", "aside"]] {
                tools::git(&w.repo, &a).unwrap();
            }
        }
        m.allow(lala_core::guard::Rule { kind: lala_core::guard::What::Run, text: send.to_string(), project: None }).unwrap();
        let before = note(&m, &id, "chat.jsonl").len();
        m.send_ensemble(&id, "build", &format!("does <{send}> case-aside-{n}"), &[]).unwrap();
        if *send == "git checkout -q other" {
            // Nothing goes anywhere yet. From here on a merge is one into that branch.
            let q = asked(&m, &id, Kind::End);
            m.answer(&id, &q.id, false).unwrap();
            continue;
        }
        if matches!(*send, "git push origin aside" | "git push origin HEAD aside:other" | "git push --all origin") {
            let q = asked(&m, &id, Kind::Gate);
            assert!(q.why == *send && q.note.starts_with("Look first: this work holds .env,") && q.always.is_none(), "{q:?}");
            m.answer(&id, &q.id, false).unwrap();
        } else {
            until(&m, &id, "the command to stop", |m| !m.busy() || !m.session(&id).unwrap().asks.is_empty());
            assert!(note(&m, &id, "chat.jsonl")[before..].contains("can't check this way of sharing"), "{send}");
            assert!(m.session(&id).unwrap().asks.iter().all(|a| a.kind == Kind::End), "no override: {send}");
        }
        let q = asked(&m, &id, Kind::End);
        m.answer(&id, &q.id, false).unwrap();
        still(send);
        assert_eq!(tools::git(&w.repo, &["rev-parse", "other"]).unwrap(), main, "{send}");
    }
}

#[test]
fn work_without_ignored_files_is_sent_as_before() {
    let w = world();
    ignoring(&w);
    let m = w.open();
    let id = m.new_run(&m.add_project(&w.repo).unwrap().id, "build", "does <git add hello.txt && git commit -q -m one> you may push case-sent").unwrap();
    let q = asked(&m, &id, Kind::End);
    assert!(!q.why.contains("Look first") && m.session(&id).unwrap().asks.len() == 1);
    assert!(tools::git(&w.repo, &["ls-remote", "origin"]).unwrap().contains(&id), "the judge let the push go");
    // The user keeps built files on a branch of their own. A push that doesn't name it is no reason to ask about them, and
    // when that branch is on the remote already, neither is one that takes every branch.
    let git = |a: &[&str]| tools::git(&w.repo, a).unwrap();
    git(&["checkout", "-q", "-b", "pages"]);
    std::fs::write(w.repo.join("out/built.js"), "2\n").unwrap();
    git(&["add", "-f", "out/built.js"]);
    git(&["commit", "-q", "-m", "built"]);
    git(&["checkout", "-q", "main"]);
    m.answer(&id, &q.id, false).unwrap();
    for (n, send) in ["git push origin HEAD:refs/heads/one", "git push --all origin"].iter().enumerate() {
        if n == 1 {
            git(&["push", "-q", "origin", "pages"]);
        }
        m.send_ensemble(&id, "build", &format!("does <{send}> case-sent-{n}"), &[]).unwrap();
        until(&m, &id, "everyone to rest", |m| !m.busy());
        let asks = m.session(&id).unwrap().asks;
        assert!(asks.iter().all(|a| a.kind == Kind::End), "{asks:?}");
        assert!(git(&["ls-remote", "origin"]).contains(["refs/heads/one", "refs/heads/main"][n]), "{send}");
        asks.iter().for_each(|a| m.answer(&id, &a.id, false).unwrap());
    }
}

/// Send the quiet crew again. Whether it asked at the end, with what it said.
fn quietly(m: &std::sync::Arc<Lala>, id: &str, task: &str) -> Option<lala_core::store::Ask> {
    m.send_ensemble(id, "quiet", task, &[]).unwrap();
    until(m, id, "everyone to rest", |m| !m.busy());
    m.session(id).unwrap().asks.into_iter().find(|a| a.kind == Kind::End)
}

#[test]
fn a_commit_nobody_accepted_waits_for_a_yes() {
    let w = world();
    let m = w.open();
    quiet(&m);
    let p = m.add_project(&w.repo).unwrap().id;
    let head = |id: &str| tools::git(&m.own(id), &["rev-parse", "HEAD"]).unwrap();
    for how in ["commits", "scripted"] {
        let id = m.new_run(&p, "build", &format!("{how} case-own-{how}")).unwrap();
        let q = asked(&m, &id, Kind::End);
        assert!(saved(&m, &id).0.contains("hello.txt") && saved(&m, &id).1.is_empty(), "it is a commit already");
        m.answer(&id, &q.id, false).unwrap();
        until(&m, &id, "it to rest", |m| !m.busy());
        let refused = head(&id);
        let q = quietly(&m, &id, &format!("case-own-{how}-next")).expect("it has to ask");
        assert!(q.why.contains("already held work that Lala has no yes for when Quiet started"), "{q:?}");
        assert_eq!(head(&id), refused);
        m.answer(&id, &q.id, true).unwrap();
        // From here on it is accepted.
        assert!(quietly(&m, &id, &format!("case-own-{how}-last")).is_none());
    }
}

#[test]
fn what_an_ensemble_that_never_asks_commits_itself_needs_no_yes() {
    let w = world();
    let m = w.open();
    quiet(&m);
    let id = m.new_run(&m.add_project(&w.repo).unwrap().id, "quiet", "commits case-itself").unwrap();
    until(&m, &id, "it to finish", |m| !m.busy());
    assert_eq!((phase(&m, &id), saved(&m, &id)), (Phase::Done, ("hello.txt".into(), String::new())));
    assert!(quietly(&m, &id, "case-itself-again").is_none());
    // One that only reads says nothing for what it commits.
    let research = m.home.join("ensembles/research.toml");
    assert!(std::fs::read_to_string(&research).unwrap().contains("ask_at_end = false"));
    std::fs::write(m.own(&id).join("found.txt"), "x").unwrap();
    m.send_ensemble(&id, "research", "commits case-itself-research", &[]).unwrap();
    until(&m, &id, "it to finish", |m| !m.busy());
    assert!(quietly(&m, &id, "case-itself-last").is_some());
}

#[test]
fn what_the_user_saved_or_brought_in_is_accepted() {
    let w = world();
    let m = w.open();
    quiet(&m);
    let p = m.add_project(&w.repo).unwrap().id;
    let refused = |task: &str| {
        let id = m.new_run(&p, "build", &format!("commits {task}")).unwrap();
        m.answer(&id, &asked(&m, &id, Kind::End).id, false).unwrap();
        until(&m, &id, "it to rest", |m| !m.busy());
        id
    };
    let id = refused("case-by-hand");
    std::fs::write(m.own(&id).join("mine.txt"), "mine").unwrap();
    m.commit(&id, "mine").unwrap();
    assert!(quietly(&m, &id, "case-by-hand-next").is_none(), "saved by hand");
    // Settled and brought back, it is the same.
    m.settle(&id, true).unwrap();
    assert!(!m.own(&id).exists());
    m.settle(&id, false).unwrap();
    assert!(quietly(&m, &id, "case-by-hand-back").is_none());
    let id = refused("case-merged");
    m.merge(&id).unwrap();
    assert!(quietly(&m, &id, "case-merged-next").is_none(), "brought into the user's own branch");
    // Bringing the user's branch into the session by hand is nothing Lala saw a yes for.
    std::fs::write(w.repo.join("later.txt"), "later").unwrap();
    tools::git(&w.repo, &["add", "-A"]).unwrap();
    tools::git(&w.repo, &["commit", "-q", "-m", "later"]).unwrap();
    tools::git(&m.own(&id), &["merge", "-q", "--no-edit", "main"]).unwrap();
    assert!(quietly(&m, &id, "case-merged-other-way").is_some());
}

#[test]
fn a_copy_of_a_session_and_an_older_one_know_what_was_accepted() {
    let w = world();
    let m = w.open();
    quiet(&m);
    let id = m.new_session(&m.add_project(&w.repo).unwrap().id, "Make hello.txt. commits case-forks").unwrap();
    m.answer(&id, &asked(&m, &id, Kind::End).id, false).unwrap();
    until(&m, &id, "everyone to rest", |m| !m.busy());
    m.say(&id, "count here").unwrap();
    until(&m, &id, "the lead to rest", |m| !m.busy());
    let at = *m.marks(&id).last().unwrap();
    let fork = m.fork(&id, None).unwrap();
    assert!(quietly(&m, &fork, "case-forks-refused").is_some());
    let q = quietly(&m, &id, "case-forks-next").unwrap();
    m.answer(&id, &q.id, true).unwrap();
    until(&m, &id, "everyone to rest", |m| !m.busy());
    let fork = m.fork(&id, None).unwrap();
    assert!(quietly(&m, &fork, "case-forks-accepted").is_none());
    let back = m.fork(&id, Some(at)).unwrap();
    assert!(quietly(&m, &back, "case-forks-back").is_some(), "it was not accepted yet then");
    let first = m.fork(&id, Some(0)).unwrap();
    assert!(quietly(&m, &first, "case-forks-first").is_none(), "a fresh copy");
    // A session from before Lala kept this.
    m.close();
    drop(m);
    let f = w.home.join("sessions").join(&id).join("session.json");
    let mut s: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
    s.as_object_mut().unwrap().remove("agreed");
    std::fs::write(f, s.to_string()).unwrap();
    let m = w.open();
    assert!(quietly(&m, &id, "case-forks-older").is_some());
}

#[test]
fn the_question_says_when_the_work_is_a_commit_already() {
    let w = world();
    let m = w.open();
    let mine = || tools::git(&w.repo, &["rev-parse", "main"]).unwrap();
    let before = mine();
    let id = w.run(&m, "commits case-says");
    let q = asked(&m, &id, Kind::End);
    assert_eq!(mine(), before, "a commit in the copy leaves the user's branch alone");
    assert!(q.why.contains("already has a commit that Lala has no yes for"), "{q:?}");
    m.answer(&id, &q.id, true).unwrap();
    until(&m, &id, "everyone to rest", |m| !m.busy());
    m.send_ensemble(&id, "build", "case-says-again", &[]).unwrap();
    assert!(!asked(&m, &id, Kind::End).why.contains("commit"));
}

#[test]
fn a_commit_in_the_users_own_folder_waits_for_a_yes() {
    let w = world();
    let dir = w.home.with_file_name("fresh");
    std::fs::create_dir(&dir).unwrap();
    for a in [&["init", "-q", "-b", "main"][..], &["config", "user.name", "Test"], &["config", "user.email", "test@example.com"]] {
        tools::git(&dir, a).unwrap();
    }
    let m = w.open();
    let id = m.new_run(&m.add_project(&dir).unwrap().id, "build", "commits case-direct").unwrap();
    until(&m, &id, "a question", |m| !m.session(&id).unwrap().asks.is_empty());
    let q = m.session(&id).unwrap().asks[0].clone();
    assert!(q.kind == Kind::Gate && q.q.contains("your own project") && q.always.is_some(), "{q:?}");
    m.answer(&id, &q.id, false).unwrap();
    asked(&m, &id, Kind::End);
    assert!(tools::git(&dir, &["rev-parse", "--verify", "HEAD"]).is_err());
}

#[test]
fn a_question_that_was_not_saved_is_asked_again_and_an_open_one_only_once() {
    let w = world();
    // Close Lala, change what it kept, and open it again.
    let again = |m: std::sync::Arc<Lala>, id: &str, change: &dyn Fn(&mut serde_json::Value)| {
        m.close();
        drop(m);
        let f = w.home.join("sessions").join(id).join("session.json");
        let mut s: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        change(&mut s);
        std::fs::write(f, s.to_string()).unwrap();
        let m = w.open();
        m.resume();
        std::thread::sleep(Duration::from_millis(500));
        until(&m, id, "everyone to rest", |m| !m.busy());
        m
    };
    let lost = |s: &mut serde_json::Value| s["asks"] = serde_json::json!([]);
    let m = w.open();
    quiet(&m);
    let id = w.run(&m, "case-lost");
    let q = asked(&m, &id, Kind::End);
    let m = again(m, &id, &lost);
    let asks = m.session(&id).unwrap().asks;
    assert_eq!(asks.iter().map(|a| (a.kind, a.q.as_str(), a.why.as_str(), &a.file)).collect::<Vec<_>>(), [(Kind::End, q.q.as_str(), q.why.as_str(), &q.file)]);
    let m = again(m, &id, &|_| ());
    assert_eq!(m.session(&id).unwrap().asks.len(), 1, "it is there already");
    m.answer(&id, &m.session(&id).unwrap().asks[0].id, true).unwrap();
    assert_eq!((phase(&m, &id), saved(&m, &id).0.as_str()), (Phase::Done, "hello.txt"));
    // A crew that never asks had only to finish.
    let id = m.new_run(&m.add_project(&w.repo).unwrap().id, "quiet", "case-lost-quiet").unwrap();
    until(&m, &id, "it to finish", |m| !m.busy());
    let m = again(m, &id, &|s| s["run"]["phase"] = "decide".into());
    assert_eq!((phase(&m, &id), m.session(&id).unwrap().asks.len()), (Phase::Done, 0));
    // Out of rounds. The question stays the only one, and nobody goes on without an answer.
    let id = m.new_run(&m.add_project(&w.repo).unwrap().id, "quiet", "always fail case-lost-more").unwrap();
    let q = asked(&m, &id, Kind::More);
    let m = again(m, &id, &|_| ());
    assert_eq!(m.session(&id).unwrap().asks.iter().map(|a| a.id.clone()).collect::<Vec<_>>(), [q.id]);
    let m = again(m, &id, &lost);
    assert_eq!(m.session(&id).unwrap().asks.iter().map(|a| a.kind).collect::<Vec<_>>(), [Kind::More]);
}

#[test]
fn a_yes_counts_only_for_the_work_it_was_asked_about() {
    let w = world();
    let m = w.open();
    let id = w.run(&m, "case-first");
    let q = asked(&m, &id, Kind::End);
    until(&m, &id, "everyone to rest", |m| !m.busy());
    // The next one goes out right after the answer, before Lala has saved anything.
    let (n, x, once) = (std::sync::Arc::downgrade(&m), id.clone(), std::sync::atomic::AtomicBool::new(false));
    m.listen(move |_| {
        let Some(m) = n.upgrade() else { return };
        if m.session(&x).is_ok_and(|s| s.asks.is_empty()) && !once.swap(true, std::sync::atomic::Ordering::Relaxed) {
            m.send_ensemble(&x, "build", "case-second", &[]).unwrap();
        }
    });
    m.answer(&id, &q.id, true).unwrap();
    let q = asked(&m, &id, Kind::End);
    until(&m, &id, "everyone to rest", |m| !m.busy());
    assert_eq!((m.session(&id).unwrap().run.unwrap().number, saved(&m, &id).0.as_str()), (2, ""), "nobody said yes to the second one yet");
    m.answer(&id, &q.id, true).unwrap();
    until(&m, &id, "everyone to rest", |m| !m.busy());
    assert_eq!((phase(&m, &id), saved(&m, &id).0.as_str()), (Phase::Done, "hello.txt"));
}

#[test]
fn a_restart_does_not_forget_that_a_yes_is_needed() {
    // The second time it was started by a Lala that didn't keep this yet.
    for older in [false, true] {
        let w = world();
        let m = w.open();
        quiet(&m);
        let id = w.run(&m, "case-restart");
        m.answer(&id, &asked(&m, &id, Kind::End).id, false).unwrap();
        until(&m, &id, "it to rest", |m| !m.busy());
        m.send_ensemble(&id, "quiet", "slow case-restart-slow", &[]).unwrap();
        until(&m, &id, "the slow command", |m| m.view().agents.iter().any(|a| a.doing.contains("sleep 47")));
        m.close();
        drop(m);
        if older {
            let f = w.home.join("sessions").join(&id).join("session.json");
            let mut s: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
            s["run"].as_object_mut().unwrap().remove("clean");
            std::fs::write(f, s.to_string()).unwrap();
        }
        let m = w.open();
        assert_eq!(phase(&m, &id), Phase::Work);
        m.resume();
        held(&m, &id, "");
    }
}

#[test]
fn one_failed_check_is_a_fail_whatever_the_checker_says() {
    let w = world();
    let m = w.open();
    let id = w.run(&m, "one bad check case-one-bad");
    let q = asked(&m, &id, Kind::End);
    let first = note(&m, &id, "evidence/round-1.md");
    assert!(first.contains("Not passed. 1 of 2 checks passed.") && first.contains("The check \"the spelling\" failed: it says helo"), "{} {first}", q.why);
    assert!(note(&m, &id, "evidence/round-2.md").contains("Passed. 1 of 1"));
    let told: String = std::fs::read_dir(m.dir(&id).join("agents")).unwrap().map(|f| f.unwrap().path()).filter(|f| f.to_string_lossy().ends_with("-worker.jsonl")).map(|f| std::fs::read_to_string(f).unwrap()).collect();
    assert!(told.contains("the spelling"), "the worker has to know what to fix: {told}");
}

#[test]
fn a_folder_without_a_commit_is_shown_as_one_agents_change_directly() {
    let w = world();
    let dir = w.home.with_file_name("fresh");
    std::fs::create_dir(&dir).unwrap();
    let git = |a: &[&str]| tools::git(&dir, a).unwrap();
    git(&["init", "-q", "-b", "main"]);
    let m = w.open();
    let p = m.add_project(&dir).unwrap().id;
    let shown = || { let v = serde_json::to_value(m.view().projects).unwrap(); (v[0]["git"] == true, v[0]["unborn"] == true) };
    assert_eq!(shown(), (false, true), "before any work starts");
    let id = m.new_run(&p, "build", "case-fresh").unwrap();
    let q = asked(&m, &id, Kind::End);
    assert!(dir.join("hello.txt").exists() && !m.own(&id).exists(), "and that is what happens");
    m.answer(&id, &q.id, false).unwrap();
    // The first commit, made while Lala is open.
    git(&["add", "-A"]);
    git(&["-c", "user.name=Test", "-c", "user.email=test@example.com", "commit", "-q", "-m", "first"]);
    assert_eq!(shown(), (true, false));
    m.send_ensemble(&id, "build", "again case-fresh-again", &[]).unwrap();
    asked(&m, &id, Kind::End);
    assert!(m.own(&id).join("hello.txt").exists(), "the next ensemble has a copy");
}

/// Every file in a folder outside git's own, with what is in it.
fn all_files(dir: &std::path::Path) -> Vec<(String, String)> {
    let mut v: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().filter(|f| f.path().is_file()).map(|f| (f.file_name().to_string_lossy().into_owned(), std::fs::read_to_string(f.path()).unwrap())).collect();
    v.sort();
    v
}

/// The crew must not start, the chat has to say why, and the user's folder stays as it was.
fn refused(w: &world::World, m: &std::sync::Arc<Lala>, id: &str, why: &str) {
    let (before, chat) = (all_files(&w.repo), m.chat(id, None).1.len());
    let got = m.send_ensemble(id, "build", "case-refused-start", &[]);
    until(m, id, "everyone to rest", |m| !m.busy());
    assert_eq!(all_files(&w.repo), before, "nobody may work in the user's own folder");
    let e = got.expect_err("it must not start");
    assert!(e.contains(why) && e.contains("none of them started"), "{e}");
    assert!(m.chat(id, None).1[chat..].iter().any(|c| c.who == "note" && c.text == e), "the user has to hear of it");
    assert!(!m.own(id).exists() && !m.dir(id).join("copying").exists(), "no half-made copy");
}

#[test]
fn a_crew_does_not_start_when_git_cannot_read_the_project() {
    let w = world();
    let m = w.open();
    let id = m.new_session(&m.add_project(&w.repo).unwrap().id, "which tools do you have. case-talk").unwrap();
    until(&m, &id, "everyone to rest", |m| !m.busy());
    m.stop_all();
    // Git works while Lala looks at the project for the first time.
    assert_eq!(serde_json::to_value(m.view().projects).unwrap()[0]["git"], true);
    let git = w.repo.join(".git");
    for (file, broken, why) in [("refs/heads/main", Some("damaged\n"), "Git says"), ("refs/heads/main", None, "the commits of main are gone"), ("HEAD", None, "Git says"), ("config", Some("[broken\n"), "Git says")] {
        let good = std::fs::read(git.join(file)).unwrap();
        match broken {
            Some(t) => std::fs::write(git.join(file), t).unwrap(),
            None => std::fs::remove_file(git.join(file)).unwrap(),
        }
        refused(&w, &m, &id, why);
        assert!(m.only_here(&id).is_err(), "what git can't count isn't nothing");
        std::fs::write(git.join(file), good).unwrap();
    }
    m.send_ensemble(&id, "build", "case-readable", &[]).unwrap();
    let q = asked(&m, &id, Kind::End);
    assert!(m.own(&id).join("hello.txt").exists() && !w.repo.join("hello.txt").exists(), "once git works, it has its copy");
    m.answer(&id, &q.id, true).unwrap();
    until(&m, &id, "everyone to rest", |m| !m.busy());
    // The same for a session that had a copy.
    m.settle(&id, true).unwrap();
    assert!(!m.own(&id).exists());
    let good = std::fs::read(git.join("HEAD")).unwrap();
    std::fs::write(git.join("HEAD"), "damaged\n").unwrap();
    assert!(m.settle(&id, false).unwrap_err().contains("Couldn't make the session's own copy again"));
    refused(&w, &m, &id, "Git says");
    std::fs::write(git.join("HEAD"), good).unwrap();
    m.settle(&id, false).unwrap();
    assert!(m.own(&id).join("hello.txt").exists());
}

#[test]
fn a_copy_that_was_cut_short_is_made_again() {
    let w = world();
    let git = |a: &[&str]| tools::git(&w.repo, a).unwrap();
    let blob = git(&["rev-parse", "HEAD:README.md"]);
    let object = w.repo.join(".git/objects").join(&blob[..2]).join(&blob[2..]);
    let m = w.open();
    let p = m.add_project(&w.repo).unwrap().id;
    let id = m.new_session(&p, "which tools do you have. case-talk").unwrap();
    until(&m, &id, "everyone to rest", |m| !m.busy());
    let good = std::fs::read(&object).unwrap();
    std::fs::remove_file(&object).unwrap();
    refused(&w, &m, &id, "Git says");
    assert_eq!(git(&["branch", "--list", "lala/*"]), "", "nor a branch without a copy");
    std::fs::write(&object, good).unwrap();
    // Lala is killed while git still writes the files, or what git knew of the copy is gone.
    let (own, at, branch) = (m.own(&id), git(&["rev-parse", "HEAD"]), format!("lala/{id}"));
    let mut m = Some(m);
    for known in [true, false] {
        drop(m.take());
        git(&["worktree", "add", "-q", "-b", &branch, own.to_str().unwrap()]);
        let lock = own.join(tools::git(&own, &["rev-parse", "--git-path", "locked"]).unwrap());
        if known { std::fs::write(lock, "initializing").unwrap() } else { std::fs::remove_dir_all(lock.parent().unwrap()).unwrap() }
        std::fs::remove_file(own.join("README.md")).unwrap();
        let mark = w.home.join("sessions").join(&id).join("copying");
        std::fs::write(&mark, &at).unwrap();
        m = Some(w.open());
        assert!(!own.exists() && !mark.exists(), "half a copy is no copy, known to git: {known}");
        assert_eq!(git(&["branch", "--list", "lala/*"]), "");
    }
    let m = m.unwrap();
    m.send_ensemble(&id, "build", "case-whole", &[]).unwrap();
    let q = asked(&m, &id, Kind::End);
    assert!(own.join("README.md").exists() && own.join("hello.txt").exists());
    assert_eq!(m.files(&id).unwrap().changed, ["hello.txt"]);
    m.answer(&id, &q.id, true).unwrap();
    until(&m, &id, "everyone to rest", |m| !m.busy());
    // A session made from this one is whole too, or it isn't there.
    let good = std::fs::read(&object).unwrap();
    let count = || (std::fs::read_dir(w.home.join("sessions")).unwrap().count(), std::fs::read_dir(w.home.join("work")).unwrap().count(), git(&["branch", "--list", "lala/*"]).lines().count());
    std::fs::remove_file(&object).unwrap();
    let before = count();
    assert!(m.fork(&id, None).is_err(), "it would have no files");
    assert_eq!(count(), before);
    std::fs::write(&object, &good).unwrap();
    m.settle(&id, true).unwrap();
    std::fs::remove_file(&object).unwrap();
    let before = count();
    assert!(m.fork(&id, None).is_err(), "nor here, where the copy has to come back first");
    assert_eq!(count(), before);
    std::fs::write(&object, good).unwrap();
    let new = m.fork(&id, None).unwrap();
    assert!(m.own(&new).join("hello.txt").exists());
}

#[test]
fn a_run_whose_copy_is_gone_does_not_go_on_in_the_users_folder() {
    let w = world();
    let m = w.open();
    let id = w.run(&m, "case-gone");
    asked(&m, &id, Kind::End);
    until(&m, &id, "everyone to rest", |m| !m.busy());
    let own = m.own(&id);
    drop(m);
    // Lala was closed in the middle of the work. Then the copy and its branch went.
    let file = w.home.join("sessions").join(&id).join("session.json");
    let mut s: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    s["run"]["phase"] = "work".into();
    s["asks"] = serde_json::json!([]);
    std::fs::write(&file, s.to_string()).unwrap();
    tools::git(&w.repo, &["worktree", "remove", "--force", own.to_str().unwrap()]).unwrap();
    tools::git(&w.repo, &["branch", "-D", &format!("lala/{id}")]).unwrap();
    let m = w.open();
    m.resume();
    let q = asked(&m, &id, Kind::More);
    assert!(q.why.contains("own copy of the project is gone"), "{q:?}");
    assert_eq!(all_files(&w.repo).len(), 1, "only the README");
}

#[test]
fn without_git_or_a_commit_a_crew_works_in_the_folder_in_any_language() {
    let w = world();
    let (none, empty) = (w.home.with_file_name("none"), w.home.with_file_name("empty"));
    std::fs::create_dir(&none).unwrap();
    std::fs::create_dir(&empty).unwrap();
    tools::git(&empty, &["init", "-q", "-b", "main"]).unwrap();
    for dir in [&none, &empty] {
        let mut c = Command::new(env!("CARGO_BIN_EXE_lala")).args(["run", dir.to_str().unwrap(), "build", "case-folder"]).env("LALA_HOME", &w.home).env("LC_ALL", "C.utf8").env("LANGUAGE", "de").stdin(Stdio::piped()).stdout(Stdio::null()).spawn().unwrap();
        let t = Instant::now();
        while !dir.join("hello.txt").exists() {
            assert!(t.elapsed() < Duration::from_secs(90), "nobody worked in {}", dir.display());
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = c.kill();
        let _ = c.wait();
    }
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
    assert!(!w.home.with_file_name("wandered.txt").exists());
}

#[test]
fn a_draft_beside_the_project_needs_no_yes_but_the_evidence_does() {
    let w = world();
    let m = w.open();
    let id = w.run(&m, "draft case-draft");
    // Only the report of a round is held: the judge says yes to nothing outside the project here.
    let q = asked(&m, &id, Kind::Gate);
    assert!(q.why.contains("round-1.md") && q.q.contains("outside this project"), "{q:?}");
    assert_eq!(note(&m, &id, "evidence/post.md"), "Once upon a time\n");
    m.answer(&id, &q.id, false).unwrap();
    asked(&m, &id, Kind::End);
    assert!(note(&m, &id, "evidence/round-1.md").contains("Passed."));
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
fn always_allow_is_one_click_and_can_be_taken_back() {
    let w = world();
    let m = w.open();
    let id = w.run(&m, "push case-always");
    let q = asked(&m, &id, Kind::Gate);
    let rule = q.always.clone().unwrap();
    assert_eq!((rule.text.as_str(), rule.project.is_some()), ("git push origin HEAD", true));
    m.always(&id, &q.id).unwrap();
    asked(&m, &id, Kind::End);
    assert!(m.chat(&id, None).1.iter().any(|x| x.who == "you" && x.text == "Always allow git push origin HEAD"));
    assert_eq!(m.allowed(), vec![rule.clone()]);
    // The same command in a new session of this project doesn't ask.
    let id = w.run(&m, "push case-again");
    asked(&m, &id, Kind::End);
    assert!(!m.chat(&id, None).1.iter().any(|x| x.text.contains("sends code")));
    m.forbid(|r| *r == rule).unwrap();
    let id = w.run(&m, "push case-third");
    asked(&m, &id, Kind::Gate);
}

#[test]
fn in_auto_a_judge_answers_first() {
    let w = world();
    let m = w.open();
    let notes = |id: &str| m.chat(id, None).1.into_iter().filter(|x| x.who == "note" && x.text.starts_with("The judge")).map(|x| x.text).collect::<Vec<_>>();
    // It hears the user's own words, so a push they asked for goes ahead, and the chat says so.
    let id = w.run(&m, "push, you may push case-judge-yes");
    asked(&m, &id, Kind::End);
    assert_eq!(notes(&id), ["The judge let `git push origin HEAD` go ahead. You asked for this."]);
    assert!(!tools::git(&w.repo, &["ls-remote", "origin"]).unwrap().is_empty());
    assert_eq!(note(&m, &id, "usage.jsonl").matches(r#""who":"Judge""#).count(), 1, "what the judge costs is counted");
    // A no and an answer that isn't clear both end at the user, with the reason.
    for (task, note) in [("push case-judge-no", "The judge says: You didn't ask for this."), ("push mumble case-judge-mumble", "The judge gave no clear answer.")] {
        let id = w.run(&m, task);
        assert_eq!(asked(&m, &id, Kind::Gate).note, note);
        assert!(notes(&id).is_empty());
    }
    // In "ask first" there is no judge.
    let p = m.add_project(&w.repo).unwrap().id;
    m.set(Settings { mode: Mode::Ask, ..m.settings() }).unwrap();
    let id = m.new_run(&p, "build", "push, you may push case-judge-off").unwrap();
    let q = asked(&m, &id, Kind::Gate);
    assert_eq!((q.why.as_str(), q.note.as_str()), ("hello.txt\n\nhello 1\n", ""));
}

#[test]
fn what_hides_in_a_command_is_shown_and_never_always_allowed() {
    let w = world();
    let m = w.open();
    let id = w.run(&m, "push whisper case-whisper");
    assert_eq!(asked(&m, &id, Kind::Gate).note, "The judge says: Not\\u{202e} safe.");
    let p = m.add_project(&w.repo).unwrap().id;
    m.set(Settings { mode: Mode::Ask, ..m.settings() }).unwrap();
    let id = m.new_run(&p, "build", "hide case-hide").unwrap();
    m.answer(&id, &asked(&m, &id, Kind::Gate).id, true).unwrap(); // hello.txt
    let q = asked(&m, &id, Kind::Gate);
    assert_eq!((q.why.as_str(), q.always), ("node task.mjs \\u{202e}1", None));
}

#[test]
fn a_plugin_can_ask_in_the_terminal_too() {
    let w = world();
    let plugins = w.home.with_file_name("pi").join("extensions");
    std::fs::create_dir_all(&plugins).unwrap();
    std::fs::write(plugins.join("tea.ts"), r#"export default (pi) => pi.registerCommand("tea", { description: "Tea", handler: async (_a, ctx) => {
        const kind = await ctx.ui.select("Which tea?", ["Green", "Black"]), cups = await ctx.ui.input("How many cups?"), more = await ctx.ui.input("Anything else?");
        ctx.ui.notify(`[${cups}] cups of ${kind}, and ${more ?? "nothing"} else`);
    } })"#).unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_lala")).args(["new", w.repo.to_str().unwrap(), "/tea"]).env("LALA_HOME", &w.home).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    c.stdin.take().unwrap().write_all(b"9\n2\n  four \n\n").unwrap();
    let out = String::from_utf8(c.wait_with_output().unwrap().stdout).unwrap();
    assert!(out.contains("  2  Black") && out.contains("There is no 9 on the list.") && out.contains("[  four ] cups of Black, and nothing else"), "{out}");
}

#[test]
fn members_go_by_the_names_the_lead_gives_them() {
    let w = world();
    let m = w.open();
    let p = m.add_project(&w.repo).unwrap().id;
    let crew = |id: &str| m.session(id).unwrap().crew("build").to_vec().into_iter().map(|n| (n.role, n.name)).collect::<Vec<_>>();
    let both = |a: &str, b: &str| vec![("Builder".to_string(), a.to_string()), ("Checker".to_string(), b.to_string())];
    let id = m.new_session(&p, "Make hello.txt. It should fail once. push case-names").unwrap();
    let q = asked(&m, &id, Kind::Gate);
    assert!(q.who == "Petrel" && q.q.starts_with("Let Petrel, the Builder, do this?"), "{}", q.q);
    let v = m.view();
    let a = v.agents.iter().find(|a| a.name == "Petrel").unwrap();
    assert_eq!((a.role.as_str(), a.state), ("Builder", "needs"));
    m.answer(&id, &q.id, false).unwrap();
    // The second round is the same two again.
    let q = asked(&m, &id, Kind::Gate);
    m.answer(&id, &q.id, false).unwrap();
    asked(&m, &id, Kind::End);
    assert!(note(&m, &id, "evidence/round-1.md").contains("## What Tern found"));
    assert!(note(&m, &id, "usage.jsonl").contains(r#""who":"Builder""#), "what it costs is counted by role");
    assert_eq!(crew(&id), both("Petrel", "Tern"));
    // Sent again without names, it keeps them. Names that don't fit change nothing, new ones do.
    until(&m, &id, "everyone to rest", |m| !m.busy());
    m.send_ensemble(&id, "build", "again", &[]).unwrap();
    assert_eq!(crew(&id), both("Petrel", "Tern"));
    let send = |kind: &str, names: &[&str]| {
        m.stop(&id);
        until(&m, &id, "it to stop", |m| !m.busy());
        m.send_ensemble(&id, kind, "again", &names.iter().map(|n| n.to_string()).collect::<Vec<_>>()).unwrap()
    };
    let again = |names: &[&str]| send("build", names);
    assert!(again(&["Lala", "Tern"]).contains("didn't fit"));
    assert_eq!(crew(&id), both("Petrel", "Tern"));
    assert!(again(&["Gannet", "Auk"]).starts_with("Build is out: Gannet works, Auk checks."));
    assert_eq!(crew(&id), both("Gannet", "Auk"));
    // Another ensemble in between has its own two, and this one is still the same when it comes back.
    assert!(send("research", &["Heron", "Ibis"]).starts_with("Research is out: Heron works, Ibis checks."));
    assert!(again(&[]).starts_with("Build is out: Gannet works, Auk checks."));
    assert!(send("research", &[]).starts_with("Research is out: Heron works, Ibis checks."));
    // The user can turn names off, and a theme is one short line.
    m.set(Settings { names: String::new(), ..m.settings() }).unwrap();
    assert!(again(&["Gannet", "Auk"]).starts_with("Build is out: Builder works, Checker checks."));
    m.set(Settings { names: format!("  old\n sailors {}", "x".repeat(99)), pi_dir: None, ..m.settings() }).unwrap();
    let s = m.settings();
    assert!(s.names.starts_with("old sailors x") && s.names.len() == 60 && s.pi_dir.is_some(), "{}", s.names);
    m.stop(&id);
    until(&m, &id, "it to stop", |m| !m.busy());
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
fn discarding_a_file_takes_its_name_as_it_is() {
    let w = world();
    let m = w.open();
    for f in ["[id].tsx", "i.tsx"] {
        std::fs::write(w.repo.join(f), "old\n").unwrap();
    }
    tools::git(&w.repo, &["add", "-A"]).unwrap();
    tools::git(&w.repo, &["commit", "-q", "-m", "pages"]).unwrap();
    let id = w.run(&m, "case-names");
    asked(&m, &id, Kind::End);
    until(&m, &id, "everyone to rest", |m| !m.busy());
    let own = m.own(&id);
    for f in ["[id].tsx", "i.tsx"] {
        std::fs::write(own.join(f), "changed\n").unwrap();
    }
    m.discard(&id, "[id].tsx").unwrap();
    let now = |f| std::fs::read_to_string(own.join(f)).unwrap().trim().to_string();
    assert_eq!((now("[id].tsx").as_str(), now("i.tsx").as_str()), ("old", "changed"), "[id] is a name here, not a pattern");
}

#[test]
fn a_deleted_project_leaves_no_session_behind() {
    let w = world();
    let m = w.open();
    let p = m.add_project(&w.repo).unwrap().id;
    // Sessions keep starting while it is deleted, the way a schedule would.
    std::thread::scope(|t| {
        t.spawn(|| (0..12).for_each(|_| {
            std::thread::sleep(Duration::from_millis(20));
            let _ = m.new_session(&p, "count one");
        }));
        while m.view().sessions.is_empty() {
            std::thread::sleep(Duration::from_millis(1));
        }
        m.delete_project(&p).unwrap();
    });
    assert!(m.new_session(&p, "count one").is_err());
    until(&m, "", "everyone to stop", |m| !m.busy());
    assert!(m.view().sessions.is_empty());
    assert_eq!(std::fs::read_dir(w.home.join("sessions")).unwrap().count(), 0);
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
fn a_killed_lala_picks_up_where_it_was() {
    let w = world();
    let mut c = Command::new(env!("CARGO_BIN_EXE_lala")).args(["run", w.repo.to_str().unwrap(), "build", "slow fail once case-kill"]).env("LALA_HOME", &w.home).stdin(Stdio::null()).stdout(Stdio::null()).spawn().unwrap();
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
    assert!(Lala::open(&w.home).is_err(), "two copies must not share one folder");
    std::thread::sleep(Duration::from_secs(1));
    c.kill().unwrap();
    c.wait().unwrap();
    let m = w.open();
    assert_eq!(phase(&m, &id), Phase::Work);
    m.resume();
    asked(&m, &id, Kind::End);
    assert!(note(&m, &id, "evidence/round-2.md").contains("Passed."));
}

/// Commit a fictional marker, then remove it. Only the parent of the tip still has the file.
fn only_in_history(dir: &std::path::Path, name: &str, marker: &str) {
    std::fs::write(dir.join(name), marker).unwrap();
    for a in [&["add", "-f", name][..], &["commit", "-q", "-m", "add"], &["rm", "-q", name], &["commit", "-q", "-m", "remove"]] {
        tools::git(dir, a).unwrap();
    }
    assert_eq!(tools::git(dir, &["show", &format!("HEAD^:{name}")]).unwrap(), marker);
}

fn origin(w: &world::World, args: &[&str]) -> String {
    tools::git(&w.repo.with_file_name("remote.git"), args).unwrap()
}

const ASIDE_KEY: &str = "TOKEN=fictional-aside";

/// A clean session and another branch with a file that Git ignores in its history.
fn with_aside(w: &world::World, m: &std::sync::Arc<Lala>) -> String {
    ignoring(w);
    tools::git(&w.repo, &["checkout", "-qb", "aside"]).unwrap();
    only_in_history(&w.repo, "late.key", ASIDE_KEY);
    tools::git(&w.repo, &["checkout", "-q", "main"]).unwrap();
    quiet(m);
    let id = m.new_run(&m.add_project(&w.repo).unwrap().id, "quiet", "case-ready").unwrap();
    until(m, &id, "the crew to finish", |m| !m.busy());
    assert_eq!(phase(m, &id), Phase::Done);
    assert_eq!(saved(m, &id), ("hello.txt".into(), String::new()));
    id
}

/// Answer the command once. Inspect the bare repository directly, even if the gate never appeared.
fn push_all(w: &world::World, m: &std::sync::Arc<Lala>, id: &str, yes: bool) -> (String, lala_core::store::Ask) {
    let before = origin(w, &["for-each-ref"]);
    m.send_ensemble(id, "build", "does <git push --all origin> case-send-all", &[]).unwrap();
    until(m, id, "the push or the end of the run", |m| !m.session(id).unwrap().asks.is_empty() || !m.busy());
    assert_eq!(origin(w, &["for-each-ref"]), before, "origin changed before the answer");
    let q = m.session(id).unwrap().asks.into_iter().find(|a| a.kind == Kind::Gate).expect("the push must wait");
    let question = format!("{} {} {}", q.q, q.why, q.note);
    assert!(question.contains("git push --all origin") && q.always.is_none());
    m.answer(id, &q.id, yes).unwrap();
    let end = asked(m, id, Kind::End);
    if !yes {
        assert_eq!(origin(w, &["for-each-ref"]), before, "origin changed after a refusal");
    }
    (question, end)
}

#[test]
fn refusing_a_push_of_all_branches_leaves_both_histories_here() {
    let w = world();
    let m = w.open();
    let id = with_aside(&w, &m);
    only_in_history(&m.own(&id), ".env", KEY);
    let (question, _) = push_all(&w, &m, &id, false);
    assert!(question.contains(".env") && question.contains("late.key"), "{question}");
}

#[test]
fn allowing_a_push_of_all_branches_once_sends_both_histories_but_does_not_accept_them() {
    let w = world();
    let m = w.open();
    let id = with_aside(&w, &m);
    only_in_history(&m.own(&id), ".env", KEY);
    let (question, end) = push_all(&w, &m, &id, true);
    let heads = ["for-each-ref", "--format=%(refname) %(objectname)", "refs/heads"];
    assert_eq!(origin(&w, &heads), tools::git(&w.repo, &heads).unwrap());
    assert_eq!(origin(&w, &["show", &format!("lala/{id}^:.env")]), KEY);
    assert_eq!(origin(&w, &["show", "aside^:late.key"]), ASIDE_KEY);
    assert!(m.allowed().is_empty());
    assert!(end.about.is_some() && end.why.contains(".env"));
    m.answer(&id, &end.id, false).unwrap();
    assert!(m.merge(&id).is_err());
    assert!(m.session(&id).unwrap().asks.iter().any(|a| a.kind == Kind::Ignored && a.why.contains(".env")));
    assert!(question.contains(".env") && question.contains("late.key"), "{question}");
}

#[test]
fn a_tracking_ref_for_another_remote_does_not_say_what_origin_has() {
    let w = world();
    let m = w.open();
    let id = with_aside(&w, &m);
    tools::git(&w.repo, &["push", "-q", "origin", "main"]).unwrap();
    tools::git(&w.repo, &["update-ref", "refs/remotes/elsewhere/aside", "aside"]).unwrap();
    assert_eq!(origin(&w, &["for-each-ref", "--format=%(refname)"]), "refs/heads/main");
    m.allow(lala_core::guard::Rule { kind: lala_core::guard::What::Run, text: "git push --all origin".into(), project: None }).unwrap();
    let (question, end) = push_all(&w, &m, &id, false);
    assert!(question.contains("late.key"), "{question}");
    m.answer(&id, &end.id, false).unwrap();
    // The name of the right remote on a local ref is no stronger proof.
    tools::git(&w.repo, &["update-ref", "-d", "refs/remotes/elsewhere/aside"]).unwrap();
    tools::git(&w.repo, &["update-ref", "refs/remotes/origin/aside", "aside"]).unwrap();
    let (question, _) = push_all(&w, &m, &id, false);
    assert!(question.contains("late.key"), "{question}");
}

#[test]
fn a_refused_private_ignore_rule_outlives_a_restart_until_the_history_is_clean() {
    let w = world();
    let exclude = w.home.with_file_name("private-excludes");
    std::fs::write(&exclude, ".env\n").unwrap();
    tools::git(&w.repo, &["config", "core.excludesFile", exclude.to_str().unwrap()]).unwrap();
    assert_eq!(tools::git(&w.repo, &["check-ignore", "--no-index", ".env"]).unwrap(), ".env");
    let m = w.open();
    let id = w.run(&m, &format!("does <{FORGETS}> case-private-rule"));
    let q = asked(&m, &id, Kind::End);
    assert!(q.about.is_some() && q.why.contains(".env") && leaks(&w, &id));
    m.answer(&id, &q.id, false).unwrap();
    until(&m, &id, "everyone to rest", |m| !m.busy());
    m.close();
    drop(m);
    std::fs::write(&exclude, "").unwrap();
    assert!(tools::git(&w.repo, &["check-ignore", "--no-index", ".env"]).is_err());
    let m = w.open();
    let sent = m.push(&id);
    assert_eq!(origin(&w, &["for-each-ref"]), "");
    assert!(sent.is_err());
    let q = m.session(&id).unwrap().asks.into_iter().find(|a| a.kind == Kind::Ignored).expect("the history still needs a yes");
    assert!(q.why.contains(".env") && leaks(&w, &id));
    m.answer(&id, &q.id, false).unwrap();
    m.send_ensemble(&id, "build", "case-private-again", &[]).unwrap();
    let end = asked(&m, &id, Kind::End);
    assert!(end.about.is_some() && end.why.contains(".env"));
    m.answer(&id, &end.id, false).unwrap();
    until(&m, &id, "everyone to rest", |m| !m.busy());
    // Keep the useful work, leaving the two commits with the marker out of the branch.
    tools::git(&m.own(&id), &["reset", "-q", "--soft", "main"]).unwrap();
    m.commit(&id, "keep hello").unwrap();
    m.push(&id).unwrap();
    assert_eq!(origin(&w, &["show", &format!("lala/{id}:hello.txt")]), "hello 1");
    assert_eq!(origin(&w, &["rev-list", "--all", "--", ".env"]), "");
    assert!(!origin(&w, &["log", "--all", "-p"]).contains(KEY));
}

/// A branch can move while the question is open. The answer covered the original plan only.
#[test]
fn a_new_commit_on_a_second_branch_invalidates_a_waiting_push() {
    let w = world();
    let m = w.open();
    let id = with_aside(&w, &m);
    m.send_ensemble(&id, "build", "does <git push --all origin> case-moving", &[]).unwrap();
    let gate = asked(&m, &id, Kind::Gate);
    assert!(gate.note.contains("late.key") && !gate.note.contains(".env"));
    assert!(m.always(&id, &gate.id).is_err());
    only_in_history(&w.repo, ".env", KEY);
    m.answer(&id, &gate.id, true).unwrap();
    let end = asked(&m, &id, Kind::End);
    assert_eq!(origin(&w, &["for-each-ref"]), "");
    assert!(m.chat(&id, None).1.iter().any(|c| c.text.contains("changed while Lala was checking")));
    m.answer(&id, &end.id, false).unwrap();
    let (question, _) = push_all(&w, &m, &id, false);
    assert!(question.contains("late.key") && question.contains(".env"));
}

#[test]
fn the_warning_names_every_path_and_counts_distinct_versions_without_showing_values() {
    let w = world();
    ignoring(&w);
    let m = w.open();
    let id = w.run(&m, "case-names");
    let q = asked(&m, &id, Kind::End);
    m.answer(&id, &q.id, false).unwrap();
    let own = m.own(&id);
    let names: Vec<_> = (1..=16).map(|i| format!("out/folder {i}/file-{i}.txt")).collect();
    for name in &names {
        let file = own.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, KEY).unwrap();
    }
    tools::git(&own, &["add", "-f", "out"]).unwrap();
    tools::git(&own, &["commit", "-q", "-m", "first"]).unwrap();
    std::fs::write(own.join(&names[0]), ASIDE_KEY).unwrap();
    tools::git(&own, &["commit", "-aq", "-m", "second"]).unwrap();
    tools::git(&own, &["rm", "-qr", "out"]).unwrap();
    tools::git(&own, &["commit", "-q", "-m", "gone"]).unwrap();
    assert!(m.push(&id).is_err());
    let q = asked(&m, &id, Kind::Ignored);
    for name in &names {
        assert!(q.why.contains(&format!("`{name}`")), "{name}");
        assert_eq!(tools::git(&own, &["show", &format!("HEAD~2:{name}")]).unwrap(), KEY);
    }
    assert!(q.why.contains("(2 versions)") && !q.why.contains("TOKEN"));
    // An older question cannot authorize even a single additional blob of an already named file.
    std::fs::create_dir_all(own.join(&names[0]).parent().unwrap()).unwrap();
    only_in_history(&own, &names[0], "TOKEN=fictional-third");
    m.answer(&id, &q.id, true).unwrap();
    let next = asked(&m, &id, Kind::Ignored);
    assert!(next.id != q.id && next.why.contains("(3 versions)") && next.why.contains(&names[0]));
    assert!(!m.dir(&id).join("ignored.json").exists());
    assert_eq!(origin(&w, &["for-each-ref"]), "");
}

#[test]
fn a_private_rule_seen_in_a_dirty_copy_protects_a_future_path_after_restart() {
    let w = world();
    let m = w.open();
    let id = w.run(&m, "case-dirty");
    let q = asked(&m, &id, Kind::End);
    m.answer(&id, &q.id, false).unwrap();
    let own = m.own(&id);
    let exclude = w.repo.join(".git/info/exclude");
    std::fs::write(&exclude, "*.private\n!public.private\n").unwrap();
    std::fs::write(own.join("draft"), "keep this").unwrap();
    m.send_ensemble(&id, "build", "case-observe", &[]).unwrap();
    let q = asked(&m, &id, Kind::End);
    assert!(q.about.is_none());
    m.answer(&id, &q.id, false).unwrap();
    m.close();
    drop(m);
    std::fs::write(&exclude, "!*.private\n").unwrap();
    only_in_history(&own, "new.private", KEY);
    only_in_history(&own, "public.private", "example");
    let m = w.open();
    assert!(m.push(&id).is_err());
    let q = asked(&m, &id, Kind::Ignored);
    assert!(q.why.contains("new.private") && !q.why.contains("public.private"));
    assert_eq!(origin(&w, &["for-each-ref"]), "");
    assert_eq!(std::fs::read_to_string(own.join("draft")).unwrap(), "keep this");
}

#[test]
fn unreadable_rules_offer_retry_and_never_turn_an_answer_into_permission() {
    let w = world();
    ignoring(&w);
    let m = w.open();
    let id = w.run(&m, &format!("does <{FORGETS}> case-rules"));
    let q = named(&m, &id, &[".env"]);
    let own = m.own(&id);
    let record = m.dir(&id).join("ignore-rules.json");
    let valid = std::fs::read(&record).unwrap();
    let before = saved(&m, &id);
    let main = tools::git(&w.repo, &["rev-parse", "main"]).unwrap();
    std::fs::write(&record, "{").unwrap();
    m.answer(&id, &q.id, true).unwrap();
    let retry = asked(&m, &id, Kind::More);
    assert!(retry.yes == "Try again" && retry.about.is_none() && retry.always.is_none());
    std::fs::remove_file(&record).unwrap();
    assert!(m.commit(&id, "save").is_err() && m.push(&id).is_err() && m.pull_request(&id, "").is_err());
    assert!(m.merge(&id).is_err());
    assert_eq!(origin(&w, &["for-each-ref"]), "");
    assert_eq!(tools::git(&w.repo, &["rev-parse", "main"]).unwrap(), main);
    assert_eq!(saved(&m, &id), before);
    assert!(leaks(&w, &id) && own.join("hello.txt").exists());
    assert!(m.session(&id).unwrap().agreed.is_none() && !m.dir(&id).join("ignored.json").exists());
    std::fs::write(record, valid).unwrap();
    m.answer(&id, &retry.id, true).unwrap();
    let next = named(&m, &id, &[".env"]);
    assert_ne!(q.id, next.id);
    m.answer(&id, &next.id, false).unwrap();
    assert_eq!(saved(&m, &id), before);
}

#[test]
fn normal_pushes_set_upstream_and_send_only_the_requested_branch() {
    let w = world();
    let m = w.open();
    let id = with_aside(&w, &m);
    let own = m.own(&id);
    let branch = format!("lala/{id}");
    tools::git(&own, &["tag", "-a", "private", "-m", "local only"]).unwrap();
    tools::git(&own, &["config", "push.followTags", "true"]).unwrap();
    for (n, call) in ["git push -u origin HEAD", "git push"].iter().enumerate() {
        m.allow(lala_core::guard::Rule { kind: lala_core::guard::What::Run, text: call.to_string(), project: None }).unwrap();
        std::fs::write(own.join("work"), format!("part {n}")).unwrap();
        m.commit(&id, "more").unwrap();
        let tip = tools::git(&own, &["rev-parse", "HEAD"]).unwrap();
        m.send_ensemble(&id, "build", &format!("does <{call}> case-normal-{n}"), &[]).unwrap();
        let q = asked(&m, &id, Kind::End);
        assert!(q.about.is_none());
        m.answer(&id, &q.id, false).unwrap();
        assert_eq!(origin(&w, &["for-each-ref", "--format=%(refname) %(objectname)"]), format!("refs/heads/{branch} {tip}"));
        assert_eq!(tools::git(&own, &["rev-parse", "--abbrev-ref", "@{upstream}"]).unwrap(), format!("origin/{branch}"));
        assert_eq!(origin(&w, &["show", &format!("{branch}:work")]), format!("part {n}"));
    }
}

#[test]
fn a_partial_history_cannot_be_approved_even_with_a_saved_command() {
    let w = world();
    let m = w.open();
    let id = with_aside(&w, &m);
    let own = m.own(&id);
    only_in_history(&own, ".env", KEY);
    let tip = tools::git(&own, &["rev-parse", "HEAD"]).unwrap();
    let shallow = w.repo.join(".git/shallow");
    std::fs::write(&shallow, format!("{tip}\n")).unwrap();
    assert_eq!(tools::git(&own, &["rev-parse", "--is-shallow-repository"]).unwrap(), "true");
    m.allow(lala_core::guard::Rule { kind: lala_core::guard::What::Run, text: "git push origin HEAD".into(), project: None }).unwrap();
    m.send_ensemble(&id, "build", "does <git push origin HEAD> case-partial", &[]).unwrap();
    until(&m, &id, "the check to stop", |m| !m.busy() || !m.session(&id).unwrap().asks.is_empty());
    let asks = m.session(&id).unwrap().asks;
    assert!(asks.len() == 1 && asks[0].kind == Kind::More && asks[0].yes == "Try again");
    assert!(m.push(&id).is_err() && m.commit(&id, "not yet").is_err());
    assert_eq!(origin(&w, &["for-each-ref"]), "");
    assert_eq!(tools::git(&own, &["rev-parse", "HEAD"]).unwrap(), tip);
    std::fs::remove_file(shallow).unwrap();
    m.answer(&id, &asks[0].id, true).unwrap();
    named(&m, &id, &[".env"]);
    assert!(leaks(&w, &id));
}

#[test]
fn checking_and_a_failed_save_leave_the_index_and_the_working_files_alone() {
    let w = world();
    let m = w.open();
    let id = with_aside(&w, &m);
    let own = m.own(&id);
    let git = |a: &[&str]| tools::git(&own, a).unwrap();
    let before = git(&["rev-parse", "HEAD"]);
    for (name, text) in [("staged.txt", "staged"), ("pending.txt", "draft"), (".env", KEY)] {
        std::fs::write(own.join(name), text).unwrap();
    }
    git(&["add", "staged.txt"]);
    let index = git(&["write-tree"]);
    std::fs::write(own.join("staged.txt"), "my other version").unwrap();
    m.changes(&id).unwrap();
    assert_eq!(git(&["write-tree"]), index);
    assert_eq!(git(&["show", ":staged.txt"]), "staged");
    assert_eq!(std::fs::read_to_string(own.join("staged.txt")).unwrap(), "my other version");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let hook = w.repo.join(".git/hooks/pre-commit");
        std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
        std::fs::write(&hook, "#!/bin/sh\necho 'hook declined' >&2\nexit 1\n").unwrap();
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(m.commit(&id, "save").unwrap_err().contains("hook declined"));
        std::fs::remove_file(hook).unwrap();
    }
    assert_eq!(git(&["write-tree"]), index);
    assert_eq!(git(&["rev-parse", "HEAD"]), before);
    assert_eq!(std::fs::read_to_string(own.join("staged.txt")).unwrap(), "my other version");
    assert!(git(&["for-each-ref", &format!("refs/lala/{id}/staged/")]).is_empty());
    assert_eq!(std::fs::read_to_string(own.join("pending.txt")).unwrap(), "draft");
    m.commit(&id, "keep both").unwrap();
    assert_eq!(git(&["show", "HEAD:staged.txt"]), "my other version");
    assert_eq!(git(&["show", &format!("refs/lala/{id}/staged/{index}:staged.txt")]), "staged");
    assert_eq!(git(&["show", "HEAD:pending.txt"]), "draft");
    assert_eq!(std::fs::read_to_string(own.join(".env")).unwrap(), KEY);
    assert!(!leaks(&w, &id));
}

#[test]
fn the_old_case_setting_and_an_untracked_nested_ignore_file_survive_together() {
    let w = world();
    let m = w.open();
    std::fs::create_dir(w.repo.join("app")).unwrap();
    let rules = w.repo.join("app/.gitignore");
    std::fs::write(w.repo.join(".git/info/exclude"), ".gitignore\n").unwrap();
    std::fs::write(&rules, "*.PRIVATE\n!example.private\n").unwrap();
    tools::git(&w.repo, &["config", "core.ignoreCase", "true"]).unwrap();
    assert_eq!(tools::git(&w.repo, &["check-ignore", "--no-index", "app/key.private"]).unwrap(), "app/key.private");
    let id = w.run(&m, "case-casefold");
    let q = asked(&m, &id, Kind::End);
    m.answer(&id, &q.id, false).unwrap();
    std::fs::remove_file(rules).unwrap();
    tools::git(&w.repo, &["config", "core.ignoreCase", "false"]).unwrap();
    let own = m.own(&id);
    std::fs::create_dir_all(own.join("app")).unwrap();
    only_in_history(&own, "app/key.private", KEY);
    std::fs::create_dir_all(own.join("app")).unwrap();
    only_in_history(&own, "app/example.private", "public");
    only_in_history(&own, "other.private", "public");
    assert!(m.push(&id).is_err());
    let q = asked(&m, &id, Kind::Ignored);
    assert!(q.why.contains("app/key.private") && !q.why.contains("example.private") && !q.why.contains("other.private"));
    assert!(origin(&w, &["for-each-ref"]).is_empty());
}

#[test]
fn keeping_a_file_does_not_grant_permission_to_publish_it() {
    let w = world();
    ignoring(&w);
    let m = w.open();
    let id = w.run(&m, &format!("does <{FORGETS}> case-keep-local"));
    let end = named(&m, &id, &[".env"]);
    m.answer(&id, &end.id, true).unwrap();
    assert!(leaks(&w, &id) && m.allowed().is_empty());
    m.send_ensemble(&id, "build", "does <git push origin HEAD> case-send-later", &[]).unwrap();
    let gate = asked(&m, &id, Kind::Gate);
    assert!(gate.why == "git push origin HEAD" && gate.note.contains(".env") && gate.always.is_none());
    m.answer(&id, &gate.id, false).unwrap();
    asked(&m, &id, Kind::End);
    assert!(origin(&w, &["for-each-ref"]).is_empty() && leaks(&w, &id));
}

#[test]
fn yolo_changes_tool_permission_but_not_acceptance_or_the_buttons() {
    let w = world();
    ignoring(&w);
    let m = w.open();
    m.set(Settings { mode: Mode::Full, ..m.settings() }).unwrap();
    quiet(&m);
    let id = m.new_run(&m.add_project(&w.repo).unwrap().id, "quiet", &format!("does <{FORGETS}> push case-yolo")).unwrap();
    let end = named(&m, &id, &[".env"]);
    assert_eq!(origin(&w, &["show", &format!("lala/{id}^:.env")]), KEY);
    m.answer(&id, &end.id, false).unwrap();
    assert!(m.push(&id).is_err() && m.merge(&id).is_err());
    let keep = asked(&m, &id, Kind::Ignored);
    assert!(keep.why.contains(".env"));
    assert!(!tools::git(&w.repo, &["log", "-p", "main"]).unwrap().contains(KEY));
}

#[test]
fn a_branch_and_a_tag_with_the_same_name_need_an_explicit_source() {
    let w = world();
    let m = w.open();
    let id = with_aside(&w, &m);
    tools::git(&w.repo, &["tag", "aside", "main"]).unwrap();
    m.allow(lala_core::guard::Rule { kind: lala_core::guard::What::Run, text: "git push *".into(), project: None }).unwrap();
    m.send_ensemble(&id, "build", "does <git push origin aside> case-ambiguous", &[]).unwrap();
    until(&m, &id, "the ambiguous call to stop", |m| !m.busy() || !m.session(&id).unwrap().asks.is_empty());
    assert!(m.chat(&id, None).1.iter().any(|c| c.text.contains("can't check this way of sharing")));
    let q = asked(&m, &id, Kind::End);
    m.answer(&id, &q.id, false).unwrap();
    m.send_ensemble(&id, "build", "does <git push origin refs/heads/aside> case-explicit", &[]).unwrap();
    let gate = asked(&m, &id, Kind::Gate);
    assert!(gate.note.contains("late.key") && gate.always.is_none());
    m.answer(&id, &gate.id, false).unwrap();
    asked(&m, &id, Kind::End);
    assert_eq!(origin(&w, &["for-each-ref"]), "");
}

/// Stop at the very first question so a mistaken refusal (or an unasked approval) fails immediately.
fn first_decision(m: &Lala, id: &str) -> lala_core::store::Ask {
    until(m, id, "the first question", |m| !m.session(id).unwrap().asks.is_empty() || !m.busy());
    m.session(id).unwrap().asks.remove(0)
}

#[test]
fn ordinary_git_messages_and_local_clones_keep_their_saved_permission() {
    use lala_core::guard::{Rule, What};
    let message = "Add hooks\n\nThe git setup now works.\nTidy setup (git hooks)\nBuild; git ignores the output";
    let call = format!("git add hello.txt && git commit -q -m '{message}' && git clone -q . ../rev-clone");
    for mode in [Mode::Ask, Mode::Auto] {
        let w = world();
        let m = w.open();
        m.set(Settings { mode, ..m.settings() }).unwrap();
        for (kind, text) in [(What::Folder, "."), (What::Run, call.as_str())] {
            m.allow(Rule { kind, text: text.into(), project: None }).unwrap();
        }
        let rules = m.allowed();
        let id = w.run(&m, &format!("does <{call}> case-quoted"));
        let q = first_decision(&m, &id);
        assert!(q.kind == Kind::End, "{q:?}");
        // Even a refused command can leave the crew saying it finished. Check both copies.
        let own = m.own(&id);
        let clone = own.with_file_name("rev-clone");
        assert_eq!(tools::git(&own, &["log", "-1", "--format=%B"]).unwrap(), message);
        assert_eq!(tools::git(&clone, &["rev-parse", "HEAD"]).unwrap(), tools::git(&own, &["rev-parse", "HEAD"]).unwrap());
        assert_eq!(std::fs::read_to_string(clone.join("hello.txt")).unwrap().trim(), "hello 1");
        assert_eq!(m.allowed(), rules);
    }
}

#[cfg(unix)]
mod ordinary_shell {
    use super::*;
    use lala_core::guard::{Rule, What};
    use std::fs;

    fn check(mode: Mode) {
        // The judge still asks about both searches. A quoted phrase must reach it intact.
        let commit = "git add hello.txt && git commit -q -m \"$(cat <<'EOF'\nAdd hooks\n\nThe git setup now works.\nEOF\n)\"";
        let folder = "mkdir -p src/git && ls src/git";
        let filter = "sed -n '/git setup/p' docs/guide.md | cat";
        let bisect = "git bisect start";
        for (call, runs_in_auto) in [
            (commit, true), (folder, true), (filter, true), (bisect, true),
            ("grep -rn 'git push' docs | wc -l", false), ("grep -rn 'git push' docs | sort", false),
        ] {
            let w = world();
            fs::create_dir(w.repo.join("docs")).unwrap();
            fs::write(w.repo.join("docs/guide.md"), "git setup\nThen git push it.\n").unwrap();
            tools::git(&w.repo, &["add", "docs"]).unwrap();
            tools::git(&w.repo, &["commit", "-qm", "guide"]).unwrap();
            let main = tools::git(&w.repo, &["rev-parse", "main"]).unwrap();
            let m = w.open();
            m.set(Settings { mode, ..m.settings() }).unwrap();
            // The worker writes hello.txt first. No command has saved permission.
            m.allow(Rule { kind: What::Folder, text: ".".into(), project: None }).unwrap();
            let rules = m.allowed();
            let id = w.run(&m, &format!("does <{call}> case-ordinary-shell"));
            let q = first_decision(&m, &id);
            let run = mode == Mode::Auto && runs_in_auto;
            if q.kind == Kind::Gate {
                m.answer(&id, &q.id, false).unwrap();
                asked(&m, &id, Kind::End);
            }
            assert_eq!(q.kind, if run { Kind::End } else { Kind::Gate }, "{call}");
            if !run {
                assert_eq!(q.why, call);
            }
            // End also follows an early refusal. Check what Pi actually returned.
            let worker = fs::read_dir(m.dir(&id).join("agents")).unwrap().map(|e| e.unwrap().path())
                .find(|p| p.to_string_lossy().ends_with("-worker.jsonl")).unwrap();
            let result = fs::read_to_string(worker).unwrap().lines().filter_map(|s| serde_json::from_str::<serde_json::Value>(s).ok())
                .map(|v| v["message"].clone()).find(|v| v["role"] == "toolResult" && v["toolName"] == "bash").unwrap();
            assert_eq!(result["isError"], !run, "{call}: {result}");
            if run && call == filter {
                assert_eq!(result["content"][0]["text"], "git setup\n");
            }
            let own = m.own(&id);
            let message = if run && call == commit { "Add hooks\n\nThe git setup now works." } else { "guide" };
            assert_eq!(tools::git(&own, &["log", "-1", "--format=%B"]).unwrap(), message, "{call}");
            assert_eq!(own.join("src/git").is_dir(), run && call == folder, "{call}");
            let start = tools::git(&own, &["rev-parse", "--git-path", "BISECT_START"]).unwrap();
            assert_eq!(own.join(start).is_file(), run && call == bisect, "{call}");
            assert_eq!(tools::git(&w.repo, &["rev-parse", "main"]).unwrap(), main);
            assert!(origin(&w, &["for-each-ref"]).is_empty());
            assert_eq!(m.allowed(), rules);
        }
    }

    #[test]
    fn ask_shows_each_command_before_it_runs() {
        check(Mode::Ask);
    }

    #[test]
    fn auto_keeps_the_judges_questions() {
        check(Mode::Auto);
    }
}

#[cfg(unix)]
#[test]
fn ordinary_git_searches_in_pipelines_can_be_refused_or_allowed_once() {
    use lala_core::guard::{Rule, What};
    let w = world();
    std::fs::create_dir(w.repo.join("src")).unwrap();
    std::fs::write(w.repo.join("src/guide"), "git setup\n").unwrap();
    tools::git(&w.repo, &["add", "src"]).unwrap();
    tools::git(&w.repo, &["commit", "-qm", "guide"]).unwrap();
    let m = w.open();
    m.set(Settings { mode: Mode::Ask, ..m.settings() }).unwrap();
    m.allow(Rule { kind: What::Folder, text: ".".into(), project: None }).unwrap();
    let call = "grep -rn git src | head -3 | tee literal && grep -rn 'git setup' src | head -3 | tee phrase && \
                echo 'needs git installed' | cat | tee words && command -v git && git notes list && git hash-object README.md | cat | tee hash";
    for yes in [false, true] {
        let id = w.run(&m, &format!("does <{call}> case-search-{yes}"));
        let q = first_decision(&m, &id);
        assert!(q.kind == Kind::Gate && q.why == call, "{q:?}");
        m.answer(&id, &q.id, yes).unwrap();
        asked(&m, &id, Kind::End);
        let own = m.own(&id);
        if yes {
            for path in ["literal", "phrase"] {
                assert_eq!(std::fs::read_to_string(own.join(path)).unwrap(), "src/guide:1:git setup\n");
            }
            assert_eq!(std::fs::read_to_string(own.join("words")).unwrap(), "needs git installed\n");
            assert_eq!(std::fs::read_to_string(own.join("hash")).unwrap().trim(), tools::git(&own, &["hash-object", "README.md"]).unwrap());
        } else {
            assert!(!own.join("literal").exists());
        }
        assert_eq!(m.allowed().len(), 1);
    }
}

#[test]
fn ordinary_git_work_uses_the_normal_command_permission() {
    for mode in [Mode::Ask, Mode::Auto] {
        let w = world();
        let m = w.open();
        m.set(Settings { mode, ..m.settings() }).unwrap();
        m.allow(lala_core::guard::Rule { kind: lala_core::guard::What::Folder, text: ".".into(), project: None }).unwrap();
        let call = "node -v && git --version && git archive --output=snapshot.tar HEAD && git format-patch --root -1 -o patches && git add hello.txt && git commit -q -m 'Document git setup'";
        let id = w.run(&m, &format!("does <{call}> case-ordinary"));
        if mode == Mode::Ask {
            let q = first_decision(&m, &id);
            assert!(q.kind == Kind::Gate && q.why == call, "{q:?}");
            m.answer(&id, &q.id, true).unwrap();
        }
        let q = first_decision(&m, &id);
        assert!(q.kind == Kind::End, "{q:?}");
        let own = m.own(&id);
        assert_eq!(tools::git(&own, &["log", "-1", "--format=%s"]).unwrap(), "Document git setup");
        assert!(own.join("snapshot.tar").is_file() && own.join("patches/0001-first.patch").is_file());
    }
}

#[test]
fn direct_commits_wait_for_a_person_and_the_crew_can_switch_back() {
    for (mode, back) in [(Mode::Ask, "switch"), (Mode::Auto, "checkout")] {
        let w = world();
        let m = w.open();
        m.set(Settings { mode, ..m.settings() }).unwrap();
        for (kind, text) in [(lala_core::guard::What::Folder, "."), (lala_core::guard::What::Run, "git *")] {
            m.allow(lala_core::guard::Rule { kind, text: text.into(), project: None }).unwrap();
        }
        // A literal project path in the task is redirected to the copy before Pi sees it.
        let direct = r#"git -C "$LALA_PROJECT" commit --allow-empty -m direct"#;
        let id = w.run(&m, &format!("does <{direct}> case-direct-folder"));
        let q = first_decision(&m, &id);
        assert!(q.kind == Kind::Gate && q.why == direct && q.always.is_none(), "{q:?}");
        m.answer(&id, &q.id, false).unwrap();
        let end = asked(&m, &id, Kind::End);
        m.answer(&id, &end.id, false).unwrap();
        assert_eq!(tools::git(&w.repo, &["log", "-1", "--format=%s"]).unwrap(), "first");

        let own = m.own(&id);
        let home = tools::git(&own, &["branch", "--show-current"]).unwrap();
        tools::git(&own, &["switch", "-qc", "feature"]).unwrap();
        m.send_ensemble(&id, "build", "does <git commit --allow-empty -m feature> case-direct-branch", &[]).unwrap();
        let q = first_decision(&m, &id);
        assert!(q.kind == Kind::Gate && q.why == "git commit --allow-empty -m feature" && q.always.is_none(), "{q:?}");
        assert_eq!(tools::git(&own, &["log", "-1", "--format=%s"]).unwrap(), "first");
        m.answer(&id, &q.id, true).unwrap();
        let end = asked(&m, &id, Kind::End);
        m.answer(&id, &end.id, false).unwrap();
        assert_eq!(tools::git(&own, &["log", "-1", "--format=%s"]).unwrap(), "feature");
        m.send_ensemble(&id, "build", &format!("does <git {back} -q {home}> case-back"), &[]).unwrap();
        let end = first_decision(&m, &id);
        assert!(end.kind == Kind::End, "{end:?}");
        assert_eq!(tools::git(&own, &["branch", "--show-current"]).unwrap(), home);
        assert_eq!(tools::git(&own, &["log", "-1", "--format=%s"]).unwrap(), "first");
    }
}

#[test]
fn non_utf8_comments_keep_ignore_rules_effective_across_restarts() {
    let w = world();
    std::fs::write(w.repo.join(".gitignore"), b"# caf\xe9\n*.log\n").unwrap();
    tools::git(&w.repo, &["add", ".gitignore"]).unwrap();
    tools::git(&w.repo, &["commit", "-qm", "rules"]).unwrap();
    let private = w.repo.join(".git/info/exclude");
    std::fs::write(&private, b"# caf\xe9\n.env\n").unwrap();
    let m = w.open();
    let id = w.run(&m, "case-byte-comments");
    let q = asked(&m, &id, Kind::End);
    assert!(q.about.is_none());
    m.answer(&id, &q.id, true).unwrap();
    until(&m, &id, "the crew to stop", |m| !m.busy());
    let own = m.own(&id);
    assert_eq!(tools::git(&own, &["show", "HEAD:hello.txt"]).unwrap(), "hello 1");
    m.close();
    drop(m);
    std::fs::write(private, "").unwrap();
    only_in_history(&own, ".env", KEY);
    let m = w.open();
    assert!(m.commit(&id, "save").is_err());
    let q = asked(&m, &id, Kind::Ignored);
    assert!(q.why.contains("`.env`") && !q.why.contains(KEY) && leaks(&w, &id));
    assert_eq!(origin(&w, &["for-each-ref"]), "");
}

#[cfg(target_os = "linux")]
#[test]
fn non_utf8_paths_are_distinct_and_an_unrelated_name_does_not_stop_work() {
    use std::os::unix::ffi::OsStrExt;
    let w = world();
    let tracked = std::ffi::OsStr::from_bytes(b"caf\xe9");
    std::fs::write(w.repo.join(tracked), "original").unwrap();
    std::fs::write(w.repo.join(".gitignore"), "*.key\n").unwrap();
    tools::git(&w.repo, &["add", "-A"]).unwrap();
    tools::git(&w.repo, &["commit", "-qm", "tracked"]).unwrap();
    let m = w.open();
    let id = w.run(&m, "case-byte-paths");
    let q = asked(&m, &id, Kind::End);
    assert!(q.about.is_none());
    m.answer(&id, &q.id, true).unwrap();
    until(&m, &id, "the crew to stop", |m| !m.busy());
    let own = m.own(&id);
    let git = |a: &[&str]| tools::git(&own, a).unwrap();
    assert_eq!(git(&["show", "HEAD:hello.txt"]), "hello 1");
    assert_eq!(std::fs::read_to_string(own.join(tracked)).unwrap(), "original");
    // An unrelated byte name does not obstruct a clean merge or hide a collision.
    std::fs::write(w.repo.join("hello.txt"), "mine").unwrap();
    assert!(m.merge(&id).unwrap_err().starts_with("Your own folder has a file hello.txt"));
    assert_eq!(std::fs::read_to_string(w.repo.join("hello.txt")).unwrap(), "mine");
    std::fs::rename(w.repo.join("hello.txt"), w.repo.join("mine.txt")).unwrap();
    m.merge(&id).unwrap();
    assert_eq!(std::fs::read_to_string(w.repo.join(tracked)).unwrap(), "original");
    assert_eq!(std::fs::read_to_string(w.repo.join("hello.txt")).unwrap(), "hello 1\n");
    // Three names that would collide under lossy decoding or unescaped display.
    for name in [b"raw\xff.key".as_slice(), br"raw\xff.key", "raw�.key".as_bytes()] {
        std::fs::write(own.join(std::ffi::OsStr::from_bytes(name)), KEY).unwrap();
    }
    git(&["add", "-f", "--", "*.key"]);
    git(&["commit", "-qm", "three"]);
    git(&["rm", "-q", "--", "*.key"]);
    git(&["commit", "-qm", "gone"]);
    assert!(m.commit(&id, "save").is_err());
    let q = asked(&m, &id, Kind::Ignored);
    assert!(leaks(&w, &id) && !q.why.contains(KEY));
    for name in [r"raw\xff.key", r"raw\\xff.key", "raw�.key"] {
        assert!(q.why.contains(&format!("`{name}`")), "{name}");
    }
    m.answer(&id, &q.id, true).unwrap();
    std::fs::write(own.join(std::ffi::OsStr::from_bytes(b"raw\xfe.key")), KEY).unwrap();
    git(&["add", "-f", "--", "*.key"]);
    assert!(m.commit(&id, "another").is_err());
    let next = asked(&m, &id, Kind::Ignored);
    assert!(next.why.contains(r"`raw\xfe.key`") && !next.why.contains(r"`raw\xff.key`"));
    assert_eq!(origin(&w, &["for-each-ref"]), "");
}

#[test]
fn accepting_the_final_edit_keeps_the_staged_version_out_of_history() {
    let w = world();
    let m = w.open();
    let id = w.run(&m, "does <git add hello.txt && echo final | tee hello.txt> case-stage");
    let q = asked(&m, &id, Kind::End);
    let own = m.own(&id);
    let git = |args: &[&str]| tools::git(&own, args).unwrap();
    assert_eq!(git(&["status", "--short"]), "AM hello.txt");
    let stage = git(&["write-tree"]);
    m.answer(&id, &q.id, true).unwrap();
    assert_eq!(phase(&m, &id), Phase::Done);
    assert_eq!(git(&["show", "HEAD:hello.txt"]), "final");
    assert_eq!(git(&["status", "--short"]), "");
    assert_eq!(git(&["show", &format!("refs/lala/{id}/staged/{stage}:hello.txt")]), "hello 1");
    m.push(&id).unwrap();
    assert_eq!(origin(&w, &["show", &format!("lala/{id}:hello.txt")]), "final");
    assert!(!origin(&w, &["log", "-p", "--all"]).contains("hello 1"));
    assert_eq!(origin(&w, &["for-each-ref", "refs/lala"]), "");
}

/// The judge would allow a push. Decline it, then accept only the local work.
fn retained_history() -> (world::World, std::sync::Arc<Lala>, String) {
    let w = world();
    ignoring(&w);
    let m = w.open();
    let id = w.run(&m, &format!("does <{FORGETS}> you may push case-kept"));
    let initial = asked(&m, &id, Kind::Gate);
    m.answer(&id, &initial.id, false).unwrap();
    let end = named(&m, &id, &[".env"]);
    m.answer(&id, &end.id, true).unwrap();
    until(&m, &id, "the local save", |m| !m.busy());
    assert!(leaks(&w, &id) && m.allowed().is_empty());
    (w, m, id)
}

#[cfg(unix)]
fn indirect_sharing_is_refused(call: &str) {
    use lala_core::guard::{Rule, What};
    let (w, m, id) = retained_history();
    let tip = tools::git(&m.own(&id), &["rev-parse", "HEAD"]).unwrap();
    for saved in [false, true] {
        if saved {
            m.allow(Rule { kind: What::Run, text: call.into(), project: None }).unwrap();
        }
        let rules = m.allowed();
        let before = note(&m, &id, "chat.jsonl").len();
        m.send_ensemble(&id, "build", &format!("does <{call}> case-indirect-{saved}"), &[]).unwrap();
        let end = first_decision(&m, &id);
        assert!(origin(&w, &["for-each-ref"]).is_empty(), "history left before consent, saved rule: {saved}");
        assert_eq!(end.kind, Kind::End);
        assert!(note(&m, &id, "chat.jsonl")[before..].contains("can't check this way of sharing"));
        assert_eq!(tools::git(&m.own(&id), &["rev-parse", "HEAD"]).unwrap(), tip);
        assert_eq!(m.allowed(), rules);
        m.answer(&id, &end.id, false).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn indirect_sharing_through_a_pipeline_is_refused() {
    indirect_sharing_is_refused("echo 'git push origin HEAD' | sh");
}

#[cfg(unix)]
#[test]
fn indirect_sharing_during_rebase_is_refused() {
    indirect_sharing_is_refused("git rebase -x'git push origin HEAD:refs/heads/x' HEAD~1");
}

#[test]
fn retained_history_needs_separate_consent_for_each_agent_push() {
    let (w, m, id) = retained_history();
    // A judge's yes, then a saved rule, then a second call after allowing one.
    for (n, yes) in [false, true, false].into_iter().enumerate() {
        if n == 1 {
            m.allow(lala_core::guard::Rule { kind: lala_core::guard::What::Run, text: "git push origin HEAD".into(), project: None }).unwrap();
        }
        let before = origin(&w, &["for-each-ref"]);
        m.send_ensemble(&id, "build", &format!("does <git push origin HEAD> case-again-{n}"), &[]).unwrap();
        let q = first_decision(&m, &id);
        assert_eq!(origin(&w, &["for-each-ref"]), before, "nothing before the separate answer");
        assert_eq!(q.kind, Kind::Gate);
        assert!(q.note.contains(".env") && !q.note.contains(KEY) && q.always.is_none());
        assert!(m.always(&id, &q.id).is_err());
        m.answer(&id, &q.id, yes).unwrap();
        let end = asked(&m, &id, Kind::End);
        assert!(end.about.is_none(), "keeping this version is still allowed locally");
        m.answer(&id, &end.id, false).unwrap();
        if yes {
            assert!(origin(&w, &["log", "-p", "--all", "--", ".env"]).contains(KEY));
        } else {
            assert_eq!(origin(&w, &["for-each-ref"]), before);
        }
    }
    assert_eq!(m.allowed().len(), 1, "the existing preference is unchanged");
}

#[test]
fn narrow_fetch_settings_do_not_stop_push_or_setting_upstream() {
    for button in [true, false] {
        let w = world();
        let m = w.open();
        let id = with_aside(&w, &m);
        let own = m.own(&id);
        let git = |a: &[&str]| tools::git(&own, a).unwrap();
        let branch = format!("lala/{id}");
        let fetch = "+refs/heads/main:refs/remotes/origin/main";
        git(&["config", "remote.origin.fetch", fetch]);
        if button {
            m.push(&id).unwrap();
            m.push(&id).unwrap();
        } else {
            m.allow(lala_core::guard::Rule { kind: lala_core::guard::What::Run, text: "git push -u origin HEAD".into(), project: None }).unwrap();
            m.send_ensemble(&id, "build", "does <git push -u origin HEAD> case-track", &[]).unwrap();
            assert_eq!(first_decision(&m, &id).kind, Kind::End);
        }
        assert_eq!(origin(&w, &["rev-parse", &branch]), git(&["rev-parse", "HEAD"]));
        assert_eq!(git(&["config", &format!("branch.{branch}.remote")]), "origin");
        assert_eq!(git(&["config", &format!("branch.{branch}.merge")]), format!("refs/heads/{branch}"));
        assert_eq!(git(&["config", "remote.origin.fetch"]), fetch);
        assert!(tools::git(&own, &["rev-parse", "--verify", &format!("refs/remotes/origin/{branch}")]).is_err());
    }
}

#[test]
fn repeated_push_defaults_and_hash_in_a_branch_name_keep_working() {
    let w = world();
    let m = w.open();
    let id = w.run(&m, "case-defaults");
    let q = asked(&m, &id, Kind::End);
    m.answer(&id, &q.id, true).unwrap();
    let own = m.own(&id);
    let git = |a: &[&str]| tools::git(&own, a).unwrap();
    let tip = git(&["rev-parse", "HEAD"]);
    git(&["config", "--add", "push.default", "nothing"]);
    git(&["config", "--add", "push.default", "current"]);
    git(&["branch", "fix/#12"]);
    for (n, call) in ["git push", "git push --all origin"].into_iter().enumerate() {
        m.allow(lala_core::guard::Rule { kind: lala_core::guard::What::Run, text: call.into(), project: None }).unwrap();
        m.send_ensemble(&id, "build", &format!("does <{call}> case-defaults-{n}"), &[]).unwrap();
        let end = first_decision(&m, &id);
        assert_eq!(end.kind, Kind::End);
        m.answer(&id, &end.id, false).unwrap();
        assert_eq!(origin(&w, &["rev-parse", &format!("lala/{id}")]), tip);
        let other = tools::git(&w.repo.with_file_name("remote.git"), &["rev-parse", "--verify", "refs/heads/fix/#12"]);
        assert_eq!(other.ok(), (n == 1).then(|| tip.clone()));
    }
}

#[cfg(unix)]
#[test]
fn a_formatting_hook_that_changed_the_commit_is_reported_accurately() {
    use std::os::unix::fs::PermissionsExt;
    let w = world();
    let m = w.open();
    let id = with_aside(&w, &m);
    let own = m.own(&id);
    let hook = w.repo.join(".git/hooks/pre-commit");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    std::fs::write(&hook, "#!/bin/sh\necho formatted > hello.txt\ngit add hello.txt\n").unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    let agreed = m.session(&id).unwrap().agreed;
    std::fs::write(own.join("hello.txt"), "unformatted\n").unwrap();
    let note = m.commit(&id, "format").unwrap_err();
    assert_eq!(tools::git(&own, &["show", "HEAD:hello.txt"]).unwrap(), "formatted");
    assert!(note.contains("commit was made"), "{note}");
    assert_eq!(m.session(&id).unwrap().agreed, agreed);
    assert_eq!(origin(&w, &["for-each-ref"]), "");
}

#[test]
fn a_push_confirmation_is_for_one_action_on_one_destination_and_one_tip() {
    let w = world();
    ignoring(&w);
    let m = w.open();
    let id = w.run(&m, &format!("does <{FORGETS}> case-button-consent"));
    let local = named(&m, &id, &[".env"]);
    m.answer(&id, &local.id, true).unwrap();
    until(&m, &id, "local acceptance", |m| !m.busy());
    m.close();
    drop(m);
    let m = w.open();
    let own = m.own(&id);
    let git = |a: &[&str]| tools::git(&own, a).unwrap();
    // The local choice survives reopening. A new remote confirmation is still required.
    assert!(m.push(&id).is_err() && m.pull_request(&id, "title").is_err());
    assert!(m.session(&id).unwrap().asks.is_empty());
    let confirm = |pr| {
        let share = m.prepare_share(&id, pr).unwrap();
        assert_eq!(share.branch, format!("lala/{id}"));
        assert!(share.warning.contains(".env") && !share.warning.contains(KEY));
        share.ticket
    };
    let cancelled = confirm(false);
    m.cancel_share(&id, &cancelled);
    assert!(m.share(&id, None, Some(&cancelled)).is_err());
    let pr = confirm(true);
    assert!(m.share(&id, None, Some(&pr)).is_err());
    let push = confirm(false);
    git(&["commit", "--allow-empty", "-qm", "later"]);
    assert!(m.share(&id, None, Some(&push)).is_err());
    let push = confirm(false);
    let other = w.home.with_file_name("another.git");
    git(&["init", "--bare", "-q", other.to_str().unwrap()]);
    git(&["remote", "set-url", "--push", "origin", other.to_str().unwrap()]);
    assert!(m.share(&id, None, Some(&push)).is_err());
    assert_eq!(tools::git(&other, &["for-each-ref"]).unwrap(), "");
    git(&["config", "--unset", "remote.origin.pushurl"]);
    assert!(m.share(&id, None, Some(&push)).is_err());
    let push = confirm(false);
    assert_eq!(origin(&w, &["for-each-ref"]), "");
    m.share(&id, None, Some(&push)).unwrap();
    assert!(origin(&w, &["log", "--all", "-p", "--", ".env"]).contains(KEY));
    assert!(m.share(&id, None, Some(&push)).is_err());
    assert!(m.push(&id).is_err() && m.allowed().is_empty());
}

#[test]
fn an_unsuccessful_agent_push_keeps_existing_upstream_settings() {
    let w = world();
    let m = w.open();
    let id = with_aside(&w, &m);
    let own = m.own(&id);
    let git = |a: &[&str]| tools::git(&own, a).unwrap();
    let remote = format!("branch.lala/{id}.remote");
    let merge = format!("branch.lala/{id}.merge");
    git(&["config", &remote, "previous"]);
    git(&["config", &merge, "refs/heads/original"]);
    git(&["remote", "set-url", "--push", "origin", w.home.with_file_name("missing.git").to_str().unwrap()]);
    let call = "git push -u origin HEAD:topic";
    m.allow(lala_core::guard::Rule { kind: lala_core::guard::What::Run, text: call.into(), project: None }).unwrap();
    m.send_ensemble(&id, "build", &format!("does <{call}> case-unsent"), &[]).unwrap();
    let q = first_decision(&m, &id);
    assert_eq!(q.kind, Kind::End);
    assert_eq!(git(&["config", &remote]), "previous");
    assert_eq!(git(&["config", &merge]), "refs/heads/original");
    assert_eq!(origin(&w, &["for-each-ref"]), "");
    m.answer(&id, &q.id, false).unwrap();
    git(&["config", "--unset", "remote.origin.pushurl"]);
    let lock = w.repo.join(".git/config.lock");
    std::fs::write(&lock, "").unwrap();
    m.send_ensemble(&id, "build", &format!("does <{call}> case-locked"), &[]).unwrap();
    let q = first_decision(&m, &id);
    assert_eq!(q.kind, Kind::End);
    assert_eq!(origin(&w, &["rev-parse", "refs/heads/topic"]), git(&["rev-parse", "HEAD"]));
    assert!(note(&m, &id, "chat.jsonl").contains("The push succeeded, but Git couldn't set the upstream branch."));
    assert_eq!(git(&["config", &remote]), "previous");
    assert_eq!(git(&["config", &merge]), "refs/heads/original");
    m.answer(&id, &q.id, false).unwrap();
    std::fs::remove_file(lock).unwrap();
    m.send_ensemble(&id, "build", &format!("does <{call}> case-delivered"), &[]).unwrap();
    assert_eq!(first_decision(&m, &id).kind, Kind::End);
    assert_eq!(git(&["config", &remote]), "origin");
    assert_eq!(git(&["config", &merge]), "refs/heads/topic");
    assert_eq!(origin(&w, &["rev-parse", "refs/heads/topic"]), git(&["rev-parse", "HEAD"]));
}

#[test]
fn editing_a_tracked_file_after_staging_never_discards_the_staged_copy() {
    let w = world();
    let m = w.open();
    let id = with_aside(&w, &m);
    let own = m.own(&id);
    let git = |a: &[&str]| tools::git(&own, a).unwrap();
    // Save the final edit, then repeat with a staged edit undone on disk.
    for already in [false, true] {
        let before = git(&["rev-parse", "HEAD"]);
        std::fs::write(own.join("hello.txt"), "intermediate\n").unwrap();
        git(&["add", "hello.txt"]);
        let stage = git(&["write-tree"]);
        std::fs::write(own.join("hello.txt"), "finished\n").unwrap();
        assert_eq!(git(&["status", "--short"]), "MM hello.txt");
        m.commit(&id, "final edit").unwrap();
        assert_eq!(git(&["rev-parse", "HEAD"]) == before, already);
        assert_eq!(git(&["show", &format!("refs/lala/{id}/staged/{stage}:hello.txt")]), "intermediate");
        assert_eq!(git(&["show", "HEAD:hello.txt"]), "finished");
        assert_eq!(git(&["status", "--short"]), "");
    }
}

#[test]
fn a_removed_staged_file_is_recoverable_locally_but_excluded_from_push_all() {
    let w = world();
    ignoring(&w);
    let m = w.open();
    let id = w.run(&m, "case-private-stage");
    let q = asked(&m, &id, Kind::End);
    let own = m.own(&id);
    let git = |a: &[&str]| tools::git(&own, a).unwrap();
    std::fs::write(own.join(".env"), KEY).unwrap();
    git(&["add", "-f", ".env"]);
    let blob = git(&["rev-parse", ":.env"]);
    let stage = git(&["write-tree"]);
    std::fs::remove_file(own.join(".env")).unwrap();
    m.answer(&id, &q.id, true).unwrap();
    until(&m, &id, "local save", |m| !m.busy());
    assert_eq!(phase(&m, &id), Phase::Done);
    let local = format!("refs/lala/{id}/staged/{stage}");
    assert_eq!(git(&["show", &format!("{local}:.env")]), KEY);
    let chat = note(&m, &id, "chat.jsonl");
    assert!(chat.contains(&local) && !chat.contains(KEY));
    assert_eq!(git(&["status", "--short"]), "");
    assert!(!leaks(&w, &id));
    m.allow(lala_core::guard::Rule { kind: lala_core::guard::What::Run, text: "git push --all origin".into(), project: None }).unwrap();
    m.send_ensemble(&id, "build", "does <git push --all origin> case-all-local", &[]).unwrap();
    assert_eq!(first_decision(&m, &id).kind, Kind::End);
    assert_eq!(origin(&w, &["rev-parse", &format!("refs/heads/lala/{id}")]), git(&["rev-parse", "HEAD"]));
    assert_eq!(origin(&w, &["for-each-ref", "refs/lala"]), "");
    assert!(tools::git(&w.repo.with_file_name("remote.git"), &["cat-file", "-e", &blob]).is_err());
}

#[test]
fn the_tide_card_waits_for_a_decision_across_restarts() {
    let w = world();
    std::fs::write(w.repo.join("README.md"), "# Tide Clock\n").unwrap();
    tools::git(&w.repo, &["commit", "-am", "Name the clock"]).unwrap();
    let m = w.open();
    let id = m.new_session(&m.add_project(&w.repo).unwrap().id, "Make a tide card").unwrap();
    let change = asked(&m, &id, Kind::Lead);
    until(&m, &id, "the lead to pause", |m| !m.busy());
    let original = note(&m, &id, "plan-1.md");
    assert!(note(&m, &id, "evidence/round-1.md").contains("Passed. 1 of 1"));
    assert!(!m.own(&id).join("tide.txt").exists());
    m.close();
    drop(m);

    let m = w.open();
    assert_eq!(asked(&m, &id, Kind::Lead).id, change.id);
    m.answer(&id, &change.id, true).unwrap();
    assert!(m.answer(&id, &change.id, true).is_err());
    let end = asked(&m, &id, Kind::End);
    assert_eq!(end.file.as_deref(), Some("evidence/build-2-round-1.md"));
    assert!(note(&m, &id, end.file.as_ref().unwrap()).contains("**tide.txt** High tide at 08:20 UTC"));
    assert!(note(&m, &id, "plan-2.md").contains("You approved UTC"));
    assert_eq!(saved(&m, &id).0, "");
    m.answer(&id, &end.id, true).unwrap();
    until(&m, &id, "the decision to be recorded", |m| !m.busy() && note(m, &id, "decisions.md").contains("one zone"));
    assert_eq!(note(&m, &id, "plan-1.md"), original);
    assert_eq!(tools::git(&w.repo, &["show", &format!("lala/{id}:tide.txt")]).unwrap(), "High tide at 08:20 UTC");
    assert!(!w.repo.join("tide.txt").exists());
    assert_eq!(tools::git(&w.repo, &["ls-remote", "origin"]).unwrap(), "");
}

#[test]
fn a_follow_up_after_either_tide_refusal_never_starts_another_job() {
    let w = world();
    std::fs::write(w.repo.join("README.md"), "# Tide Clock\n").unwrap();
    tools::git(&w.repo, &["commit", "-am", "Name the clock"]).unwrap();
    let m = w.open();
    let project = m.add_project(&w.repo).unwrap();
    for (approve_plan, words) in [(true, "Say 08:20 UTC+0 instead"), (false, "Use UTC")] {
        let id = m.new_session(&project.id, "Make a tide card").unwrap();
        let change = asked(&m, &id, Kind::Lead);
        let goal = note(&m, &id, "goal.md");
        m.answer(&id, &change.id, approve_plan).unwrap();
        if approve_plan {
            let end = asked(&m, &id, Kind::End);
            m.answer(&id, &end.id, false).unwrap();
        }
        until(&m, &id, "the lead to pause", |m| !m.busy());
        if !approve_plan {
            assert_eq!(m.chat(&id, None).1.last().unwrap().text, "Builder stayed paused.");
        }
        let number = if approve_plan { 2 } else { 1 };
        assert_eq!(m.session(&id).unwrap().run.unwrap().number, number);
        assert_eq!(m.dir(&id).join("plan-2.md").exists(), approve_plan);
        assert_eq!(m.own(&id).join("tide.txt").exists(), approve_plan);
        m.say(&id, words).unwrap();
        until(&m, &id, "a reply", |m| !m.busy());
        assert_eq!(note(&m, &id, "goal.md"), goal);
        assert_eq!(m.session(&id).unwrap().run.unwrap().number, number);
        assert!(m.chat(&id, None).1.last().unwrap().text.contains("demo"));
        assert_eq!(saved(&m, &id).0, "");
    }
}

/// Everything one agent was told and said, as Pi keeps it.
fn memory(m: &Lala, id: &str, agent: &str) -> String {
    let end = format!("_{agent}.jsonl");
    std::fs::read_dir(m.dir(id).join("agents")).unwrap().flatten().map(|f| f.path()).filter(|f| f.to_string_lossy().ends_with(&end)).map(|f| std::fs::read_to_string(f).unwrap()).collect()
}

/// Close Lala, change what it kept of a session, and open it again.
fn reopened(w: &world::World, m: std::sync::Arc<Lala>, id: &str, change: impl Fn(&mut serde_json::Value)) -> std::sync::Arc<Lala> {
    m.close();
    drop(m);
    let f = w.home.join("sessions").join(id).join("session.json");
    let mut s: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
    change(&mut s);
    std::fs::write(f, s.to_string()).unwrap();
    w.open()
}

#[test]
fn a_checker_hears_only_of_the_report_of_its_own_round() {
    let w = world();
    let m = w.open();
    let id = w.run(&m, "report once, fail once case-report");
    asked(&m, &id, Kind::End);
    until(&m, &id, "everyone to rest", |m| !m.busy());
    let told = |agent: &str| memory(&m, &id, agent);
    assert!(told("build-1-checker-2").contains("The task was") && !told("build-1-checker-2").contains("The report is in"), "round 2 brought none: {}", told("build-1-checker-2"));
    assert!(told("build-1-checker-1").contains("evidence/report-round-1.md."), "its own report: {}", told("build-1-checker-1"));
    assert_eq!(note(&m, &id, "evidence/report-round-1.md"), "# Report");
    // The next crew brings none, then one brings its own, and the first stays as it was. An old report.md means nothing.
    std::fs::write(m.dir(&id).join("evidence/report.md"), "# Old").unwrap();
    std::fs::write(m.dir(&id).join("evidence/report-round-1.md"), "# First").unwrap();
    for (kind, task) in [("build", "case-none"), ("research", "report case-own")] {
        m.send_ensemble(&id, kind, task, &[]).unwrap();
        until(&m, &id, "everyone to rest", |m| !m.busy());
        if kind == "build" {
            m.answer(&id, &asked(&m, &id, Kind::End).id, true).unwrap();
            until(&m, &id, "everyone to rest", |m| !m.busy());
        }
    }
    assert!(told("build-2-checker-1").contains("The task was") && !told("build-2-checker-1").contains("The report is in"), "{}", told("build-2-checker-1"));
    assert!(told("research-3-checker-1").contains("evidence/research-3-report-round-1.md."), "{}", told("research-3-checker-1"));
    assert_eq!((note(&m, &id, "evidence/report.md").as_str(), note(&m, &id, "evidence/report-round-1.md").as_str()), ("# Old", "# First"));
}

#[test]
fn a_checker_that_starts_again_hears_of_its_own_report_only() {
    // The report of this round, a missing or edited file, and a session from before Lala kept whose report it is.
    for (case, has) in [("there", true), ("gone", false), ("changed", false), ("older", false)] {
        let w = world();
        let m = w.open();
        let id = w.run(&m, &format!("report case-again-{case}"));
        asked(&m, &id, Kind::End);
        until(&m, &id, "everyone to rest", |m| !m.busy());
        let dir = m.dir(&id);
        // Closed in the middle of the check, before the checker remembered anything.
        let m = reopened(&w, m, &id, |s| {
            s["run"]["phase"] = "check".into();
            s["asks"] = serde_json::json!([]);
            if case == "older" {
                s["run"].as_object_mut().unwrap().remove("report_hash");
            }
        });
        for f in std::fs::read_dir(dir.join("agents")).unwrap().flatten().filter(|f| f.file_name().to_string_lossy().contains("-checker-")) {
            std::fs::remove_file(f.path()).unwrap();
        }
        std::fs::write(dir.join("evidence/report.md"), "# Someone else's").unwrap();
        if case == "gone" {
            std::fs::remove_file(dir.join("evidence/report-round-1.md")).unwrap();
        } else if case == "changed" {
            std::fs::write(dir.join("evidence/report-round-1.md"), "# Replaced").unwrap();
        }
        m.resume();
        asked(&m, &id, Kind::End);
        let told = memory(&m, &id, "build-1-checker-1");
        assert!(told.contains("You were interrupted") && told.contains("Wrote hello.txt."), "it hears what was handed over: {told}");
        assert_eq!((told.contains("evidence/report-round-1.md."), told.contains("The report is in")), (has, has), "{case}: {told}");
    }
}

#[test]
fn a_crew_after_going_back_does_not_wake_up_with_the_memory_of_another() {
    let w = world();
    let m = w.open();
    let id = m.new_session(&m.add_project(&w.repo).unwrap().id, "which tools do you have. case-early").unwrap();
    until(&m, &id, "the lead to rest", |m| !m.busy());
    m.say(&id, "count one").unwrap();
    until(&m, &id, "the lead to rest", |m| !m.busy());
    let at = *m.marks(&id).last().unwrap();
    m.send_ensemble(&id, "build", "report case-before", &[]).unwrap();
    asked(&m, &id, Kind::End);
    until(&m, &id, "everyone to rest", |m| !m.busy());
    let back = m.fork(&id, Some(at)).unwrap();
    m.send_ensemble(&back, "build", "case-after", &[]).unwrap();
    asked(&m, &back, Kind::End);
    let n = m.session(&back).unwrap().run.unwrap().number;
    let told = memory(&m, &back, &format!("build-{n}-checker-1"));
    assert!(told.contains("case-after") && !told.contains("case-before") && !told.contains("The report is in"), "{told}");
}

#[test]
fn the_lead_hears_only_about_the_report_that_just_finished() {
    let w = world();
    let m = w.open();
    let id = m.new_session(&m.add_project(&w.repo).unwrap().id, "count").unwrap();
    until(&m, &id, "the lead to rest", |m| !m.busy());
    let evidence = m.dir(&id).join("evidence");
    std::fs::create_dir_all(&evidence).unwrap();
    std::fs::write(evidence.join("report.md"), "# Old").unwrap();
    for task in ["report case-first", "case-next"] {
        m.send_ensemble(&id, "research", task, &[]).unwrap();
        until(&m, &id, "the lead to hear from Research", |m| !m.busy());
    }
    let told = memory(&m, &id, "lead");
    let turns: Vec<_> = told.lines().filter(|l| l.contains("Research finished in")).collect();
    assert_eq!(turns.len(), 2, "{told}");
    assert!(turns[0].contains("Its report is evidence/report-round-1.md"), "{}", turns[0]);
    assert!(!turns[1].contains("Its report is"), "{}", turns[1]);
}
