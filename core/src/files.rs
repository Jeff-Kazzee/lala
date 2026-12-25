//! What the right-hand pane shows: the session's notes and evidence, and the project's files.
use crate::{Mazu, tools};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const BIG: u64 = 1_000_000;

#[derive(Serialize)]
pub struct Listing {
    pub notes: Vec<String>,
    /// Files this session changed in its own copy.
    pub changed: Vec<String>,
    pub folder: String,
}

#[derive(Serialize)]
pub struct Shown {
    pub text: String,
    /// Set when there is no text to show, in words for the user.
    pub note: Option<String>,
    pub diff: Option<String>,
}

/// Windows adds \\?\ to full paths. People, git and Pi all do better without it.
pub fn plain(p: &Path) -> String {
    let s = p.to_string_lossy();
    match s.strip_prefix(r"\\?\UNC\") {
        Some(r) => format!(r"\\{r}"),
        None => s.strip_prefix(r"\\?\").unwrap_or(&s).to_string(),
    }
}

/// Everything git can see in a working copy, as one short string.
pub fn fingerprint(dir: &Path) -> String {
    let mut h = Sha256::new();
    for args in [&["status", "--porcelain", "-uall"][..], &["diff", "HEAD"], &["rev-parse", "HEAD"]] {
        h.update(tools::git(dir, args).unwrap_or_default());
    }
    for f in tools::git(dir, &["ls-files", "--others", "--exclude-standard"]).unwrap_or_default().lines() {
        h.update(std::fs::read(dir.join(f)).unwrap_or_default());
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn walk(root: &Path, dir: &Path, depth: u8, keep: &dyn Fn(&str) -> bool, out: &mut Vec<String>) {
    let mut all: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().collect();
    all.sort_by_key(|e| e.file_name());
    for e in all {
        let p = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        if out.len() > 5000 || name.starts_with('.') || name == "node_modules" || name == "target" {
            continue;
        }
        match e.file_type() {
            Ok(t) if t.is_dir() && depth > 0 => walk(root, &p, depth - 1, keep, out),
            Ok(t) if t.is_file() => {
                let r = p.strip_prefix(root).unwrap_or(&p).to_string_lossy().replace('\\', "/");
                if keep(&r) {
                    out.push(r);
                }
            }
            _ => {}
        }
    }
}

impl Mazu {
    pub fn files(&self, id: &str) -> Result<Listing, String> {
        let s = self.session(id)?;
        let place = self.place(&s)?;
        let mut notes = Vec::new();
        let dir = self.dir(id);
        walk(&dir, &dir, 1, &|p| p.ends_with(".md") && !p.starts_with("agents/"), &mut notes);
        let rank = |p: &str| match p { "goal.md" => 0, "decisions.md" => 1, _ if p.starts_with("evidence/") => 3, _ => 2 };
        notes.sort_by(|a, b| (rank(a), a).cmp(&(rank(b), b)));
        let mut changed: Vec<String> = Vec::new();
        if let Some(b) = s.base.as_ref().filter(|_| self.own(id).is_dir()) {
            // -z keeps names with spaces and accents as they are.
            for args in [&["diff", "--name-only", "-z", b][..], &["ls-files", "--others", "--exclude-standard", "-z"]] {
                changed.extend(tools::git(&place, args)?.split('\0').filter(|l| !l.is_empty()).map(String::from));
            }
            changed.sort();
            changed.dedup();
        }
        Ok(Listing { notes, changed, folder: plain(&place) })
    }

    /// Find project files by name.
    pub fn find_files(&self, id: &str, words: &str) -> Result<Vec<String>, String> {
        let place = self.place(&self.session(id)?)?;
        let words: Vec<String> = words.to_lowercase().split_whitespace().map(String::from).collect();
        let hit = |p: &str| { let p = p.to_lowercase(); words.iter().all(|w| p.contains(w)) };
        let mut out: Vec<String> = match tools::git(&place, &["ls-files", "--cached", "--others", "--exclude-standard", "-z"]) {
            Ok(t) => t.split('\0').filter(|p| !p.is_empty() && hit(p)).map(String::from).collect(),
            Err(_) => { let mut v = Vec::new(); walk(&place, &place, 6, &hit, &mut v); v }
        };
        out.sort_by_key(|p| (p.len(), p.clone()));
        out.truncate(40);
        Ok(out)
    }

    /// Read one file. The path can't leave the session folder or the project, not even through a link.
    pub fn read(&self, id: &str, note: bool, path: &str) -> Result<Shown, String> {
        let s = self.session(id)?;
        let root = if note { self.dir(id) } else { self.place(&s)? };
        let diff = s.base.as_ref().filter(|_| !note && self.own(id).is_dir()).and_then(|b| tools::git(&root, &["diff", b, "--", path]).ok()).filter(|d| !d.is_empty());
        let say = |t: &str| Ok(Shown { text: String::new(), note: Some(t.into()), diff: diff.clone() });
        let real = root.canonicalize().map_err(|e| e.to_string())?;
        let full: PathBuf = match real.join(path).canonicalize() {
            Ok(f) => f,
            Err(_) if diff.is_some() => return say("This file was deleted."),
            Err(_) => return Err(format!("{path} is not there any more.")),
        };
        if !full.starts_with(&real) || !full.is_file() {
            return Err("That file is outside this project.".into());
        }
        if full.metadata().map_err(|e| e.to_string())?.len() > BIG {
            return say("This file is too big to show here.");
        }
        match String::from_utf8(std::fs::read(&full).map_err(|e| e.to_string())?) {
            Ok(text) if !text.contains('\0') => Ok(Shown { text, note: None, diff }),
            _ => say("This isn't a text file."),
        }
    }
}
