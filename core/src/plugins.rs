//! Approved plugins. Mazu turns off Pi's own plugin discovery and loads only what is listed here, and only
//! while its files are byte for byte what was approved.
use crate::store;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Approved {
    hash: String,
    at: u64,
    on: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct Plugin {
    pub name: String,
    pub about: String,
    /// "new", "approved" or "changed"
    pub state: &'static str,
    pub on: bool,
    pub at: u64,
}

fn list_file(dir: &Path) -> PathBuf {
    dir.join("approved.json")
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for e in std::fs::read_dir(dir)? {
        let e = e?;
        let t = e.file_type()?;
        // A link could point anywhere and change without the plugin changing.
        if t.is_symlink() {
            return Err(std::io::Error::other("links are not allowed in a plugin"));
        }
        if t.is_dir() { files(&e.path(), out)? } else { out.push(e.path()) }
    }
    Ok(())
}

fn hash(dir: &Path) -> Option<String> {
    let mut all = Vec::new();
    files(dir, &mut all).ok()?;
    all.sort();
    let mut h = Sha256::new();
    for f in all {
        let name = f.strip_prefix(dir).ok()?.to_string_lossy().replace('\\', "/");
        let body = std::fs::read(&f).ok()?;
        h.update((name.len() as u64).to_le_bytes());
        h.update(name.as_bytes());
        h.update((body.len() as u64).to_le_bytes());
        h.update(&body);
    }
    Some(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

fn entry(dir: &Path) -> Option<PathBuf> {
    ["index.ts", "index.js"].iter().map(|f| dir.join(f)).find(|p| p.is_file())
}

pub fn list(dir: &Path) -> Vec<Plugin> {
    let ok: BTreeMap<String, Approved> = store::read_json(&list_file(dir)).unwrap_or_default();
    let mut v: Vec<Plugin> = std::fs::read_dir(dir).into_iter().flatten().flatten()
        .filter(|e| entry(&e.path()).is_some())
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let a = ok.get(&name);
            let same = a.is_some_and(|a| hash(&e.path()).as_deref() == Some(&a.hash));
            let about = std::fs::read_to_string(e.path().join("package.json")).ok()
                .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
                .and_then(|p| Some(p["description"].as_str()?.to_string())).unwrap_or_default();
            Some(Plugin { name, about, state: if a.is_none() { "new" } else if same { "approved" } else { "changed" }, on: same && a.is_some_and(|a| a.on), at: a.map_or(0, |a| a.at) })
        }).collect();
    v.sort_by(|a, b| a.name.cmp(&b.name));
    v
}

/// The entry files Pi may load right now.
pub fn allowed(dir: &Path) -> Vec<PathBuf> {
    list(dir).into_iter().filter(|p| p.on).filter_map(|p| entry(&dir.join(p.name))).collect()
}

pub fn approve(dir: &Path, name: &str) -> Result<(), String> {
    if !list(dir).iter().any(|p| p.name == name) {
        return Err(format!("There is no plugin called {name}."));
    }
    let hash = hash(&dir.join(name)).ok_or("Mazu can't read every file in that plugin. Links are not allowed.")?;
    let mut ok: BTreeMap<String, Approved> = store::read_json(&list_file(dir)).unwrap_or_default();
    ok.insert(name.into(), Approved { hash, at: store::now(), on: true });
    store::write_json(&list_file(dir), &ok)
}

pub fn turn(dir: &Path, name: &str, on: bool) -> Result<(), String> {
    let mut ok: BTreeMap<String, Approved> = store::read_json(&list_file(dir)).unwrap_or_default();
    ok.get_mut(name).ok_or("Approve this plugin first.")?.on = on;
    store::write_json(&list_file(dir), &ok)
}
