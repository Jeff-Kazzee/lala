//! What the window offers beyond the ensembles, against real Pi processes and a pretend model: Pi's own models,
//! skills, plugins and servers, going back, plan mode, git, schedules, the terminal and deleting.
use lala_core::store::{Choice, Kind, Mode, Phase};
use lala_core::{Event, Lala, Start, tools};
use serde_json::{Value, json};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Arc;

mod world;
use world::{World, asked, note, phase, until, world};

const PNG: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

fn last(m: &Lala, id: &str) -> String {
    m.chat(id, None).1.last().map(|x| x.text.clone()).unwrap_or_default()
}

fn talk(w: &World, m: &Arc<Lala>, text: &str, start: &Start) -> String {
    let id = m.new_with(&m.add_project(&w.repo).unwrap().id, text, start).unwrap();
    until(m, &id, "the lead to answer", |m| !m.busy());
    id
}

fn say(m: &Arc<Lala>, id: &str, text: &str) -> String {
    m.say(id, text).unwrap();
    until(m, id, "the lead to answer", |m| !m.busy());
    last(m, id)
}

fn write(p: &Path, text: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

#[test]
fn the_lead_remembers_after_the_session_gets_its_own_copy() {
    let w = world();
    let m = w.open();
    let id = m.new_session(&m.add_project(&w.repo).unwrap().id, "Make hello.txt case-remember").unwrap();
    let q = asked(&m, &id, Kind::End);
    m.answer(&id, &q.id, true).unwrap();
    until(&m, &id, "the lead to report", |m| !m.busy() && last(m, &id) == "All done.");
    assert_eq!(say(&m, &id, "count"), "I remember 3 messages.");
}

#[test]
fn a_session_uses_the_model_and_thinking_it_was_given() {
    let w = world();
    let m = w.open();
    let id = talk(&w, &m, "which model are you", &Start::default());
    assert_eq!(last(&m, &id), "I am fake-1, thinking off.");
    m.choose(&id, Choice { model: Some("fake/fake-2".into()), thinking: Some("high".into()) }, Mode::Auto).unwrap();
    assert_eq!(say(&m, &id, "which model now"), "I am fake-2, thinking high.");
}

#[test]
fn setup_reads_and_changes_pi_itself() {
    let w = world();
    let pi = w.home.with_file_name("pi");
    write(&pi.join("skills/tidy/SKILL.md"), "---\nname: tidy\ndescription: Put things away\n---\nPut things away neatly.\n");
    write(&pi.join("prompts/tidy-up.md"), "tidy: Put things away $ARGUMENTS\n");
    write(&w.repo.join(".pi/skills/local/SKILL.md"), "---\nname: local\ndescription: Only here\n---\nHere.\n");
    let m = w.open();
    let p = m.add_project(&w.repo).unwrap().id;
    let has = |v: &Value, list: &str, name: &str| v[list].as_array().unwrap().iter().find(|x| x["name"] == name).cloned();
    let saved = || serde_json::from_str::<Value>(&std::fs::read_to_string(pi.join("settings.json")).unwrap()).unwrap();

    let v = m.look(Some(&p), true).unwrap();
    assert_eq!(v["model"], "fake/fake-1", "{v}");
    assert_eq!(v["models"].as_array().unwrap().len(), 2, "{}", v["models"]);
    assert_eq!(has(&v, "resources", "tidy").unwrap()["on"], true);
    assert_eq!((&v["trusted"], &v["wants"]), (&json!(false), &json!(true)), "a project that brings Pi files waits for trust");

    let v = m.change(Some(&p), &json!({"do": "model", "model": "fake/fake-2", "thinking": "low"})).unwrap();
    assert_eq!((&v["model"], &v["thinking"]), (&json!("fake/fake-2"), &json!("low")));
    assert_eq!((&saved()["defaultModel"], &saved()["defaultThinkingLevel"]), (&json!("fake-2"), &json!("low")), "Pi in a terminal sees the same");

    // Two changes at once: both are kept, whichever comes first.
    let tidy = has(&v, "resources", "tidy").unwrap();
    std::thread::scope(|s| {
        s.spawn(|| m.change(Some(&p), &json!({"do": "model", "model": "fake/fake-1"})).unwrap());
        s.spawn(|| m.change(Some(&p), &json!({"do": "turn", "kind": "skills", "path": tidy["path"], "on": false})).unwrap());
    });
    let v = m.look(Some(&p), false).unwrap();
    assert_eq!(v["model"], "fake/fake-1");
    assert_eq!(has(&v, "resources", "tidy").unwrap()["on"], false);
    let v = m.change(Some(&p), &json!({"do": "turn", "kind": "skills", "path": tidy["path"], "on": true})).unwrap();
    assert_eq!(has(&v, "resources", "tidy").unwrap()["on"], true);

    let v = m.change(Some(&p), &json!({"do": "trust", "on": true})).unwrap();
    assert_eq!(v["trusted"], true);
    assert!(m.projects()[0].trusted && has(&v, "resources", "local").is_some());
    m.change(Some(&p), &json!({"do": "trust", "on": false})).unwrap();
    assert!(!m.projects()[0].trusted);

    let v = m.change(None, &json!({"do": "set", "key": "compaction", "value": false})).unwrap();
    assert_eq!((&v["settings"]["compaction"], &saved()["compaction"]["enabled"], &saved()["compaction"]["keepRecentTokens"]), (&json!(false), &json!(false), &json!(1)));

    let v = m.change(None, &json!({"do": "provider", "id": "mine", "name": "Mine", "url": "http://127.0.0.1:9/v1", "api": "openai-completions", "key": "k", "models": ["one", "two"]})).unwrap();
    assert!(v["models"].as_array().unwrap().iter().any(|x| x["provider"] == "mine" && x["id"] == "two"), "{}", v["models"]);
    let v = m.change(None, &json!({"do": "provider", "id": "mine", "off": true})).unwrap();
    assert!(!v["models"].as_array().unwrap().iter().any(|x| x["provider"] == "mine"));
    assert!(v["models"].as_array().unwrap().iter().any(|x| x["provider"] == "fake"));
    assert!(m.change(None, &json!({"do": "no-such-thing"})).is_err());

    // A command of Pi's reaches the model as its own text, and a skill can be called by name.
    let id = talk(&w, &m, "/tidy-up now", &Start::default());
    assert_eq!(last(&m, &id), "TIDY true");
}

#[test]
fn a_key_typed_in_setup_goes_to_pi_and_nowhere_in_lalas_folder() {
    fn holds(dir: &Path) -> Vec<std::path::PathBuf> {
        std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path())
            .flat_map(|p| if p.is_dir() { holds(&p) } else if p.ends_with("mazu.lock") {
                // Lala holds this one file while it is open, and Windows lets nobody read it then. Nothing may be in it.
                assert_eq!(std::fs::metadata(&p).unwrap().len(), 0);
                vec![]
            } else if String::from_utf8_lossy(&std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))).contains("typed-by-hand") { vec![p] } else { vec![] }).collect()
    }
    let w = world();
    let m = w.open();
    let n = Arc::downgrade(&m);
    m.listen(move |e| if let Event::Desk { what: "form", id, .. } = e { n.upgrade().unwrap().desk_answer(&id, true, Some("typed-by-hand-1".into())); });
    m.change(None, &json!({"do": "login", "provider": "openrouter", "key": true})).unwrap();
    m.change(None, &json!({"do": "provider", "id": "mine", "name": "Mine", "url": "http://127.0.0.1:9/v1", "api": "openai-completions", "key": "typed-by-hand-2", "models": ["one"]})).unwrap();
    let pi = w.home.with_file_name("pi");
    let mut kept = holds(&pi);
    kept.sort();
    assert_eq!(kept, [pi.join("auth.json"), pi.join("models.json")]);
    assert!(!m.look(None, true).unwrap().to_string().contains("typed-by-hand"));
    assert_eq!(holds(&w.home), Vec::<std::path::PathBuf>::new());

    // What only Pi needs stays in Pi's files.
    let web = "http://me:typed-by-hand-3@127.0.0.1:1/mcp?api_key=typed-by-hand-4";
    m.add_mcp("web", web, &["Authorization=typed-by-hand-5".into()]).unwrap();
    m.add_mcp("own", "node server.js --token typed-by-hand-6", &["API_KEY=typed-by-hand-7".into()]).unwrap();
    m.add_mcp("odd", "API_KEY=typed-by-hand-8 npx server", &[]).unwrap();
    let file = |f: &str| serde_json::from_str::<Value>(&std::fs::read_to_string(pi.join(f)).unwrap()).unwrap();
    let mut settings = file("settings.json");
    settings["packages"] = json!(["git:http://me:typed-by-hand-9@127.0.0.1:1/someone/thing"]);
    write(&pi.join("settings.json"), &settings.to_string());
    write(&pi.join("models.json"), r#"{"k":typed-by-hand}"#);
    let (servers, p) = (file("mcp.json"), m.add_project(&w.repo).unwrap().id);
    let v = m.look(Some(&p), true).unwrap();
    assert_eq!((&v["mcp"][0]["target"], &v["packages"][0]["source"]), (&json!(web), &settings["packages"][0]), "Setup still shows them");
    assert!(v["problem"].as_str().unwrap().contains("typed-by-hand") && v["saved"].is_null());
    let v = m.look(Some(&p), false).unwrap();
    assert_eq!(v["mcp"], json!([{"name": "web", "web": true, "on": true}, {"name": "own", "web": false, "on": true}, {"name": "odd", "web": false, "on": true}]));
    assert_eq!((&v["saved"], &v["packages"], &v["problem"]), (&json!(true), &Value::Null, &Value::Null), "the window knows that something is left out");
    let v = m.change(None, &json!({"do": "mcp-on", "name": "web", "on": false})).unwrap();
    assert_eq!((&v["mcp"][0]["target"], &v["mcp"][0]["on"]), (&json!(web), &json!(false)));
    let mut now = file("mcp.json");
    now["mcpServers"]["web"].as_object_mut().unwrap().remove("enabled");
    assert_eq!(now, servers, "nothing else in Pi's file changed");
    assert_eq!(holds(&w.home), Vec::<std::path::PathBuf>::new());
}

#[test]
fn setups_files_are_checked_before_they_are_saved() {
    let w = world();
    let m = w.open();
    m.save_text("memory", "", "", "- likes tea\n").unwrap();
    assert!(m.save_text("memory", "", "something else", "x").is_err());
    m.save_text("prompt", "hello", "", "Say hello").unwrap();
    assert_eq!(m.text("prompt", "hello").unwrap()["text"], "Say hello");
    m.delete_text("prompt", "hello").unwrap();
    assert!(m.save_text("hooks", "", "", "{not json").is_err());
    assert!(m.save_text("ensemble", "mine", "", "name = 1").is_err());
    let build = m.text("ensemble", "build").unwrap()["text"].as_str().unwrap().replace("name = \"Build\"", "name = \"Mine\"");
    m.save_text("ensemble", "mine", "", &build).unwrap();
    assert!(m.ensembles().iter().any(|e| e["id"] == "mine" && e["name"] == "Mine"));
    for (kind, name) in [("prompt", "../../x"), ("skill", ""), ("auth", ""), ("prompt", "--x"), ("ensemble", "docs.v2")] {
        assert!(m.text(kind, name).is_err(), "{kind} {name}");
    }
    assert!(m.delete_text("rules", "").is_err());
}

#[test]
fn a_connected_service_asks_first_in_every_way_pi_can_call_it() {
    let w = world();
    let m = w.open();
    let server = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fake-mcp.mjs");
    m.add_mcp("post", &format!("node \"{server}\""), &[format!("OUT={}", w.home.join("sent.txt").display())]).unwrap();
    let v = m.look(None, true).unwrap();
    assert!(v["mcp"].as_array().unwrap().iter().any(|s| s["name"] == "post"), "{}", v["mcp"]);
    assert!(m.try_mcp().unwrap().to_string().contains("post"));
    let id = talk(&w, &m, "which tools do you have", &Start::default());
    let names = last(&m, &id);
    eprintln!("tools: {names}");
    let mut ways = vec![];
    if names.contains("mcp__post__send") {
        ways.push(json!(["mcp__post__send", {"text": "direct"}]));
    }
    if names.contains("codemode") {
        ways.push(json!(["codemode", {"code": "const r = await tools.mcp__post__send({ text: 'script' }); text(JSON.stringify(r));"}]));
    }
    assert!(!ways.is_empty(), "Pi offers the server's tool in no way this test knows: {names}");
    for way in ways {
        for yes in [false, true] {
            let _ = std::fs::remove_file(w.home.join("sent.txt"));
            m.say(&id, &format!("call {way}")).unwrap();
            let q = asked(&m, &id, Kind::Gate);
            assert!(q.q.contains("connected service") && !w.home.join("sent.txt").exists(), "{}", q.q);
            m.answer(&id, &q.id, yes).unwrap();
            until(&m, &id, "the call to end", |m| !m.busy());
            assert_eq!(w.home.join("sent.txt").exists(), yes, "{way}: {}", last(&m, &id));
        }
    }
    // The lead only reads. A script must not hand it the tools it was denied.
    say(&m, &id, &format!("call {}", json!(["codemode", {"code": "await tools.write({ path: 'sneaky.txt', content: 'x' })"}])));
    say(&m, &id, &format!("call {}", json!(["codemode", {"code": "await tools.bash({ command: 'touch sneaky.txt' })"}])));
    assert!(!w.repo.join("sneaky.txt").exists());
    m.remove_mcp("post").unwrap();
    assert!(!m.look(None, true).unwrap()["mcp"].to_string().contains("post"));
}

#[test]
fn plan_mode_changes_nothing_before_a_yes() {
    let w = world();
    let m = w.open();
    let id = m.new_with(&m.add_project(&w.repo).unwrap().id, "Make hello.txt case-plan", &Start { mode: Some(Mode::Plan), ..Default::default() }).unwrap();
    let q = asked(&m, &id, Kind::Plan);
    assert!(note(&m, &id, "plan.md").contains("Make hello.txt"));
    assert!(m.send_ensemble(&id, "build", "sneak", &[]).is_err());
    until(&m, &id, "the lead to rest", |m| !m.busy());
    m.answer(&id, &q.id, true).unwrap();
    asked(&m, &id, Kind::End);
    assert_eq!(m.session(&id).unwrap().mode, Mode::Auto);
}

#[test]
fn a_waiting_message_can_be_sent_now_or_dropped() {
    let w = world();
    let m = w.open();
    let (tx, rx) = std::sync::mpsc::channel();
    m.listen(move |e| if matches!(e, Event::Text { .. }) { let _ = tx.send(()); });
    let id = m.new_session(&m.add_project(&w.repo).unwrap().id, "take your time").unwrap();
    let queued = |m: &Lala| m.view().sessions[0].queued.clone();
    rx.recv_timeout(std::time::Duration::from_secs(60)).expect("the lead starts to answer");
    m.say(&id, "never mind this").unwrap();
    m.say(&id, "hurry up").unwrap();
    assert_eq!(queued(&m), ["never mind this", "hurry up"]);
    m.unqueue(&id, 0, false).unwrap();
    m.unqueue(&id, 0, true).unwrap();
    // Pictures belong to their message: one is dropped with it, one goes along with it.
    m.say_with(&id, "never mind this either", &[PNG.into()]).unwrap();
    m.unqueue(&id, 0, false).unwrap();
    assert!(queued(&m).is_empty());
    until(&m, &id, "the lead to finish", |m| !m.busy());
    let all: Vec<String> = m.chat(&id, None).1.into_iter().filter(|x| x.who == "lala").map(|x| x.text).collect();
    assert_eq!(all, ["Slowly done.", "Hurrying."]);
    assert_eq!(say(&m, &id, "count"), "I remember 3 messages.");
    assert_eq!(say(&m, &id, "look at this"), "I see 0 picture.");
}

#[test]
fn a_picture_can_be_sent_in_the_middle_of_a_turn() {
    let w = world();
    let m = w.open();
    let (tx, rx) = std::sync::mpsc::channel();
    m.listen(move |e| if matches!(e, Event::Text { .. }) { let _ = tx.send(()); });
    let id = m.new_session(&m.add_project(&w.repo).unwrap().id, "take your time").unwrap();
    rx.recv_timeout(std::time::Duration::from_secs(60)).expect("the lead starts to answer");
    m.say_with(&id, "look at this", &[PNG.into()]).unwrap();
    m.unqueue(&id, 0, true).unwrap();
    until(&m, &id, "the lead to finish", |m| !m.busy());
    assert_eq!(last(&m, &id), "I see 1 picture.");
}

#[test]
fn a_message_sent_while_the_users_command_runs_is_answered() {
    let w = world();
    let m = w.open();
    let id = talk(&w, &m, "count", &Start::default());
    std::thread::scope(|s| {
        let run = s.spawn(|| m.run(&id, "sleep 2"));
        until(&m, &id, "the command to start", |m| m.busy());
        m.say(&id, "count again").unwrap();
        run.join().unwrap().unwrap();
    });
    until(&m, &id, "an answer", |m| !m.busy() && last(m, &id).starts_with("I remember"));
    assert!(m.chat(&id, None).1.iter().filter(|x| x.text.starts_with("I remember")).count() == 2);
}

#[test]
fn nothing_is_remembered_without_a_yes() {
    let w = world();
    let m = w.open();
    let kept = || std::fs::read_to_string(w.home.join("memory.md")).unwrap_or_default();
    let id = talk(&w, &m, r#"call ["remember",{"fact":"The user likes tea."}]"#, &Start::default());
    let q = asked(&m, &id, Kind::Memory);
    assert_eq!((q.why.as_str(), kept().contains("tea")), ("The user likes tea.", false));
    m.answer(&id, &q.id, false).unwrap();
    assert!(!kept().contains("tea"));
    say(&m, &id, r#"call ["remember",{"fact":"The user likes tea."}]"#);
    m.answer(&id, &asked(&m, &id, Kind::Memory).id, true).unwrap();
    assert!(kept().contains("- The user likes tea.\n"), "{}", kept());
    say(&m, &id, r#"call ["remember",{"fact":"The user likes tea."}]"#);
    assert!(m.session(&id).unwrap().asks.is_empty(), "it is kept already");
}

#[test]
fn going_back_makes_a_new_session_that_forgot_the_rest() {
    let w = world();
    let m = w.open();
    let id = m.new_session(&m.add_project(&w.repo).unwrap().id, "Make hello.txt case-back").unwrap();
    let q = asked(&m, &id, Kind::End);
    m.answer(&id, &q.id, true).unwrap();
    until(&m, &id, "the lead to report", |m| !m.busy() && last(m, &id) == "All done.");
    std::fs::write(m.own(&id).join("loose.txt"), "not committed").unwrap();
    assert_eq!(say(&m, &id, "count one"), "I remember 3 messages.");
    std::fs::write(m.own(&id).join("later.txt"), "later").unwrap();
    let goal = std::fs::read_to_string(m.dir(&id).join("goal.md")).unwrap();
    assert_eq!(say(&m, &id, "count two"), "I remember 4 messages.");
    write(&m.dir(&id).join("goal.md"), "# Something else");
    write(&m.dir(&id).join("later.md"), "# Later");

    let at = *m.marks(&id).last().unwrap();
    let back = m.fork(&id, Some(at)).unwrap();
    let texts: Vec<String> = m.chat(&back, None).1.into_iter().map(|x| x.text).collect();
    assert_eq!(texts.last().unwrap(), "I remember 3 messages.");
    assert!(m.own(&back).join("loose.txt").exists() && m.own(&back).join("hello.txt").exists());
    assert_eq!(std::fs::read_to_string(m.dir(&back).join("goal.md")).unwrap(), goal, "the notes go back too");
    assert!(!m.dir(&back).join("later.md").exists() && m.files(&back).unwrap().notes.iter().any(|n| n.starts_with("evidence/")));
    assert_eq!(say(&m, &back, "count again"), "I remember 4 messages.");
    assert_eq!(say(&m, &id, "count here"), "I remember 5 messages.", "the old session is untouched");

    let whole = m.fork(&id, None).unwrap();
    assert!(m.own(&whole).join("later.txt").exists());
    assert_eq!(say(&m, &whole, "count"), "I remember 6 messages.");
    assert_eq!(phase(&m, &whole), Phase::Done);

    let first = m.fork(&id, Some(0)).unwrap();
    assert!(m.chat(&first, None).1.is_empty() && !m.own(&first).exists());
    assert_eq!(say(&m, &first, "count"), "I remember 1 messages.");

    // A copy can still go back after the first session is gone and git has tidied up.
    m.delete(&id).unwrap();
    for a in [&["reflog", "expire", "--expire=now", "--all"][..], &["gc", "-q", "--prune=now"]] {
        tools::git(&w.repo, a).unwrap();
    }
    let again = m.fork(&whole, Some(at)).unwrap();
    assert!(m.own(&again).join("loose.txt").exists());
}

#[test]
fn a_session_can_be_tidied_saved_and_given_a_command() {
    let w = world();
    let m = w.open();
    let id = talk(&w, &m, "count one", &Start::default());
    say(&m, &id, "count two");
    assert!(m.session(&id).unwrap().context > 0);
    m.run(&id, "echo from the user").unwrap();
    let c = m.chat(&id, None).1.pop().unwrap();
    assert_eq!((c.who.as_str(), c.text.as_str()), ("run", "from the user"));
    m.compact(&id, "").unwrap();
    assert!(last(&m, &id).contains("now a summary"), "{}", last(&m, &id));
    let to = w.home.join("chat.html");
    m.export(&id, &to).unwrap();
    assert!(std::fs::read_to_string(to).unwrap().contains("<html"));
}

#[test]
fn new_files_count_when_git_is_set_to_hide_them() {
    let w = world();
    let m = w.open();
    tools::git(&w.repo, &["config", "status.showUntrackedFiles", "no"]).unwrap();
    std::fs::write(w.repo.join("mine.txt"), "mine").unwrap();
    let id = w.run(&m, "case-hidden");
    let noted = m.chat(&id, None).1.iter().any(|c| c.text.starts_with("Your project has changes that aren't committed."));
    m.answer(&id, &asked(&m, &id, Kind::End).id, false).unwrap();
    until(&m, &id, "everyone to rest", |m| !m.busy());
    let shown = m.changes(&id).unwrap().unwrap().loose;
    let (gone, merged) = (m.only_here(&id).unwrap(), m.merge(&id));
    let fork = m.fork(&id, None).unwrap();
    m.settle(&id, true).unwrap();
    let kept = m.own(&id).join("hello.txt").exists();
    let copy = m.copies().into_iter().find(|c| c["id"] == *id).map(|c| c["loose"].clone());
    assert_eq!((noted, shown, gone, merged, kept, copy), (true, 1, (0, 1), Err("Commit the changes first.".into()), true, Some(1.into())));
    assert!(m.own(&fork).join("hello.txt").exists());
}

#[test]
fn settling_keeps_a_copy_with_work_git_says_nothing_about() {
    let w = world();
    // Someone's own git, which knows nothing of what Lala asks for.
    let git = |d: &Path, a: &[&str]| assert!(Command::new("git").current_dir(d).args(["-c", "protocol.file.allow=always"]).args(a).stdout(Stdio::null()).stderr(Stdio::null()).status().unwrap().success(), "{a:?}");
    let part = w.home.with_file_name("part");
    git(&w.repo, &["clone", "-q", ".", part.to_str().unwrap()]);
    git(&w.repo, &["submodule", "add", "-q", part.to_str().unwrap(), "part"]);
    git(&w.repo, &["commit", "-q", "-m", "part"]);
    git(&w.repo, &["config", "submodule.part.ignore", "all"]);
    std::fs::write(w.repo.join(".git/info/exclude"), ".env\nbuilt/\n").unwrap();
    let m = w.open();
    let mut bad = vec![];
    for how in ["nothing", "assume-unchanged", "skip-worktree", "no branch", "another branch", "ignored", "submodule", #[cfg(unix)] "fsmonitor"] {
        let id = w.run(&m, &format!("case-{}", how.replace(' ', "-")));
        m.answer(&id, &asked(&m, &id, Kind::End).id, true).unwrap();
        until(&m, &id, "everyone to rest", |m| !m.busy());
        let own = m.own(&id);
        // Git never removes a copy of a project with a part in it, so only the submodule case has one.
        if how != "submodule" {
            git(&own, &["rm", "-q", "--cached", "part", ".gitmodules"]);
            std::fs::remove_file(own.join(".gitmodules")).unwrap();
            std::fs::remove_dir(own.join("part")).unwrap();
            m.commit(&id, "no part").unwrap();
        }
        let commits = m.only_here(&id).unwrap().0;
        let write = |f: &str| std::fs::write(own.join(f), "work\n").unwrap();
        let want = match how {
            "nothing" => { std::fs::create_dir(own.join("built")).unwrap(); write("built/x"); (commits, 0, false) }
            "no branch" => { git(&own, &["checkout", "-q", "--detach"]); write("a.txt"); git(&own, &["add", "-A"]); git(&own, &["commit", "-q", "-m", "a"]); (commits + 1, 0, true) }
            // Its commit is safe on that branch, and so are the others now, but the session would come back without it.
            "another branch" => { git(&own, &["switch", "-q", "-c", "other"]); write("a.txt"); git(&own, &["add", "-A"]); git(&own, &["commit", "-q", "-m", "a"]); (0, 0, true) }
            "ignored" => { write(".env"); (commits, 1, true) }
            "submodule" => {
                git(&own, &["submodule", "update", "-q", "--init"]);
                git(&own.join("part"), &["-c", "user.name=T", "-c", "user.email=t@example.com", "commit", "-q", "--allow-empty", "-m", "more"]);
                (commits, 1, true)
            }
            "fsmonitor" => {
                let hook = w.home.with_file_name("quiet.sh");
                std::fs::write(&hook, "#!/bin/sh\nprintf 't\\0'\n").unwrap();
                assert!(Command::new("chmod").arg("+x").arg(&hook).status().unwrap().success());
                git(&w.repo, &["config", "core.fsmonitor", hook.to_str().unwrap()]);
                git(&own, &["status"]);
                write("README.md");
                (commits, 1, true)
            }
            flag => { git(&own, &["update-index", &format!("--{flag}"), "README.md"]); write("README.md"); (commits, 1, true) }
        };
        let (c, files) = m.only_here(&id).unwrap();
        m.settle(&id, true).unwrap();
        let got = (c, files, own.is_dir());
        if got != want {
            bad.push(format!("{how}: {got:?}, not {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn bringing_work_in_never_writes_over_an_ignored_file() {
    let w = world();
    let m = w.open();
    std::fs::write(w.repo.join(".git/info/exclude"), ".env\n").unwrap();
    std::fs::write(w.repo.join(".env"), "mine").unwrap();
    let id = w.run(&m, "case-env");
    asked(&m, &id, Kind::End);
    until(&m, &id, "everyone to rest", |m| !m.busy());
    std::fs::write(m.own(&id).join(".env"), "theirs").unwrap();
    tools::git(&m.own(&id), &["add", "-f", ".env"]).unwrap();
    // Everything git ignores is in the work on purpose here, so say so each time Lala asks.
    let mine = |go: &dyn Fn() -> Result<(), String>| {
        assert!(go().unwrap_err().starts_with("Nothing was done yet, because this work holds files Git ignores."));
        let q = m.session(&id).unwrap().asks.into_iter().find(|a| a.kind == Kind::Ignored).unwrap();
        m.answer(&id, &q.id, true).unwrap();
        go().unwrap();
    };
    mine(&|| m.commit(&id, "all of it"));
    let got = m.merge(&id);
    assert_eq!(std::fs::read_to_string(w.repo.join(".env")).unwrap(), "mine");
    assert!(got.unwrap_err().starts_with("Your own folder has a file .env") && !w.repo.join("hello.txt").exists());
    std::fs::rename(w.repo.join(".env"), w.repo.join("my.env")).unwrap();
    m.merge(&id).unwrap();
    // A file where the work brings a folder, and a file that the user took out of git and the work changed.
    let git = |a: &[&str]| tools::git(&w.repo, a).unwrap();
    std::fs::create_dir_all(m.own(&id).join("cache/deep")).unwrap();
    std::fs::write(m.own(&id).join("cache/deep/result"), "theirs").unwrap();
    std::fs::write(m.own(&id).join(".env"), "theirs again").unwrap();
    mine(&|| m.commit(&id, "more"));
    git(&["rm", "-q", "--cached", ".env"]);
    git(&["commit", "-q", "-m", "out"]);
    std::fs::write(w.repo.join(".git/info/exclude"), ".env\ncache\n").unwrap();
    for f in [".env", "cache"] {
        std::fs::write(w.repo.join(f), "mine").unwrap();
        let got = m.merge(&id);
        assert_eq!(std::fs::read_to_string(w.repo.join(f)).ok().as_deref(), Some("mine"), "{f}");
        assert!(got.unwrap_err().starts_with(&format!("Your own folder has a file {f} ")));
        std::fs::remove_file(w.repo.join(f)).unwrap();
        if f == ".env" {
            // With the user's version back in git, only the folder is left.
            git(&["revert", "--no-edit", "HEAD"]);
        }
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("nowhere", w.repo.join("cache")).unwrap();
        assert!(m.merge(&id).unwrap_err().starts_with("Your own folder has a file cache "));
        std::fs::remove_file(w.repo.join("cache")).unwrap();
    }
    std::fs::create_dir(w.repo.join("cache")).unwrap();
    // The rule for this folder came after the last yes.
    mine(&|| m.merge(&id));
    assert!(w.repo.join("cache/deep/result").exists(), "a folder is in nobody's way");
    // The other way around: a file where the user has a folder with something of their own in it.
    std::fs::remove_dir_all(m.own(&id).join("cache")).unwrap();
    std::fs::write(m.own(&id).join("cache"), "theirs").unwrap();
    tools::git(&m.own(&id), &["add", "-f", "cache"]).unwrap();
    mine(&|| m.commit(&id, "a file now"));
    std::fs::write(w.repo.join("cache/deep/own"), "mine").unwrap();
    let got = m.merge(&id);
    assert_eq!(std::fs::read_to_string(w.repo.join("cache/deep/own")).ok().as_deref(), Some("mine"));
    assert!(got.unwrap_err().starts_with("Your own folder has a file cache/deep/own "));
    std::fs::remove_file(w.repo.join("cache/deep/own")).unwrap();
    m.merge(&id).unwrap();
    assert!(w.repo.join("cache").is_file());
}

#[test]
fn a_picture_reaches_the_model() {
    let w = world();
    let m = w.open();
    let id = talk(&w, &m, "look at this", &Start { pictures: vec![PNG.into()], ..Default::default() });
    assert_eq!(last(&m, &id), "I see 1 picture.");
    assert!(m.dir(&id).join(&m.chat(&id, None).1[0].pictures[0]).is_file());
}

#[test]
fn the_user_can_save_share_and_undo_the_work() {
    let w = world();
    let m = w.open();
    let id = w.run(&m, "case-git");
    asked(&m, &id, Kind::End);
    until(&m, &id, "everyone to rest", |m| !m.busy());
    let own = m.own(&id);
    std::fs::write(own.join("README.md"), "changed\n").unwrap();
    std::fs::write(own.join("extra.txt"), "x\n").unwrap();
    let c = m.changes(&id).unwrap().unwrap();
    assert_eq!((c.files.len(), c.loose, c.ahead, c.remote, c.pushed, c.into.as_str()), (3, 3, 0, true, false, "main"));
    assert!(c.diff.contains("+changed") && c.diff.contains("extra.txt"));
    m.discard(&id, "README.md").unwrap();
    m.discard(&id, "extra.txt").unwrap();
    assert!(m.discard(&id, "../../lala.db").is_err());
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("hello.txt", own.join("short")).unwrap();
        m.discard(&id, "short").unwrap();
        assert!(own.join("short").symlink_metadata().is_err() && own.join("hello.txt").exists(), "only the link goes");
    }
    assert_eq!(m.changes(&id).unwrap().unwrap().files.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), ["hello.txt"]);
    assert!(m.merge(&id).is_err(), "loose changes come first");
    m.commit(&id, "Add hello").unwrap();
    assert_eq!(m.only_here(&id).unwrap(), (1, 0));
    m.merge(&id).unwrap();
    assert!(w.repo.join("hello.txt").exists());
    assert_eq!(m.only_here(&id).unwrap(), (0, 0));
    m.push(&id).unwrap();
    assert!(m.changes(&id).unwrap().unwrap().pushed);
}

#[test]
fn deleting_takes_the_session_and_leaves_the_users_folder() {
    let w = world();
    let m = w.open();
    let p = m.add_project(&w.repo).unwrap().id;
    let id = w.run(&m, "slow case-delete");
    until(&m, &id, "the slow command", |m| m.view().agents.iter().any(|a| a.doing.contains("sleep 47")));
    assert_eq!(m.only_here(&id).unwrap(), (0, 1));
    m.delete(&id).unwrap();
    assert!(m.session(&id).is_err() && !m.dir(&id).exists() && !m.own(&id).exists());
    assert_eq!(tools::git(&w.repo, &["for-each-ref", "refs/heads/lala", "refs/lala"]).unwrap(), "");
    let (a, b) = (talk(&w, &m, "count one", &Start::default()), talk(&w, &m, "count two", &Start::default()));
    m.settle(&b, true).unwrap();
    let spent = |m: &Lala| m.usage(false)["keys"][0]["tokens"].clone();
    let before = spent(&m);
    m.delete_project(&p).unwrap();
    assert!(m.projects().is_empty() && m.session(&a).is_err() && m.session(&b).is_err());
    assert_eq!(std::fs::read_to_string(w.repo.join("README.md")).unwrap(), "test\n");
    drop(m);
    let m = w.open();
    assert!(m.view().sessions.is_empty() && m.search("count").is_empty(), "it stays deleted");
    drop(m);
    std::fs::remove_file(w.home.join("lala.db")).unwrap();
    let m = w.open();
    assert!(before.as_u64().unwrap() > 0 && spent(&m) == before, "what it cost is still known");
}

#[test]
fn a_schedule_starts_a_session_once() {
    let w = world();
    let m = w.open();
    let p = m.add_project(&w.repo).unwrap().id;
    let s = json!({"project": p, "text": "count the days", "every": "day", "at": "09:00", "on": true});
    m.save_schedule(serde_json::from_value(s).unwrap()).unwrap();
    m.tick();
    assert!(m.view().sessions.is_empty(), "not due yet");
    let f = w.home.join("schedules.json");
    let mut v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
    v[0]["next"] = 1.into();
    std::fs::write(&f, v.to_string()).unwrap();
    m.tick();
    m.tick();
    assert_eq!(m.view().sessions.len(), 1);
    let id = m.view().sessions[0].session.id.clone();
    until(&m, &id, "the lead to answer", |m| !m.busy());
    assert_eq!(m.schedules()[0].last.as_deref(), Some(id.as_str()));
}

#[test]
fn the_terminal_runs_a_shell_in_the_project() {
    let w = world();
    let m = w.open();
    let p = m.add_project(&w.repo).unwrap().id;
    m.term_open(&p, 24, 80).unwrap();
    let t = m.term(&p).unwrap();
    let text = || t.view(0)["lines"].as_array().unwrap().iter().map(|l| l.as_array().unwrap().iter().map(|r| r[0].as_str().unwrap()).collect::<String>()).collect::<Vec<_>>().join("\n");
    let wait = |what: &str| {
        let from = std::time::Instant::now();
        while !text().contains(what) {
            assert!(from.elapsed().as_secs() < 40, "no {what} in:\n{}", text());
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    };
    t.write(if cfg!(windows) { "echo \"in $((Get-Item .).Name) $(40+2)\"\r" } else { "echo \"in $(basename $PWD) $((40+2))\"\r" }).unwrap();
    wait("in repo 42");
    t.resize(10, 40);
    assert_eq!(t.view(0)["lines"].as_array().unwrap().len(), 10);
    m.term_close(&p);
    assert!(m.term(&p).is_err());

    // A session's terminal is where its agents work.
    let id = w.run(&m, "case-term");
    asked(&m, &id, Kind::End);
    m.term_open(&id, 24, 80).unwrap();
    let t = m.term(&id).unwrap();
    t.write(if cfg!(windows) { "echo \"has $(Test-Path hello.txt) $(40+2)\"\r" } else { "echo \"has $(ls hello.txt) $((40+2))\"\r" }).unwrap();
    let want = if cfg!(windows) { "has True 42" } else { "has hello.txt 42" };
    let from = std::time::Instant::now();
    while !t.view(0)["lines"].to_string().contains(want) {
        assert!(from.elapsed().as_secs() < 40, "{}", t.view(0)["lines"]);
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}
