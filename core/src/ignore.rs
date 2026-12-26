//! Git versions .gitignore, but not the repository's private exclusions, global exclusions or
//! unsaved rules. Keep the views Lala has actually seen, separately, so that a later negation
//! cannot undo a previous warning. Never copy ignored file contents into a session record.
use crate::{Lala, files, hold, store, store::Session, tools};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

pub(crate) const RULES: &str = ":(top,glob)**/.gitignore";
const RECORD: &str = "ignore-rules.json";

#[derive(Default, Deserialize, Serialize, Eq, PartialEq, Ord, PartialOrd)]
struct Rules {
    global: String,
    private: String,
    insensitive: bool,
    files: BTreeMap<String, String>,
}

#[derive(Default, Deserialize, Serialize)]
pub(crate) struct History {
    views: BTreeSet<Rules>,
    paths: BTreeSet<String>,
}

/// Missing is normal. Unreadable is not.
fn read(path: &Path) -> Result<String, String> {
    if path.as_os_str().is_empty() {
        return Ok(String::new());
    }
    match fs::read_to_string(path) {
        Ok(t) => Ok(t),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(String::new()),
        Err(_) => Err("Lala couldn't read the ignore rules.".into()),
    }
}

fn global(dir: &Path) -> Result<PathBuf, String> {
    match tools::git_fed(dir, &["config", "-z", "--path", "--get", "core.excludesFile"], &[], String::new()) {
        Ok(p) if p == "\0" => Ok(PathBuf::new()),
        Ok(p) => Ok(dir.join(p.trim_end_matches('\0'))),
        Err((Some(1), _)) => Ok(std::env::var_os("XDG_CONFIG_HOME").filter(|d| !d.is_empty())
            .map_or_else(|| tools::user_home().join(".config"), PathBuf::from).join("git/ignore")),
        Err((_, e)) => Err(e),
    }
}

impl Rules {
    fn capture(dir: &Path) -> Result<Self, String> {
        let path = tools::git(dir, &["rev-parse", "--path-format=absolute", "--git-path", "info/exclude"])?;
        let insensitive = match tools::git_fed(dir, &["config", "--bool", "--get", "core.ignoreCase"], &[], String::new()) {
            Ok(v) => v.trim() == "true",
            Err((Some(1), _)) => false,
            Err((_, e)) => return Err(e),
        };
        let mut rules = Self { global: read(&global(dir)?)?, private: read(Path::new(&path))?, insensitive, ..Default::default() };
        // Even an untracked .gitignore that Git itself ignores can supply rules.
        let paths = tools::git_fed(dir, &["ls-files", "-c", "-o", "--exclude-standard", "--exclude=!.gitignore", "-z", "--", RULES], &[], String::new()).map_err(|e| e.1)?;
        for name in paths.split_terminator('\0') {
            let p = dir.join(name);
            match p.symlink_metadata() {
                Ok(m) if m.is_file() => { rules.files.insert(name.to_string(), read(&p)?); }
                Ok(_) => {} // Git doesn't follow a .gitignore symlink.
                Err(e) if e.kind() == ErrorKind::NotFound => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        Ok(rules)
    }

    /// The room is private to a single check. A fresh Git directory keeps today's info/exclude
    /// out of an older view. Git still handles precedence, negation, anchoring and nested rules.
    fn write(&self, room: &Path, place: &Path) -> std::io::Result<()> {
        fs::write(room.join("global"), &self.global)?;
        fs::write(room.join("match.git/info/exclude"), &self.private)?;
        for (name, contents) in &self.files {
            let p = Path::new(name);
            if !p.components().all(|c| matches!(c, Component::Normal(_))) || p.file_name().is_none_or(|n| n != ".gitignore") {
                return Err(ErrorKind::InvalidData.into());
            }
            let p = place.join(p);
            fs::create_dir_all(p.parent().ok_or(ErrorKind::InvalidData)?)?;
            fs::write(p, contents)?;
        }
        Ok(())
    }
}

impl History {
    fn load(dir: &Path, required: bool) -> Result<Self, String> {
        match fs::read(dir.join(RECORD)) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| "The saved ignore rules are damaged.".into()),
            Err(e) if !required && e.kind() == ErrorKind::NotFound => {
                // An older Lala kept the names of files it saw before the last crew started.
                let mut old = Self::default();
                old.paths.extend(read(&dir.join("ignored"))?.split('\0').filter(|p| !p.is_empty()).map(str::to_string));
                Ok(old)
            }
            Err(_) => Err("Lala couldn't open the saved ignore rules.".into()),
        }
    }

    pub(crate) fn contains(&self, path: &str) -> bool {
        self.paths.contains(path) || path.match_indices('/').any(|(i, _)| self.paths.contains(&path[..=i]))
    }

    pub(crate) fn replay(&self, room: &Path, place: &Path, mut check: impl FnMut(&[(&str, &str)]) -> Result<(), String>) -> Result<(), String> {
        tools::git(room, &["init", "-q", "--bare", "--template=", "match.git"])?;
        fs::create_dir_all(room.join("match.git/info")).map_err(|e| e.to_string())?;
        let (dir, to, global) = (files::plain(&room.join("match.git")), files::plain(place), files::plain(&room.join("global")));
        for r in &self.views {
            let env = [("GIT_DIR", dir.as_str()), ("GIT_WORK_TREE", to.as_str()), ("GIT_CONFIG_COUNT", "3"),
                ("GIT_CONFIG_KEY_0", "core.excludesFile"), ("GIT_CONFIG_VALUE_0", global.as_str()),
                ("GIT_CONFIG_KEY_1", "core.longpaths"), ("GIT_CONFIG_VALUE_1", "true"),
                ("GIT_CONFIG_KEY_2", "core.ignoreCase"), ("GIT_CONFIG_VALUE_2", if r.insensitive { "true" } else { "false" })];
            fs::remove_dir_all(place).and_then(|()| fs::create_dir(place)).and_then(|()| r.write(room, place)).map_err(|e| e.to_string())?;
            check(&env)?;
        }
        Ok(())
    }
}

impl Lala {
    /// Capture rules even for a dirty copy and before there is a matching path. Only local
    /// session metadata is updated. A refusal never erases this evidence or records consent.
    pub(crate) fn remember_rules(&self, s: &Session, before: bool) -> Result<History, String> {
        let (dir, own) = (self.dir(&s.id), self.own(&s.id));
        let project = self.project(&s.project)?;
        let views = [Rules::capture(&own)?, Rules::capture(Path::new(&project.path))?];
        let names = if before { crate::ignored(&own)? } else { String::new() };
        let _one = hold(&self.guard);
        let mut history = History::load(&dir, s.has_rules)?;
        let size = (history.views.len(), history.paths.len());
        history.views.extend(views);
        history.paths.extend(names.split('\0').filter(|p| !p.is_empty()).map(str::to_string));
        if size != (history.views.len(), history.paths.len()) {
            store::write_json(&dir.join(RECORD), &history)?;
        }
        drop(_one);
        if !s.has_rules {
            self.edit(&s.id, |s| s.has_rules = true)?;
        }
        Ok(history)
    }

    /// A positive match survives even when it came from a temporary combination of rules.
    /// Only paths still present in the inspected history count on the next check.
    pub(crate) fn remember_hits(&self, id: &str, hits: &HashSet<String>) -> Result<(), String> {
        if !hits.is_empty() {
            let _one = hold(&self.guard);
            let dir = self.dir(id);
            let mut history = History::load(&dir, true)?;
            let n = history.paths.len();
            history.paths.extend(hits.iter().cloned());
            if history.paths.len() != n {
                store::write_json(&dir.join(RECORD), &history)?;
            }
        }
        Ok(())
    }
}
