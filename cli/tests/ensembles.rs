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
