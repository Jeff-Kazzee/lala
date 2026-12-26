//! What the right-hand pane shows: the session's notes and evidence, and the project's files.
use crate::{Lala, store, tools};
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const BIG: u64 = 1_000_000;
const PICTURE: usize = 8_000_000;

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
    /// A picture, as a data URL.
    pub image: Option<String>,
}

/// The kinds of picture both models and the window understand, by what the file starts with.
fn picture(b: &[u8]) -> Option<(&'static str, &'static str)> {
    match b {
        [0x89, b'P', b'N', b'G', ..] => Some(("image/png", "png")),
        [0xff, 0xd8, 0xff, ..] => Some(("image/jpeg", "jpg")),
        [b'G', b'I', b'F', b'8', ..] => Some(("image/gif", "gif")),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some(("image/webp", "webp")),
        _ => None,
    }
}

/// Save pictures from the window in the session folder. Returns their paths inside it.
pub fn keep_pictures(dir: &Path, urls: &[String]) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for u in urls {
        let body = u.split_once(";base64,").ok_or("Lala can't read that picture.")?.1;
        let b = B64.decode(body).map_err(|_| "Lala can't read that picture.")?;
        let (_, end) = picture(&b).ok_or("Use a PNG, JPEG, GIF or WebP picture.")?;
        if b.len() > PICTURE {
            return Err("That picture is over 8 MB.".into());
        }
        let name = format!("pictures/{}.{end}", store::new_id());
        std::fs::create_dir_all(dir.join("pictures")).and_then(|()| std::fs::write(dir.join(&name), b)).map_err(|e| e.to_string())?;
        out.push(name);
    }
    Ok(out)
}

/// Pictures the way Pi wants them.
pub fn read_pictures(dir: &Path, names: &[String]) -> Vec<Value> {
    names.iter().filter_map(|n| {
        let b = std::fs::read(dir.join(n)).ok()?;
        Some(json!({"type": "image", "data": B64.encode(&b), "mimeType": picture(&b)?.0}))
    }).collect()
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
    let _ = crate::work::look(dir, |git| {
        for args in [&["status", "--porcelain", "-uall", "--ignore-submodules=none"][..], &["diff", "HEAD", "--ignore-submodules=none"], &["rev-parse", "HEAD"]] {
            h.update(git(args).unwrap_or_default());
        }
        Ok(())
    });
    for f in tools::git(dir, &["ls-files", "--others", "--exclude-standard"]).unwrap_or_default().lines() {
        h.update(std::fs::read(dir.join(f)).unwrap_or_default());
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn hash(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|b| format!("{b:02x}")).collect()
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

/// The notes in a session folder: goal, decisions, evidence and whatever else the lead wrote.
pub(crate) fn notes(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    walk(dir, dir, 1, &|p| p.ends_with(".md") && !p.starts_with("agents/"), &mut out);
    out
}

impl Lala {
    pub fn files(&self, id: &str) -> Result<Listing, String> {
        let s = self.session(id)?;
        let place = self.place(&s)?;
        let mut notes = notes(&self.dir(id));
        let rank = |p: &str| match p { "goal.md" => 0, "decisions.md" => 1, _ if p.starts_with("evidence/") => 3, _ => 2 };
        notes.sort_by(|a, b| (rank(a), a).cmp(&(rank(b), b)));
        let mut changed: Vec<String> = Vec::new();
        if let Some(b) = s.base.as_ref().filter(|_| self.own(id).is_dir()) {
            // -z keeps names with spaces and accents as they are.
            crate::work::look(&place, |git| {
                for args in [&["diff", "--name-only", "--ignore-submodules=none", "-z", b][..], &["ls-files", "--others", "--exclude-standard", "-z"]] {
                    changed.extend(git(args)?.split('\0').filter(|l| !l.is_empty()).map(String::from));
                }
                Ok(())
            })?;
            changed.sort();
            changed.dedup();
        }
        Ok(Listing { notes, changed, folder: plain(&place) })
    }

    /// Find project files by name.
    pub fn find_files(&self, id: &str, words: &str) -> Result<Vec<String>, String> {
        // Before a session starts there is only the project to look in.
        let place = match self.session(id) {
            Ok(s) => self.place(&s)?,
            Err(_) => PathBuf::from(self.project(id)?.path),
        };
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
        let say = |t: &str| Ok(Shown { text: String::new(), note: Some(t.into()), diff: diff.clone(), image: None });
        let full = match inside(&root, path) {
            Ok(f) => f,
            Err(_) if diff.is_some() && !root.join(path).exists() => return say("This file was deleted."),
            Err(e) => return Err(e),
        };
        let size = full.metadata().map_err(|e| e.to_string())?.len();
        if size <= PICTURE as u64 {
            let mut head = [0; 12];
            let _ = std::fs::File::open(&full).and_then(|mut f| std::io::Read::read(&mut f, &mut head));
            if let Some((kind, _)) = picture(&head) {
                let b = std::fs::read(&full).map_err(|e| e.to_string())?;
                return Ok(Shown { text: String::new(), note: None, diff: None, image: Some(format!("data:{kind};base64,{}", B64.encode(b))) });
            }
        }
        if size > BIG {
            return say("This file is too big to show here.");
        }
        match String::from_utf8(std::fs::read(&full).map_err(|e| e.to_string())?) {
            Ok(text) if !text.contains('\0') => Ok(Shown { text, note: None, diff, image: None }),
            _ => say("This isn't a text file."),
        }
    }

    /// Save a text file the user edited. `was` is what they started from, so an agent's change in between isn't lost.
    pub fn save(&self, id: &str, note: bool, path: &str, was: &str, text: &str) -> Result<(), String> {
        let s = self.session(id)?;
        let full = inside(&if note { self.dir(id) } else { self.place(&s)? }, path)?;
        if std::fs::read_to_string(&full).map_err(|e| e.to_string())? != was {
            return Err("The file changed while you were editing. Copy your text, open the file again and put it in.".into());
        }
        std::fs::write(&full, text).map_err(|e| format!("Couldn't save {path}: {e}"))?;
        self.changed(id);
        Ok(())
    }
}

/// The real file behind a path that must stay inside `root`, even through a link.
fn inside(root: &Path, path: &str) -> Result<PathBuf, String> {
    let real = root.canonicalize().map_err(|e| e.to_string())?;
    let full = real.join(path).canonicalize().map_err(|_| format!("{path} is not there any more."))?;
    if !full.starts_with(&real) || !full.is_file() {
        return Err("That file is outside this project.".into());
    }
    Ok(full)
}
