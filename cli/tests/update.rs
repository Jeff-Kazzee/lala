//! An update from the real version 0.1.0. dev/test-update runs the first half with that version and the second with this one.
use lala_core::Lala;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

#[allow(unused_imports)] // each half needs a part of it
mod world;
use world::{until, world};

const WORD: &str = "pretend-word";

fn note() -> PathBuf {
    std::env::temp_dir().join("left.json")
}

fn holds(file: &Path) -> bool {
    std::fs::read(file).is_ok_and(|b| b.windows(WORD.len()).any(|w| w == WORD.as_bytes()))
}

/// What has to be the same afterwards. The order search gives them in may change.
fn known(m: &Lala) -> Value {
    let found = |word| {
        let mut ids = m.search(word);
        ids.sort();
        ids
    };
    json!([found("pagoda"), found("remember"), m.usage(false)["keys"], m.usage(false)["total"]])
}

#[test]
#[ignore = "dev/test-update runs it with version 0.1.0"]
fn leave_a_folder_behind() {
    let w = world();
    let m = w.open();
    let p = m.add_project(&w.repo).unwrap().id;
    for text in ["count the pagoda clocks", "count the boats"] {
        let id = m.new_session(&p, text).unwrap();
        until(&m, &id, "the lead to answer", |m| !m.busy());
    }
    m.add_mcp("web", &format!("http://127.0.0.1:1/mcp?api_key={WORD}"), &[format!("Authorization={WORD}")]).unwrap();
    m.add_mcp("own", &format!("node server.js --token {WORD}"), &[format!("API_KEY={WORD}")]).unwrap();
    m.look(None, true).unwrap();
    m.look(Some(&p), true).unwrap();
    drop(m);
    // Version 0.1.0 puts a damaged database aside.
    let db = w.home.join("lala.db");
    let mut bytes = std::fs::read(&db).unwrap();
    bytes[..16].fill(0);
    std::fs::write(&db, bytes).unwrap();
    let m = w.open();
    m.look(None, true).unwrap();
    m.look(Some(&p), true).unwrap();
    // Changing something forgets both answers, and closing writes that into the file. The last one stays in the -wal.
    m.change(None, &json!({"do": "set", "key": "retry", "value": true})).unwrap();
    drop(m);
    let m = w.open();
    m.look(Some(&p), true).unwrap();
    std::fs::write(note(), json!({"home": w.home, "project": p, "known": known(&m), "servers": std::fs::read_to_string(w.home.with_file_name("pi/mcp.json")).unwrap()}).to_string()).unwrap();
    std::process::Command::new("kill").args(["-KILL", &std::process::id().to_string()]).status().unwrap();
    std::thread::sleep(std::time::Duration::from_secs(9));
}

#[test]
#[ignore = "dev/test-update runs it after version 0.1.0 was here"]
fn open_that_folder() {
    let left: Value = serde_json::from_str(&std::fs::read_to_string(note()).unwrap()).unwrap();
    let home = PathBuf::from(left["home"].as_str().unwrap());
    for f in ["lala.db", "lala.db-wal", "lala.damaged"] {
        assert!(holds(&home.join(f)), "{f} holds nothing, so this proves nothing");
    }
    let m = Lala::open(&home).unwrap();
    assert_eq!(known(&m), left["known"]);
    let v = m.look(Some(left["project"].as_str().unwrap()), false).unwrap();
    assert!(v["mcp"].to_string().contains(WORD), "Setup shows them once Pi has answered");
    assert!(!m.look(Some(left["project"].as_str().unwrap()), false).unwrap()["mcp"].to_string().contains(WORD));
    assert_eq!(std::fs::read_to_string(home.with_file_name("pi/mcp.json")).unwrap(), left["servers"]);
    let mut dirs = vec![home];
    while let Some(d) = dirs.pop() {
        for f in std::fs::read_dir(d).unwrap().map(|f| f.unwrap().path()) {
            if f.is_dir() { dirs.push(f) } else { assert!(!holds(&f), "{}", f.display()) }
        }
    }
}
