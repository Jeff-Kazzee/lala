use mazu_core::{Mazu, pi, plugins, store};

#[test]
fn records_split_on_lf_only() {
    let mut got = vec![];
    pi::records("{\"a\":\"x\u{2028}y\"}\r\nnot json\n{\"a\":\"z\"}".as_bytes(), |v| { got.push(v["a"].as_str().unwrap().to_string()); true });
    assert_eq!(got, ["x\u{2028}y", "z"]);
}

#[test]
fn only_approved_unchanged_plugins_load() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("hello");
    std::fs::create_dir_all(p.join("lib")).unwrap();
    std::fs::write(p.join("index.ts"), "export default () => {}").unwrap();
    std::fs::write(p.join("lib/a.ts"), "1").unwrap();
    assert_eq!(plugins::list(d.path())[0].state, "new");
    assert!(plugins::allowed(d.path()).is_empty(), "an unlisted plugin must not load");
    assert!(plugins::turn(d.path(), "hello", true).is_err());
    plugins::approve(d.path(), "hello").unwrap();
    assert_eq!(plugins::allowed(d.path()).len(), 1);
    std::fs::write(p.join("lib/a.ts"), "2").unwrap();
    assert_eq!(plugins::list(d.path())[0].state, "changed");
    assert!(plugins::allowed(d.path()).is_empty(), "a changed plugin must not load");
    plugins::approve(d.path(), "hello").unwrap();
    plugins::turn(d.path(), "hello", false).unwrap();
    assert!(plugins::allowed(d.path()).is_empty(), "a plugin turned off must not load");
    assert!(plugins::approve(d.path(), "../hello").is_err());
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
    let home = d.path().join("mazu");
    std::fs::create_dir_all(home.join("sessions/s")).unwrap();
    let m = Mazu::open(&home).unwrap();
    let p = m.add_project(&repo).unwrap();
    drop(m);
    let s = store::Session { id: "s".into(), project: p.id, title: "T".into(), created: 0, updated: 0, settled: false, asks: vec![], run: None, base: None, pending: vec![] };
    store::write_json(&home.join("sessions/s/session.json"), &s).unwrap();
    store::append(&home.join("sessions/s/chat.jsonl"), &store::Message { at: 1, who: "you".into(), text: "find the pagoda".into() }).unwrap();
    std::fs::remove_file(home.join("mazu.db")).unwrap();
    let m = Mazu::open(&home).unwrap();
    assert_eq!(m.search("pagoda"), ["s"], "a lost database is filled again from the files");
    assert_eq!(m.read("s", false, "src/a.txt").unwrap().text, "hello");
    assert!(m.read("s", false, "pic.bin").unwrap().note.is_some());
    assert_eq!(m.find_files("s", "A.TXT").unwrap(), ["src/a.txt"]);
    for bad in ["../secret.txt", "link.txt", d.path().join("secret.txt").to_str().unwrap()] {
        assert!(m.read("s", false, bad).is_err(), "{bad} must not be readable");
    }
    assert!(m.read("s", true, "../../mazu.db").is_err());
}
