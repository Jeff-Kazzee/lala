use lala_core::{Lala, ensemble, limits, pi, store};
use serde_json::{Value, json};

#[test]
fn records_split_on_lf_only() {
    let mut got = vec![];
    pi::records("{\"a\":\"x\u{2028}y\"}\r\nnot json\n{\"a\":\"z\"}".as_bytes(), |v| { got.push(v["a"].as_str().unwrap().to_string()); true });
    assert_eq!(got, ["x\u{2028}y", "z"]);
}

#[test]
fn a_notice_is_short() {
    assert_eq!(pi::brief("docs failed: 405: <!DOCTYPE html><title>x</title><a href=\"ian... Run /mcp to fix."), "docs failed: 405: it sent a web page instead of an answer. Run /mcp to fix.");
    assert_eq!(pi::brief("3 < 5"), "3 < 5");
    assert_eq!(pi::brief("MCP servers need attention:\n  config: C:\\pi\\mcp.json: Unexpected token 'w', ...\"\n  \"k\": word}\" is not valid JSON\n  docs: failed: spawn word ENOENT\n  mail: needs sign-in\nRun /mcp to fix."),
        "MCP servers need attention:\n  config: C:\\pi\\mcp.json has a mistake in it\n  docs: failed\n  mail: needs sign-in\nRun /mcp to fix.");
    assert_eq!(pi::brief(&"é".repeat(900)).chars().count(), 401);
}

#[test]
fn reading_stays_inside_the_project() {
    let d = tempfile::tempdir().unwrap();
    let repo = d.path().join("repo");
    std::fs::create_dir_all(repo.join("src")).unwrap();
    std::fs::write(d.path().join("secret.txt"), "secret").unwrap();
    std::fs::write(repo.join("src/a.txt"), "hello").unwrap();
    std::fs::write(repo.join("pic.bin"), [0u8, 159, 146, 150]).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(d.path().join("secret.txt"), repo.join("link.txt")).unwrap();
    let home = d.path().join("lala");
    std::fs::create_dir_all(home.join("sessions/s")).unwrap();
    let m = Lala::open(&home).unwrap();
    let p = m.add_project(&repo).unwrap();
    drop(m);
    let s = store::Session { id: "s".into(), project: p.id, title: "T".into(), ..Default::default() };
    store::write_json(&home.join("sessions/s/session.json"), &s).unwrap();
    store::append(&home.join("sessions/s/chat.jsonl"), &store::Message { at: 1, who: "you".into(), text: "find the pagoda".into(), pictures: vec![] }).unwrap();
    std::fs::remove_file(home.join("lala.db")).unwrap();
    let m = Lala::open(&home).unwrap();
    assert_eq!(m.search("pagoda"), ["s"], "a lost database is filled again from the files");
    assert_eq!(m.read("s", false, "src/a.txt").unwrap().text, "hello");
    assert!(m.read("s", false, "pic.bin").unwrap().note.is_some());
    assert_eq!(m.find_files("s", "A.TXT").unwrap(), ["src/a.txt"]);
    for bad in ["../secret.txt", "link.txt", d.path().join("secret.txt").to_str().unwrap()] {
        assert!(m.read("s", false, bad).is_err(), "{bad} must not be readable");
    }
    assert!(m.read("s", true, "../../lala.db").is_err());
    m.save("s", false, "src/a.txt", "hello", "bye").unwrap();
    assert!(m.save("s", false, "src/a.txt", "hello", "again").is_err(), "a file that changed meanwhile is not overwritten");
    assert_eq!(m.read("s", false, "src/a.txt").unwrap().text, "bye");
    assert!(m.save("s", false, "../secret.txt", "secret", "x").is_err());
}

#[test]
fn plan_limits_are_read_from_what_each_program_prints() {
    let c = limits::read_claude("You are using your subscription.\n\nCurrent session: 12% used · resets 4pm (America/Denver)\nCurrent week (all models): 3% used · day 1 of 7 · resets Dec 31, 10am (America/Denver)\n");
    assert_eq!(c, [json!({"name": "Session", "used": 12.0, "when": "4pm"}), json!({"name": "Week (all models)", "used": 3.0, "when": "Dec 31, 10am"})]);
    let want = json!({"tier": "pro", "meters": [{"name": "5 hours", "used": 7.0, "resets": 100}, {"name": "This week", "used": 41.0, "resets": 200}]});
    assert_eq!(limits::read_chatgpt(&json!({"rateLimits": {"planType": "pro", "primary": {"usedPercent": 7, "windowDurationMins": 300, "resetsAt": 100}, "secondary": {"usedPercent": 41, "windowDurationMins": 10080, "resetsAt": 200}}})), want);
    assert_eq!(limits::read_chatgpt(&json!({"plan_type": "pro", "rate_limits": {"primary": {"used_percent": 7, "window_minutes": 300, "reset_at": 100}, "secondary": {"used_percent": 41, "window_minutes": 10080, "reset_at": 200}}})), want);
    let g = limits::read_grok(&json!({"plan": "SuperGrok", "period": "weekly", "usedPercent": 9, "resetsAt": "2026-12-31T00:00:00Z", "payAsYouGo": {"mode": "off", "usedCents": 0}}));
    assert_eq!((&g["meters"][0]["used"], &g["meters"][0]["resets"], &g["extra"]), (&json!(9.0), &json!(1_798_675_200), &Value::Null));
    let o = limits::read_opencode(&json!({"data": {"go": {"rolling": {"percent": 1, "resetsAt": 5000}, "weekly": {"percent": 2}, "monthly": {}}}}));
    assert_eq!(o["meters"], json!([{"name": "5 hours", "used": 1.0, "resets": 5}, {"name": "This week", "used": 2.0, "resets": null}]));
}

#[test]
fn choosing_a_model_only_touches_its_own_lines() {
    let d = tempfile::tempdir().unwrap();
    ensemble::install(d.path()).unwrap();
    let text = || std::fs::read_to_string(d.path().join("build.toml")).unwrap();
    let old = text();
    let pick = |m: Option<&str>, t: Option<&str>| store::Choice { model: m.map(Into::into), thinking: t.map(Into::into) };
    ensemble::choose(d.path(), "build", true, &pick(Some("a/b"), Some("high"))).unwrap();
    let e = ensemble::load(d.path(), "build").unwrap();
    assert_eq!((e.checker.model.as_deref(), e.checker.thinking.as_deref(), e.worker.model), (Some("a/b"), Some("high"), None));
    ensemble::choose(d.path(), "build", true, &pick(Some("c/d"), None)).unwrap();
    assert_eq!(ensemble::load(d.path(), "build").unwrap().checker.model.as_deref(), Some("c/d"));
    ensemble::choose(d.path(), "build", true, &pick(None, None)).unwrap();
    assert_eq!(text(), old);
}

#[test]
fn colours_are_taken_out_of_what_plugins_say() {
    assert_eq!(pi::plain("\u{1b}[31mred\u{1b}[0m\u{7} <b>\n"), "red <b>");
}

#[test]
fn picked_plugins_are_pinned() {
    let d = tempfile::tempdir().unwrap();
    for p in Lala::open(d.path()).unwrap().picks().as_array().unwrap() {
        for k in ["name", "version", "integrity", "about"] {
            assert!(p[k].as_str().is_some_and(|x| !x.is_empty()), "{p}");
        }
        assert!(p["integrity"].as_str().unwrap().starts_with("sha512-"));
    }
}

#[test]
fn a_message_saved_by_the_first_version_can_be_read() {
    let old: Vec<store::Said> = serde_json::from_value(json!(["hello", {"text": "look", "pictures": ["a.png"]}])).unwrap();
    assert_eq!((old[0].text.as_str(), old[1].pictures.len()), ("hello", 1));
}

#[test]
fn only_a_folder_that_was_in_use_counts_as_an_old_home() {
    let d = tempfile::tempdir().unwrap();
    let (new, old) = (d.path().join("Lala"), d.path().join("Mazu"));
    assert_eq!(lala_core::home_in(d.path()), new);
    std::fs::create_dir_all(old.join("core")).unwrap();
    assert_eq!(lala_core::home_in(d.path()), new, "a copy of the source is not a home");
    std::fs::write(old.join("mazu.lock"), "").unwrap();
    assert_eq!(lala_core::home_in(d.path()), old);
    std::fs::create_dir(&new).unwrap();
    assert_eq!(lala_core::home_in(d.path()), old, "an empty folder hides nothing");
    drop(Lala::open(&new).unwrap());
    assert_eq!(lala_core::home_in(d.path()), new, "once Lala has worked in its own folder, it stays there");
}

/// The database `name` the way version 0.1.0 leaves it when it is killed: `word` is in a table, in free pages and in the -wal,
/// and a damaged one was put aside before.
fn left_by_0_1_0(home: &std::path::Path, name: &str, word: &str) {
    let d = tempfile::tempdir().unwrap();
    let c = rusqlite::Connection::open(d.path().join("old.db")).unwrap();
    c.pragma_update(None, "journal_mode", "WAL").unwrap();
    c.execute_batch("CREATE TABLE usage(at INTEGER, project TEXT, session TEXT, who TEXT, provider TEXT, model TEXT, plan INTEGER, input INTEGER, cached INTEGER, output INTEGER, cost REAL);
        CREATE INDEX usage_at ON usage(at);
        CREATE TABLE cache(key TEXT PRIMARY KEY, at INTEGER, body TEXT);
        CREATE VIRTUAL TABLE chat USING fts5(session UNINDEXED, text, tokenize='porter unicode61');
        INSERT INTO chat VALUES('s', 'find the pagoda');
        INSERT INTO usage VALUES(unixepoch(), 'p', 's', 'Lala', 'fake', 'fake-1', 0, 700, 0, 7, 0.5), (unixepoch(), 'p', 's', 'Lala', 'fake', 'fake-1', 0, 700, 0, 7, 0.5);
        PRAGMA user_version = 2;").unwrap();
    let keep = |key: &str| c.execute("INSERT INTO cache VALUES(?1, 1, ?2)", [key, &format!("{word} ").repeat(2000)]).unwrap();
    keep("pi:");
    keep("pi:p");
    c.execute("DELETE FROM cache WHERE key = 'pi:'", []).unwrap();
    c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(())).unwrap();
    keep("pi:q");
    for (from, to) in [("old.db", "db"), ("old.db-wal", "db-wal"), ("old.db", "damaged")] {
        std::fs::copy(d.path().join(from), home.join(format!("{name}.{to}"))).unwrap();
        assert!(holds(&home.join(format!("{name}.{to}")), word));
    }
}

fn holds(file: &std::path::Path, word: &str) -> bool {
    std::fs::read(file).unwrap().windows(word.len()).any(|w| w == word.as_bytes())
}

#[test]
fn an_update_makes_the_database_again_and_leaves_nothing_of_the_old_one() {
    let word = "pretend-word";
    type Cut = fn(&std::path::Path);
    // The first start may be cut short anywhere. The next one ends the job.
    let cuts: [(&str, Cut); 5] = [
        ("not at all", |_| {}),
        ("after the first file", |h| std::fs::remove_file(h.join("lala.db-wal")).unwrap()),
        ("before the new one", |h| ["lala.db-wal", "lala.db"].iter().for_each(|f| std::fs::remove_file(h.join(f)).unwrap())),
        ("before the new one is filled", |h| drop(store::open_db(&h.join("lala.db")).unwrap())),
        ("before Mazu's is gone", |h| { drop(Lala::open(h).unwrap()); left_by_0_1_0(h, "mazu", "pretend-word") }),
    ];
    for (when, cut) in cuts {
        for mazu in [false, true] {
            let d = tempfile::tempdir().unwrap();
            let home = d.path();
            std::fs::create_dir_all(home.join("sessions/s")).unwrap();
            store::write_json(&home.join("sessions/s/session.json"), &store::Session { id: "s".into(), project: "p".into(), title: "T".into(), ..Default::default() }).unwrap();
            store::append(&home.join("sessions/s/chat.jsonl"), &store::Message { at: 1, who: "you".into(), text: "find the pagoda".into(), pictures: vec![] }).unwrap();
            let used = store::Used { at: store::now(), project: "p".into(), session: "s".into(), who: "Lala".into(), provider: "fake".into(), model: "fake-1".into(), plan: false, input: 700, cached: 0, output: 7, cost: 0.5 };
            store::append(&home.join("sessions/s/usage.jsonl"), &used).unwrap();
            store::append(&home.join("usage.jsonl"), &used).unwrap();
            left_by_0_1_0(home, "lala", word);
            if mazu {
                left_by_0_1_0(home, "mazu", word);
            }
            cut(home);
            for _ in 0..2 {
                let m = Lala::open(home).unwrap();
                assert_eq!(m.search("pagoda"), ["s"], "cut {when}");
                assert_eq!((&m.usage(false)["keys"][0]["tokens"], &m.usage(false)["total"]), (&json!(1414), &json!(1.0)), "cut {when}");
                for f in std::fs::read_dir(home).unwrap().map(|f| f.unwrap().path()).filter(|f| f.is_file() && !f.ends_with("mazu.lock")) {
                    assert!(!holds(&f, word), "cut {when}: {}", f.display());
                }
            }
            for f in ["lala.damaged", "mazu.db", "mazu.db-wal", "mazu.damaged"] {
                assert!(!home.join(f).exists(), "cut {when}: {f}");
            }
        }
    }
}

#[test]
fn a_database_that_is_in_use_is_never_opened_as_it_is() {
    let word = "pretend-word";
    let d = tempfile::tempdir().unwrap();
    let home = d.path();
    // A folder in the place of a file can't be removed like one, on every system.
    let hold = |f: &str| { let _ = std::fs::remove_file(home.join(f)); std::fs::create_dir(home.join(f)).unwrap() };
    let let_go = |f: &str| std::fs::remove_dir(home.join(f)).unwrap();
    for f in ["lala.db", "lala.db-wal"] {
        left_by_0_1_0(home, "lala", word);
        hold(f);
        let e = Lala::open(home).err().unwrap();
        assert!(e.contains(&home.join(f).display().to_string()) && e.contains("another program is using it"), "{e}");
        // Held for a moment only: the start waits for it.
        std::thread::scope(|s| {
            s.spawn(|| { std::thread::sleep(std::time::Duration::from_millis(300)); let_go(f) });
            drop(Lala::open(home).unwrap());
        });
        assert!(!holds(&home.join("lala.db"), word) && !home.join("lala.damaged").exists());
    }
    // An old copy that is held doesn't stop anyone, and goes at a later start.
    let old = ["lala.damaged", "mazu.damaged", "mazu.db-wal"];
    old.iter().for_each(|f| hold(f));
    drop(Lala::open(home).unwrap());
    old.iter().for_each(|f| let_go(f));
    old.iter().for_each(|f| std::fs::write(home.join(f), word).unwrap());
    drop(Lala::open(home).unwrap());
    old.iter().for_each(|f| assert!(!home.join(f).exists(), "{f}"));
}

#[test]
fn search_goes_on_filling_where_it_stopped() {
    let d = tempfile::tempdir().unwrap();
    let home = d.path();
    for s in ["old", "new"] {
        std::fs::create_dir_all(home.join("sessions").join(s)).unwrap();
        store::write_json(&home.join("sessions").join(s).join("session.json"), &store::Session { id: s.into(), title: "T".into(), updated: (s == "new").into(), ..Default::default() }).unwrap();
        store::append(&home.join("sessions").join(s).join("chat.jsonl"), &store::Message { at: 1, who: "you".into(), text: "find the pagoda".into(), pictures: vec![] }).unwrap();
    }
    // A start that is stopped after the newest chat.
    let (c, _) = store::open_db(&home.join("lala.db")).unwrap();
    store::fill_later(&c, "old", 0);
    store::fill_later(&c, "new", 1);
    c.execute_batch("COMMIT").unwrap();
    assert!(store::fill_next(&c, &home.join("sessions")));
    let known: String = c.query_row("SELECT group_concat(session) FROM chat", [], |r| r.get(0)).unwrap();
    assert_eq!(known, "new");
    drop(c);
    let mut found = Lala::open(home).unwrap().search("pagoda");
    found.sort();
    assert_eq!(found, ["new", "old"]);
}
