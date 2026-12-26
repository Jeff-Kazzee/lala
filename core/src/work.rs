//! What the user can do to a session besides talking in it: go back, branch off, tidy its memory, look at the
//! changes and save or share them. Nothing here runs because an agent asked for it.
use crate::store::{Ask, Kind, Mark, Message, Phase, Session, Used, new_id, now};
use crate::{Active, Lane, Lala, files, hold, ignore, pi, store, tools};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

#[derive(Serialize)]
pub struct Changes {
    pub branch: String,
    /// The branch the user's own folder is on.
    pub into: String,
    pub files: Vec<Change>,
    /// Commits on the session's branch that the project doesn't have yet.
    pub ahead: usize,
    /// Changes that aren't committed.
    pub loose: usize,
    pub remote: bool,
    pub pushed: bool,
    pub diff: String,
}

/// The confirmation dialog receives names only. Its exact destination and
/// inspected objects stay in memory, separate from local acceptance and rules.
#[derive(Serialize)]
pub struct Share {
    pub ticket: String,
    pub branch: String,
    pub warning: String,
}

#[derive(PartialEq, Eq)]
pub(crate) struct PendingShare {
    pr: bool,
    branch: String,
    push: crate::push::Push,
    files: Vec<String>,
}

#[derive(Serialize)]
pub struct Change {
    pub path: String,
    pub added: u32,
    pub removed: u32,
}

/// The branch a session's work is on: `lala/<id>`. A session that got its branch when this app was called Mazu keeps
/// `mazu/<id>`, because the user may have pushed or merged it. Git itself says which it is, so an old Mazu that
/// opens the same folder in between can't confuse it. `dir` is the project or the session's copy of it.
pub(crate) fn branch(dir: &Path, id: &str) -> String {
    let both = [format!("refs/heads/lala/{id}"), format!("refs/heads/mazu/{id}")];
    let is = tools::git(dir, &["for-each-ref", "--format=%(refname)", &both[0], &both[1]]).unwrap_or_default();
    both.iter().find(|b| is.lines().any(|l| l == *b)).unwrap_or(&both[0])["refs/heads/".len()..].to_string()
}

/// The commit a copy of a project can begin at. None is one of the two cases where agents work in the folder itself: it isn't
/// in git, or it has no commit yet. Anything else git can't answer is an error. What git says is in the user's language, so only
/// whether it worked counts here.
pub(crate) fn beginning(dir: &Path) -> Result<Option<String>, String> {
    let git = |a: &[&str]| tools::git(dir, a);
    if !dir.is_dir() {
        return Err(format!("There is no folder at {}", files::plain(dir)));
    }
    if let Ok(at) = git(&["rev-parse", "--verify", "HEAD"]) {
        return Ok(Some(at));
    }
    // Look for git's folder and not at the error: git says the same about none and about one it can't use. It can be a file, or
    // belong to a bigger project around this one.
    let gone = |p: &Path| p.symlink_metadata().is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound);
    let empty = |p: &Path| std::fs::read_dir(p).is_ok_and(|mut d| d.next().is_none());
    if gone(&dir.join(".git")) && dir.ancestors().skip(1).map(|d| d.join(".git")).all(|g| gone(&g) || empty(&g)) {
        return Ok(None);
    }
    let why = match git(&["symbolic-ref", "-q", "HEAD"]) {
        // A branch that had commits has a history. Then they are lost, and not just missing yet.
        Ok(branch) if git(&["reflog", "exists", &branch]).is_err() => return Ok(None),
        Ok(branch) => format!("the commits of {} are gone", branch.trim_start_matches("refs/heads/")),
        Err(_) => git(&["log", "-1"]).err().unwrap_or_else(|| "it can't find the last commit".into()),
    };
    Err(format!("Git says: {}", why.trim_start_matches("fatal: ").trim_end_matches('.')))
}

/// Look after a copy that was cut short, so the next try makes a whole one. `mark` is a file that is there while a copy is
/// being made, with the commit in it if the copy gets a new branch. Gives that commit back if the copy is whole after all: git
/// keeps one locked until all files are in it.
pub(crate) fn sweep(project: &Path, own: &Path, branch: &str, mark: &Path) -> Option<String> {
    let made = std::fs::read_to_string(mark).ok()?;
    let whole = std::fs::read_to_string(own.join(".git")).is_ok_and(|t| t.strip_prefix("gitdir: ").map(|d| own.join(d.trim_end())).is_some_and(|d| d.is_dir() && !d.join("locked").exists()));
    if !whole {
        let _ = std::fs::remove_dir_all(own);
        let _ = tools::git(project, &["worktree", "remove", "-f", "-f", &files::plain(own)]);
        if !made.is_empty() {
            let _ = tools::git(project, &["update-ref", "-d", &format!("refs/heads/{branch}"), &made]);
        }
    }
    // While git can't read the project, the rest has to wait for the next try.
    if whole || beginning(project).is_ok() {
        let _ = std::fs::remove_file(mark);
    }
    Some(made).filter(|m| whole && !m.is_empty())
}

/// Files git ignores that the user said may stay in a session's work. Agents may not write a .json in there, see lala.ts.
const STAY: &str = "ignored.json";

type Git<'a> = &'a dyn Fn(&[&str]) -> Result<String, String>;

/// Git can be told not to look at a file any more, and then says nothing of a change in it. Make it look again.
/// One that isn't on disk was left out on purpose.
fn unhide(dir: &Path, env: &[(&str, &str)]) -> Result<(), String> {
    let git = |a: &[&str], input| tools::git_bytes(dir, a, env, input).map_err(|e| e.1);
    let all = git(&["ls-files", "-v", "-z"], vec![])?;
    for (tags, flag) in [(b"Ss", "--no-skip-worktree"), (b"hs", "--no-assume-unchanged")] {
        let mut odd = vec![];
        for entry in tools::records(&all)? {
            let [tag, b' ', p @ ..] = entry else { return Err("Git didn't identify a tracked file.".into()) };
            if tags.contains(tag) && dir.join(ignore::path(p).map_err(|e| e.to_string())?).symlink_metadata().is_ok() {
                odd.extend_from_slice(p);
                odd.push(0);
            }
        }
        if !odd.is_empty() {
            git(&["update-index", flag, "-z", "--stdin"], odd)?;
        }
    }
    Ok(())
}

/// Look at a working copy with an index that hides nothing, without touching the copy or its own index.
pub(crate) fn look<T>(dir: &Path, f: impl FnOnce(Git) -> Result<T, String>) -> Result<T, String> {
    with_index(dir, |git, _| f(git))
}

fn with_index<T>(dir: &Path, f: impl FnOnce(Git, &str) -> Result<T, String>) -> Result<T, String> {
    let at = |name: &str| tools::git(dir, &["rev-parse", "--path-format=absolute", "--git-path", name]);
    let (index, real) = (at(&format!("lala-index-{}", new_id()))?, at("index")?);
    match std::fs::copy(real, &index) {
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("Couldn't inspect the Git index: {e}")),
    }
    let env = [("GIT_INDEX_FILE", index.as_str()), ("GIT_NO_REPLACE_OBJECTS", "1")];
    let git = |args: &[&str]| tools::git_with(dir, args, &env);
    let done = unhide(dir, &env).and_then(|()| f(&git, &index));
    let _ = std::fs::remove_file(&index);
    done
}

/// Save everything in a working copy as a commit that no branch points to.
fn snapshot(dir: &Path) -> Result<String, String> {
    look(dir, |git| {
        git(&["add", "-A"])?;
        let tree = git(&["write-tree"])?;
        git(&["-c", "user.name=Lala", "-c", "user.email=lala@localhost", "commit-tree", &tree, "-p", "HEAD", "-m", "Lala's copy of the files"])
    })
}

/// How many files in a copy a commit would take in.
pub(crate) fn loose(dir: &Path) -> Result<usize, String> {
    look(dir, |git| Ok(git(&["status", "--porcelain", "--ignore-submodules=none"])?.lines().count()))
}

/// How many files would go with a copy: the same, and each file git ignores, such as an .env. A folder it ignores as a
/// whole, such as node_modules, can be made again.
fn unsaved(dir: &Path) -> Result<usize, String> {
    Ok(loose(dir)? + crate::ignored(dir)?.iter().filter(|p| !p.ends_with(b"/")).count())
}

/// How many commits a copy stands on that its session's own branch doesn't have.
fn astray(dir: &Path, id: &str) -> Result<usize, String> {
    tools::git(dir, &["rev-list", "--count", "HEAD", "--not", &format!("refs/heads/{}", branch(dir, id))])?.parse().map_err(|_| "Git gave no number.".into())
}

/// Enumerate the complete union of the inspected tips, never a set inferred from words in
/// a shell command. Only the recorded session base is exempt. Tracking refs are just local files.
fn unhidden(own: &Path, base: &str, tips: &[String], history: &ignore::History) -> Result<(Vec<String>, HashSet<String>), String> {
    const REAL: (&str, &str) = ("GIT_NO_REPLACE_OBJECTS", "1");
    if tips.is_empty() {
        return Ok(Default::default());
    }
    if !oid(base) || tips.iter().any(|t| !oid(t)) {
        return Err("Git didn't identify all the commits.".into());
    }
    let grafts = tools::git(own, &["rev-parse", "--path-format=absolute", "--git-path", "info/grafts"])?;
    if Path::new(&grafts).try_exists().map_err(|e| e.to_string())? {
        return Err("This repository has a graft file. Lala needs the original commit history.".into());
    }
    let input = format!("{}\n^{base}\n", tips.join("\n"));
    let commits = tools::git_fed(own, &["rev-list", "--stdin"], &[REAL], input).map_err(|e| e.1)?;
    if commits.is_empty() {
        return Ok(Default::default());
    }
    if tools::git(own, &["rev-parse", "--is-shallow-repository"])? == "true" {
        let file = tools::git(own, &["rev-parse", "--path-format=absolute", "--git-path", "shallow"])?;
        let missing = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
        let ends: HashSet<_> = missing.lines().collect();
        if commits.lines().any(|c| ends.contains(c)) {
            return Err("Git has only part of this history. Get the missing history and try again.".into());
        }
    }
    // Compare every merge with each parent. A later deletion doesn't remove an earlier blob.
    let mut missing: HashSet<_> = commits.lines().map(str::to_string).collect();
    let all = tools::git_bytes(own, &["diff-tree", "--always", "--stdin", "-m", "-r", "--root", "--raw", "-z", "--no-abbrev", "--no-renames", "--ignore-submodules=none"], &[REAL], commits.into_bytes()).map_err(|e| e.1)?;
    let (mut states, mut at, mut found) = (vec![base], "", BTreeSet::new());
    let mut words = tools::records(&all)?;
    let bad = "Git didn't return the full list of changes.";
    while let Some(w) = words.next() {
        let w = std::str::from_utf8(w).map_err(|_| bad)?;
        if oid(w) {
            missing.remove(w);
            at = w;
            continue;
        }
        let fields: Vec<_> = w.strip_prefix(':').ok_or(bad)?.split(' ').collect();
        let [_, _, _, blob, how] = fields[..] else { return Err(bad.into()) };
        let path = words.next().ok_or(bad)?;
        if path.is_empty() || at.is_empty() || !oid(blob) {
            return Err(bad.into());
        }
        if (path == b".gitignore" || path.ends_with(b"/.gitignore")) && !states.contains(&at) {
            states.push(at);
        }
        if how != "D" {
            found.insert((path, blob));
        }
    }
    if !missing.is_empty() {
        return Err(bad.into());
    }
    if found.is_empty() {
        return Ok(Default::default());
    }
    let dir = tools::git(own, &["rev-parse", "--path-format=absolute", "--git-dir"])?;
    let room = Path::new(&dir).join(format!("lala-rules-{}", new_id()));
    let done = ignored_by_any(history, &room, &dir, &states, REAL, &mut found);
    let _ = std::fs::remove_dir_all(&room);
    let hits = done?;
    let entries = found.into_iter().filter(|(p, _)| hits.contains(*p) || history.contains(p)).map(|(p, blob)| format!("{blob} {}", ignore::key(p))).collect();
    Ok((entries, hits.iter().map(|p| ignore::key(p).into_owned()).collect()))
}

pub(crate) fn oid(s: &str) -> bool {
    matches!(s.len(), 40 | 64) && s.bytes().all(|c| c.is_ascii_hexdigit())
}

/// Apply every distinct committed and saved view of the rules. The first state is the
/// original base. Its tracked paths stay ordinary project files.
fn ignored_by_any(history: &ignore::History, room: &Path, git_dir: &str, states: &[&str], real: (&str, &str), found: &mut BTreeSet<(&[u8], &str)>) -> Result<HashSet<Vec<u8>>, String> {
    use ignore::RULES;
    let (place, index) = (room.join("rules"), files::plain(&room.join("index")));
    let to = files::plain(&place);
    // Windows needs to be told that a path may be long, and this folder is a few names deeper than the copy.
    let long = [("GIT_CONFIG_COUNT", "1"), ("GIT_CONFIG_KEY_0", "core.longpaths"), ("GIT_CONFIG_VALUE_0", "true")];
    let env = [&[real, ("GIT_DIR", git_dir), ("GIT_WORK_TREE", &to), ("GIT_INDEX_FILE", &index)][..], &long].concat();
    let git = |a: &[&str]| tools::git_bytes(&place, a, &env, vec![]).map_err(|e| e.1);
    let empty = || std::fs::remove_dir_all(&place).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(e) }).and_then(|()| std::fs::create_dir_all(&place)).map_err(|e| e.to_string());
    let (mut hits, mut seen) = (HashSet::new(), vec![]);
    let mut look = |found: &BTreeSet<(&[u8], &str)>, view: &[(&str, &str)]| -> Result<(), String> {
        let mut paths = Vec::new();
        for &(path, _) in found {
            if !hits.contains(path) {
                paths.extend_from_slice(b"./");
                paths.extend_from_slice(path);
                paths.push(0);
            }
        }
        if paths.is_empty() {
            return Ok(());
        }
        // Git reports both exclusions and explicit negations with -v.
        let all = match tools::git_bytes(&place, &["check-ignore", "--no-index", "-v", "-z", "--stdin"], view, paths) {
            Err((Some(1), _)) => return Ok(()),
            got => got.map_err(|e| e.1)?,
        };
        let items: Vec<_> = tools::records(&all)?.collect();
        let (matched, tail) = items.as_chunks::<4>();
        if !tail.is_empty() {
            return Err("Git didn't finish checking which files it ignores.".into());
        }
        for [_, _, rule, path] in matched {
            if !rule.starts_with(b"!") {
                hits.insert(path.strip_prefix(b"./").ok_or("Git returned an unexpected path.")?.to_vec());
            }
        }
        Ok(())
    };
    for (i, state) in states.iter().enumerate() {
        empty()?;
        git(&["read-tree", "--no-sparse-checkout", state])?;
        if i == 0 {
            let had = git(&["ls-files", "-z"])?;
            let had: HashSet<_> = tools::records(&had)?.collect();
            found.retain(|(p, _)| !had.contains(p));
        }
        let rules = git(&["ls-files", "-s", "-z", "--", RULES])?;
        if seen.contains(&rules) {
            continue;
        }
        let mut names = vec![];
        for entry in tools::records(&rules)? {
            let name = entry.splitn(2, |&b| b == b'\t').nth(1).ok_or("Git didn't identify an ignore file.")?;
            names.extend_from_slice(name);
            names.push(0);
        }
        if !names.is_empty() {
            tools::git_bytes(&place, &["checkout-index", "-f", "-z", "--stdin"], &env, names).map_err(|e| e.1)?;
        }
        look(found, &env)?;
        seen.push(rules);
    }
    history.replay(room, &place, |env| look(found, env))?;
    Ok(hits)
}

/// Use the full set for both display and consent. A folder, a clipped path, or "more"
/// cannot stand in for a file. Distinguish multiple versions without showing their contents.
pub(crate) fn warning(found: &[String], what: &str) -> String {
    if found.is_empty() {
        return String::new();
    }
    let mut paths = BTreeMap::new();
    for f in found {
        let (_, p) = f.split_once(' ').expect("a Git object and its path");
        *paths.entry(p).or_insert(0) += 1;
    }
    let mut names: Vec<_> = paths.into_iter().map(|(p, count)| {
        // Keys come from ignore::key in this check. Never conflate a raw byte
        // with the replacement character or a literal backslash in a name.
        let bytes = ignore::bytes(p).expect("an inspected Git path");
        let mut name = String::new();
        for chunk in bytes.utf8_chunks() {
            name += &chunk.valid().replace('\\', "\\\\").replace('\r', "\\r").replace('\n', "\\n").replace('\t', "\\t").replace(char::from(96), "\\x60");
            for b in chunk.invalid() {
                name += &format!("\\x{b:02x}");
            }
        }
        let p = pi::seen(&name);
        if count == 1 { format!("`{p}`") } else { format!("`{p}` ({count} versions)") }
    }).collect();
    let last = names.pop().expect("at least one file");
    let all = if names.is_empty() { last } else { format!("{} and {last}", names.join(", ")) };
    format!("Look first: {what} {all}, which Git ignores. What was in a commit once stays readable in the history, even if it was deleted later. If a password or a key is in there, say no and ask Lala to take it out of the history. ")
}

/// The tree Lala inspected and both places that can hold session commits. The temporary
/// snapshot's own id varies with the clock, so keep its tree and parent instead.
#[derive(Default, PartialEq, Eq)]
pub(crate) struct Checked {
    pub(crate) files: Vec<String>,
    // Includes versions the user already agreed to keep locally.
    has_ignored: bool,
    pub(crate) head: String,
    tree: String,
    pub(crate) tip: String,
    pub(crate) branch: String,
}

impl Checked {
    pub(crate) fn about(&self) -> Option<String> {
        (!self.files.is_empty()).then(|| files::hash(self.files.join("\0").as_bytes()))
    }

    pub(crate) fn local_warning(&self) -> String {
        let mut note = warning(&self.files, "this work holds");
        if !note.is_empty() {
            note += "Sharing this history needs a separate yes. ";
        }
        note
    }

    /// Prepare the exact tree again with Git's index lock held. Only install that index
    /// after a successful commit. A refusal, changed file or failed hook leaves staging intact.
    fn save(&self, own: &Path, message: &[&str], kept: impl FnOnce(&str)) -> Result<String, String> {
        let index = tools::git(own, &["rev-parse", "--path-format=absolute", "--git-path", "index"])?;
        let lock = format!("{index}.lock");
        std::fs::File::create_new(&lock).map_err(|e| format!("Couldn't lock the Git index: {e}"))?;
        let done = with_index(own, |git, temp| {
            if tools::git(own, &["branch", "--show-current"])? != self.branch || git(&["rev-parse", "HEAD"])? != self.head {
                return Err("The session's branch changed. Put the work on its own branch and try again.".into());
            }
            let merge = git(&["rev-parse", "--path-format=absolute", "--git-path", "MERGE_HEAD"])?;
            if Path::new(&merge).try_exists().map_err(|e| e.to_string())? {
                return Err("Finish the merge in the session's copy first.".into());
            }
            // Git's index can hold a third version, distinct from both the branch and disk.
            // Keep that tree locally, outside the commit graph and out of every checked push.
            let before = git(&["rev-parse", "HEAD^{tree}"])?;
            let staged = git(&["write-tree"])?;
            let backup = (staged != before && staged != self.tree).then(|| format!("refs/{}/staged/{staged}", self.branch));
            git(&["add", "-A"])?;
            if git(&["write-tree"])? != self.tree {
                return Err("The files changed during the check. Look again and retry.".into());
            }
            // A staged change can have been undone on disk. There is then nothing to commit.
            let commit = self.tree != before || backup.is_none();
            if commit {
                let named = git(&["config", "user.email"]).is_ok();
                let mut args = if named { vec![] } else { vec!["-c", "user.name=Lala", "-c", "user.email=lala@localhost"] };
                args.extend(["commit", "-q"]);
                args.extend_from_slice(message);
                git(&args)?;
            }
            let failed = |e| if commit { format!("The commit was made, but the previous index is still in place. {e}") } else { e };
            if let Some(name) = &backup {
                git(&["update-ref", "--no-deref", name, &staged]).map_err(failed)?;
            }
            std::fs::rename(temp, &index).map_err(|e| failed(format!("Couldn't install the new index. {e}")))?;
            if let Some(name) = backup {
                kept(&name);
            }
            let head = git(&["rev-parse", "HEAD"])?;
            if git(&["rev-parse", &format!("{head}^{{tree}}")])? != self.tree || commit && git(&["rev-parse", &format!("{head}^")])? != self.head {
                return Err("The commit was made, but it differs from the checked work. Look at it again before accepting.".into());
            }
            Ok(head)
        });
        let _ = std::fs::remove_file(lock);
        done
    }
}

fn last_entry(file: &Path) -> Option<String> {
    let v = store::read_lines::<Value>(file);
    v.iter().rev().find_map(|v| Some(v["id"].as_str()?.to_string()))
}

impl Lala {
    /// Remember where the session stands before the lead answers.
    pub(crate) fn mark(&self, s: &Session) {
        let dir = self.dir(&s.id);
        let chat = store::read_lines::<Message>(&dir.join("chat.jsonl"));
        // Woken by an ensemble, not by the user: there is nothing here to go back to.
        let Some(at) = chat.iter().rposition(|m| m.who == "you" && s.pending.first().is_some_and(|p| p.text == m.text || m.text.is_empty())) else { return };
        if store::read_lines::<Mark>(&dir.join("marks.jsonl")).last().is_some_and(|m| m.chat >= at) {
            return;
        }
        let own = self.own(&s.id);
        // Git throws away commits that nothing points to.
        let keep = |f: String| tools::git(&own, &["update-ref", &format!("refs/{}/{at}", branch(&own, &s.id)), &f]).map(|_| f);
        // Without the files there is no point to go back to: a session from there would begin without them.
        let Ok(files) = own.is_dir().then(|| snapshot(&own).and_then(keep)).transpose() else { return };
        let memory = pi::memories(&dir.join("agents"), "lead").last().and_then(|f| last_entry(f));
        let notes = files::notes(&dir).into_iter().filter_map(|p| {
            let b = std::fs::read(dir.join(&p)).ok()?;
            let name = files::hash(&b);
            let kept = dir.join("kept").join(&name);
            if !kept.exists() {
                std::fs::create_dir_all(dir.join("kept")).and_then(|()| std::fs::write(&kept, b)).ok()?;
            }
            Some((p, name))
        }).collect();
        let _ = store::append(&dir.join("marks.jsonl"), &Mark { chat: at, memory, files, run: s.run.clone(), agreed: s.agreed.clone(), notes: Some(notes) });
    }

    /// Which chat messages the user can go back to.
    pub fn marks(&self, id: &str) -> Vec<usize> {
        store::read_lines::<Mark>(&self.dir(id).join("marks.jsonl")).iter().map(|m| m.chat).collect()
    }

    /// Make a new session that carries on from this one, or from just before one of its messages. The old session
    /// stays as it is. Going back is a fork too, so nothing is ever lost by it.
    pub fn fork(&self, id: &str, at: Option<usize>) -> Result<String, String> {
        let s = self.session(id)?;
        if hold(&self.book).active.keys().any(|(x, _)| x == id) {
            return Err("Agents are still working on this one. Stop them first.".into());
        }
        let new = format!("{}-{}", store::slug(&s.title, 32), &new_id()[4..]);
        self.bring_back(&s)?;
        // Half a session would pass for the old one the next time Lala opens.
        self.forked(&s, &new, at).inspect_err(|_| {
            self.clear(&s.project, &new);
            let _ = std::fs::remove_dir_all(self.dir(&new));
        })?;
        self.changed(&new);
        Ok(new)
    }

    fn forked(&self, s: &Session, new: &str, at: Option<usize>) -> Result<(), String> {
        let (id, old) = (s.id.as_str(), self.dir(&s.id));
        let mark = match at {
            Some(at) => Some(store::read_lines::<Mark>(&old.join("marks.jsonl")).into_iter().find(|m| m.chat == at).ok_or("Lala didn't keep that point.")?),
            None => None,
        };
        let dir = self.dir(new);
        copy(&old, &dir).map_err(|e| format!("Couldn't copy the session: {e}"))?;
        let mut n = Session { id: new.into(), created: now(), updated: now(), settled: false, pinned: false, asks: vec![], pending: vec![], ..s.clone() };
        if let Some(m) = &mark {
            let keep = |f: &str, n: usize| -> Result<(), String> {
                let t = std::fs::read_to_string(dir.join(f)).unwrap_or_default();
                store::write(&dir.join(f), &t.split_inclusive('\n').take(n).collect::<String>())
            };
            keep("chat.jsonl", m.chat)?;
            let marks = store::read_lines::<Mark>(&dir.join("marks.jsonl")).iter().take_while(|x| x.chat < m.chat).count();
            keep("marks.jsonl", marks)?;
            // The lead forgets what came after. Its memory is only ever added to, so cutting the end is enough.
            let all = pi::memories(&dir.join("agents"), "lead");
            for f in &all {
                let t = std::fs::read_to_string(f).unwrap_or_default();
                let cut = m.memory.as_ref().and_then(|id| t.split_inclusive('\n').position(|l| serde_json::from_str::<Value>(l).is_ok_and(|v| v["id"] == id.as_str())));
                match cut {
                    Some(i) => store::write(f, &t.split_inclusive('\n').take(i + 1).collect::<String>())?,
                    None => std::fs::remove_file(f).map_err(|e| e.to_string())?,
                }
            }
            if let Some(kept) = &m.notes {
                for p in files::notes(&dir) {
                    let _ = std::fs::remove_file(dir.join(p));
                }
                for (p, name) in kept {
                    let to = dir.join(p);
                    std::fs::create_dir_all(to.parent().unwrap_or(&dir)).and_then(|()| std::fs::copy(dir.join("kept").join(name), to)).map_err(|e| format!("Couldn't bring back {p}: {e}"))?;
                }
            }
            (n.run, n.agreed) = (m.run.clone(), m.agreed.clone());
        }
        // An unfinished run belongs to the old session. Its work comes along, its question doesn't.
        if let Some(r) = n.run.as_mut().filter(|r| r.phase != Phase::Done) {
            r.phase = Phase::Stopped;
        }
        let _ = std::fs::remove_file(dir.join("usage.jsonl"));
        let own = self.own(id);
        let from = match &mark {
            Some(m) => m.files.clone(),
            None => own.is_dir().then(|| snapshot(&own)).transpose()?,
        };
        match from {
            Some(sha) => {
                let place = self.own(new);
                let to = files::plain(&place);
                tools::git(&own, &["worktree", "add", "-q", "-b", &format!("lala/{new}"), &to, &format!("{sha}^")])?;
                tools::git(&place, &["read-tree", "-u", "--reset", &sha])?;
                tools::git(&place, &["reset", "-q"])?;
            }
            None => n.base = None,
        }
        // The points to go back to are its own now, so deleting the old session can't take their files away.
        for m in store::read_lines::<Mark>(&dir.join("marks.jsonl")) {
            if let Some(f) = &m.files {
                tools::git(&own, &["update-ref", &format!("refs/lala/{new}/{}", m.chat), f])?;
            }
        }
        store::write_json(&dir.join("session.json"), &n)?;
        for m in store::read_lines::<Message>(&dir.join("chat.jsonl")) {
            store::add_text(&hold(&self.db), new, &m.text);
        }
        hold(&self.book).sessions.insert(new.into(), n);
        Ok(())
    }

    /// Whether the session's copy is on a commit the user has accepted, or on the one it began with. If Lala can't tell, it isn't.
    pub(crate) fn accepted(&self, s: &Session) -> bool {
        tools::git(&self.own(&s.id), &["rev-parse", "HEAD"]).is_ok_and(|h| [&s.agreed, &s.base].into_iter().flatten().any(|a| *a == h))
    }

    /// The only check for ignored history. The caller supplies the complete set of pinned
    /// Git objects it is about to accept, merge or send. Errors are never permissions.
    pub(crate) fn inspect(&self, s: &Session, tips: &[String]) -> Result<Vec<String>, String> {
        let base = s.base.as_ref().ok_or("There is no commit to start from.")?;
        let history = self.remember_rules(s, false)?;
        let (found, hits) = unhidden(&self.own(&s.id), base, tips, &history)?;
        self.remember_hits(&s.id, &hits)?;
        Ok(found)
    }

    pub(crate) fn checked(&self, s: &Session) -> Result<Checked, String> {
        let own = self.own(&s.id);
        if s.base.is_none() && !own.is_dir() {
            return Ok(Checked::default()); // a crew working directly in a folder without a starting commit
        }
        let run = || {
            let branch = branch(&own, &s.id);
            let git = |a: &[&str]| tools::git_with(&own, a, &[("GIT_NO_REPLACE_OBJECTS", "1")]);
            let tip = git(&["rev-parse", "--verify", &format!("refs/heads/{branch}^{{commit}}")])?;
            let now = snapshot(&own)?;
            let head = git(&["rev-parse", &format!("{now}^")])?;
            let tree = git(&["rev-parse", &format!("{now}^{{tree}}")])?;
            // Only local actions remember a yes. Sharing always inspects the unfiltered list.
            let mut files = self.inspect(s, &[now, tip.clone()])?;
            let has_ignored = !files.is_empty();
            let stay: HashSet<String> = store::read_json(&self.dir(&s.id).join(STAY)).unwrap_or_default();
            files.retain(|f| !stay.contains(f));
            Ok(Checked { files, has_ignored, head, tree, tip, branch })
        };
        run().map_err(|e: String| format!("Nothing was done, because Lala couldn't check this work for files Git ignores. {e}"))
    }

    /// Whether the session's copy stands on another branch than its own. What is moved there is not the session's.
    pub(crate) fn away(&self, id: &str) -> bool {
        let own = self.own(id);
        tools::git(&own, &["symbolic-ref", "-q", "--short", "HEAD"]).is_ok_and(|b| b != branch(&own, id))
    }

    /// The user said yes to these.
    pub(crate) fn may_stay(&self, id: &str, found: Vec<String>) -> Result<(), String> {
        if found.is_empty() {
            return Ok(());
        }
        let _one = hold(&self.guard);
        let f = self.dir(id).join(STAY);
        let mut all: BTreeSet<String> = store::read_json(&f).unwrap_or_default();
        all.extend(found);
        store::write_json(&f, &all)
    }

    /// Work is saved or shared only after the user was told about the files git ignores in it. The question stays in the session,
    /// and after a yes the same button works.
    fn told(&self, id: &str) -> Result<Checked, String> {
        let s = self.get(id)?;
        let checked = self.checked(&s)?;
        self.ask_ignored(&s, &checked)?;
        if checked.files.is_empty() {
            return Ok(checked);
        }
        Err("Nothing was done yet, because this work holds files Git ignores. Answer the question in the chat, then try again.".into())
    }

    fn ask_ignored(&self, s: &Session, checked: &Checked) -> Result<(), String> {
        let id = &s.id;
        let about = checked.about();
        if about.is_none() {
            if s.asks.iter().any(|a| a.kind == Kind::Ignored) {
                self.edit(id, |s| s.asks.retain(|a| a.kind != Kind::Ignored))?;
            }
            return Ok(());
        }
        if !s.asks.iter().any(|a| a.kind == Kind::Ignored && a.about == about) {
            self.edit(id, |s| s.asks.retain(|a| a.kind != Kind::Ignored))?;
            self.ask(id, Ask { who: "Lala".into(), q: "Keep files Git ignores in this work?".into(), why: checked.local_warning().trim().into(), yes: "Keep them".into(), no: "Not yet".into(), about, ..crate::ask(Kind::Ignored) })?;
        }
        Ok(())
    }

    /// An old or stale question grants nothing. A yes never executes a previously held button.
    pub(crate) fn keep_ignored(&self, id: &str, a: &Ask) -> Result<(), String> {
        let s = self.get(id)?;
        let checked = self.checked(&s)?;
        if a.about.is_some() && checked.about() == a.about {
            return self.may_stay(id, checked.files);
        }
        self.ask_ignored(&s, &checked)
    }

    /// Whether a copy can go without taking anything along. If git can't tell, it can't.
    pub(crate) fn spare(&self, id: &str) -> bool {
        let own = self.own(id);
        unsaved(&own) == Ok(0) && astray(&own, id) == Ok(0)
    }

    /// Work that exists only in this session and would go with it: commits no other branch has, and files nobody committed.
    pub fn only_here(&self, id: &str) -> Result<(usize, usize), String> {
        let s = self.session(id)?;
        let p = self.project(&s.project)?;
        let dir = Path::new(&p.path);
        let (own, branch) = (self.own(id), branch(dir, id));
        let mut from = vec![];
        if tools::git(dir, &["rev-parse", "--verify", &format!("refs/heads/{branch}")]).is_ok() {
            from.push(branch.clone());
        }
        // The copy can stand on a commit that no branch has.
        if own.is_dir() {
            from.push(tools::git(&own, &["rev-parse", "HEAD"])?);
        }
        let mut commits = 0;
        if from.is_empty() {
            // No branch is only an answer if git can read the project.
            beginning(dir)?;
        } else {
            let (hide, mut args) = (format!("--exclude={branch}"), vec!["rev-list", "--count"]);
            args.extend(from.iter().map(String::as_str));
            args.extend(["--not", &hide, "--branches", "--remotes"]);
            commits = tools::git(dir, &args)?.parse().map_err(|_| "Git gave no number.")?;
        }
        Ok((commits, if own.is_dir() { unsaved(&own)? } else { 0 }))
    }

    /// Take away a session's copy, its branch and its bookmarks.
    fn clear(&self, project: &str, id: &str) {
        let own = self.own(id);
        let _ = std::fs::remove_dir_all(&own);
        let Ok(p) = self.project(project) else { return };
        let p = Path::new(&p.path);
        if !p.is_dir() {
            return;
        }
        let _ = tools::git(p, &["worktree", "remove", "-f", "-f", &files::plain(&own)]);
        for name in ["lala", "mazu"] {
            let _ = tools::git(p, &["branch", "-D", &format!("{name}/{id}")]);
            for r in tools::git(p, &["for-each-ref", "--format=%(refname)", &format!("refs/{name}/{id}/")]).unwrap_or_default().lines() {
                let _ = tools::git(p, &["update-ref", "-d", r]);
            }
        }
    }

    /// Delete a session for good: its chat, its notes, its own copy of the project and its branch. The user's own
    /// folder and anything already pushed stay as they are. Agents that still work on it are stopped first.
    pub fn delete(&self, id: &str) -> Result<(), String> {
        let s = self.session(id)?;
        let busy = || hold(&self.book).active.keys().any(|(x, _)| x == id);
        self.stop(id);
        for _ in 0..150 {
            if !busy() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        if busy() {
            return Err("Its agents didn't stop in time. Try again in a moment.".into());
        }
        self.term_close(id);
        if let Ok(p) = self.project(&s.project) {
            let (p, own) = (Path::new(&p.path), self.own(id));
            // The folder may have been moved or deleted since. Then there is nothing of git's left to tidy.
            if p.is_dir() && own.is_dir() {
                tools::git(p, &["worktree", "remove", "--force", &files::plain(&own)]).map_err(|e| format!("Couldn't remove its copy of the project, so nothing was deleted: {e}"))?;
            }
        }
        self.clear(&s.project, id);
        let mut b = hold(&self.book);
        // A message may have woken it in the meantime.
        if b.active.keys().any(|(x, _)| x == id) {
            drop(b);
            return self.delete(id);
        }
        // What it cost stays true after it is gone.
        for u in store::read_lines::<Used>(&self.dir(id).join("usage.jsonl")) {
            store::append(&self.home.join("usage.jsonl"), &u).map_err(|e| e.to_string())?;
        }
        std::fs::remove_dir_all(self.dir(id)).map_err(|e| format!("Couldn't delete it: {e}"))?;
        b.sessions.remove(id);
        b.shares.remove(id);
        drop(b);
        let _ = hold(&self.db).execute("DELETE FROM chat WHERE session = ?1", [id]);
        self.changed(id);
        Ok(())
    }

    /// Delete a project from Lala with all its sessions and schedules. Its folder is never touched.
    pub fn delete_project(&self, id: &str) -> Result<(), String> {
        self.project(id)?;
        let sessions = || hold(&self.book).sessions.values().filter(|s| s.project == id).map(|s| s.id.clone()).collect::<Vec<_>>();
        loop {
            for s in sessions() {
                self.delete(&s)?;
            }
            for s in self.schedules().iter().filter(|s| s.project == id) {
                self.delete_schedule(&s.id)?;
            }
            self.term_close(id);
            self.forbid(|r| r.project.as_deref() == Some(id))?;
            let mut b = hold(&self.book);
            // A schedule may have started one in the meantime. From here on nobody can: a new session needs its project.
            if b.sessions.values().any(|s| s.project == id) {
                continue;
            }
            b.projects.retain(|p| p.id != id);
            store::write_json(&self.home.join("projects.json"), &b.projects)?;
            break;
        }
        self.changed(id);
        Ok(())
    }

    /// Put a few commands to the lead's own Pi while the lead is resting, and do something with what came back.
    fn lead_asks(self: &Arc<Self>, id: &str, what: &str, commands: &[Value], minutes: u64, then: impl FnOnce(&[Value]) -> Result<(), String>) -> Result<(), String> {
        let s = self.session(id)?;
        let (key, stop) = ((id.to_string(), Lane::Lead), Arc::new(AtomicBool::new(false)));
        {
            let mut b = hold(&self.book);
            if b.active.contains_key(&key) {
                return Err("Lala is still busy with your last message.".into());
            }
            b.active.insert(key.clone(), Active { stop: stop.clone(), who: "Lala".into(), doing: what.into(), ..Default::default() });
        }
        self.changed(id);
        let got = self.lead_spec(&s).and_then(|spec| pi::ask(&pi::Spec { time: Duration::from_secs(minutes * 60), ..spec }, commands, &mut |r| { self.show(id, r); None }, &stop));
        hold(&self.book).active.remove(&key);
        let end = got.and_then(|g| then(&g));
        self.changed(id);
        // Messages that came in meanwhile had to wait for this.
        if !stop.load(Ordering::Relaxed) && self.get(id).is_ok_and(|s| !s.pending.is_empty()) {
            self.start(id, Lane::Lead);
        }
        end
    }

    /// Shorten the lead's memory to a summary, the way Pi does it.
    pub fn compact(self: &Arc<Self>, id: &str, words: &str) -> Result<(), String> {
        let mut c = json!({"type": "compact"});
        if !words.trim().is_empty() {
            c["customInstructions"] = words.trim().into();
        }
        self.lead_asks(id, "tidying its memory", &[c, json!({"type": "get_session_stats"})], 10, |got| {
            let after = got[1]["contextUsage"]["tokens"].as_u64().or_else(|| got[0]["estimatedTokensAfter"].as_u64()).unwrap_or(0);
            let before = got[0]["tokensBefore"].as_u64().unwrap_or(0);
            self.edit(id, |s| s.context = after)?;
            self.write_chat(id, "note", &format!("Lala's memory of this session is now a summary. It held {before} tokens."));
            Ok(())
        })
    }

    pub fn export(self: &Arc<Self>, id: &str, to: &Path) -> Result<(), String> {
        self.lead_asks(id, "saving the conversation", &[json!({"type": "export_html", "outputPath": files::plain(to)})], 2, |_| Ok(()))
    }

    /// Run a command of the user's own in the session's folder. The lead sees it and what it printed.
    pub fn run(self: &Arc<Self>, id: &str, line: &str) -> Result<(), String> {
        let line = line.trim();
        if line.is_empty() {
            return Err("Type a command after the !".into());
        }
        self.write_chat(id, "you", &format!("!{line}"));
        self.lead_asks(id, &format!("bash {line}"), &[json!({"type": "bash", "command": line})], 30, |got| {
            let code = got[0]["exitCode"].as_i64().unwrap_or(0);
            let out = pi::plain(got[0]["output"].as_str().unwrap_or_default());
            let end = if code == 0 { String::new() } else { format!("\n(exit {code})") };
            self.write_chat(id, "run", &format!("{}{end}", if out.is_empty() { "(no output)" } else { &out }));
            Ok(())
        })
    }

    // ---- git

    pub fn changes(&self, id: &str) -> Result<Option<Changes>, String> {
        let s = self.session(id)?;
        let own = self.own(id);
        let Some(base) = s.base.as_ref().filter(|_| own.is_dir()) else { return Ok(None) };
        let project = self.project(&s.project)?;
        let now = snapshot(&own)?;
        let git = |a: &[&str]| tools::git(&own, a);
        let files = git(&["diff", "--numstat", "--no-renames", "--ignore-submodules=none", "-z", base, &now])?.split('\0').filter_map(|l| {
            let mut p = l.split('\t');
            Some(Change { added: p.next()?.parse().unwrap_or(0), removed: p.next()?.parse().unwrap_or(0), path: p.next()?.to_string() })
        }).collect();
        let branch = branch(&own, id);
        let into = tools::git(Path::new(&project.path), &["branch", "--show-current"]).unwrap_or_default();
        Ok(Some(Changes {
            files,
            ahead: git(&["rev-list", "--count", &format!("{into}..HEAD")]).ok().and_then(|n| n.parse().ok()).unwrap_or(0),
            loose: loose(&own)?,
            remote: git(&["remote", "get-url", "origin"]).is_ok(),
            pushed: git(&["rev-parse", &format!("refs/remotes/origin/{branch}")]).is_ok_and(|r| git(&["rev-parse", "HEAD"]).is_ok_and(|h| h == r)),
            diff: git(&["diff", "--no-renames", "--ignore-submodules=none", base, &now])?,
            branch, into,
        }))
    }

    /// The session's own copy, or a plain reason why it can't be changed right now.
    fn still(&self, id: &str) -> Result<std::path::PathBuf, String> {
        if hold(&self.book).active.contains_key(&(id.to_string(), Lane::Ensemble)) {
            return Err("An ensemble is changing these files. Wait for it, or stop it.".into());
        }
        let own = self.own(id);
        if own.is_dir() { Ok(own) } else { Err("This session has no copy of its own yet.".into()) }
    }

    pub(crate) fn save_checked(&self, id: &str, checked: &Checked, message: &[&str]) -> Result<String, String> {
        checked.save(&self.own(id), message, |name| {
            self.write_chat(id, "note", &format!("Lala used the files on disk. Earlier staged files stay in the local repository until you delete this session. Read one with `git show {name}:path`."));
        })
    }

    pub fn commit(&self, id: &str, words: &str) -> Result<(), String> {
        self.still(id)?;
        let s = self.session(id)?;
        let words = if words.trim().is_empty() { s.title.as_str() } else { words.trim() };
        let checked = self.told(id)?;
        let head = self.save_checked(id, &checked, &["-m", words])?;
        let made = head != checked.head;
        self.edit(id, |s| s.agreed = Some(head))?;
        if made {
            self.write_chat(id, "note", &format!("You saved the changes as a commit: {words}"));
        } else {
            self.write_chat(id, "note", "The files already match the last commit.");
        }
        Ok(())
    }

    /// Put one file back to how it was when the session began.
    pub fn discard(&self, id: &str, path: &str) -> Result<(), String> {
        let own = self.still(id)?;
        let base = self.session(id)?.base.ok_or("This session has no copy of its own yet.")?;
        if tools::git(&own, &["cat-file", "-e", &format!("{base}:{path}")]).is_ok() {
            // A name like [id].tsx means that file, not a pattern.
            tools::git(&own, &["--literal-pathspecs", "checkout", &base, "--", path])?;
            tools::git(&own, &["--literal-pathspecs", "reset", "-q", "--", path])?;
        } else {
            let (full, real) = (own.join(path), own.canonicalize().map_err(|e| e.to_string())?);
            if !full.parent().and_then(|d| d.canonicalize().ok()).is_some_and(|d| d.starts_with(&real)) {
                return Err("That file is outside this project.".into());
            }
            // A link goes by itself. What it points to stays.
            let is = full.symlink_metadata().map_err(|_| format!("{path} is not there any more."))?;
            if is.is_dir() {
                return Err(format!("{path} is a folder."));
            }
            std::fs::remove_file(&full).or_else(|e| if is.is_symlink() { std::fs::remove_dir(&full) } else { Err(e) }).map_err(|e| e.to_string())?;
        }
        self.changed(id);
        Ok(())
    }

    fn outgoing(&self, id: &str, pr: bool) -> Result<PendingShare, String> {
        let own = self.still(id)?;
        let branch = whole(&own, id)?;
        let checked = self.told(id)?;
        let push = crate::push::Push::button(&own, &branch, &checked)?;
        // The check covers both the files on disk and the branch. Only when that
        // union contains ignored files do we need to narrow the warning to the branch.
        let files = if checked.has_ignored { self.inspect(&self.get(id)?, &[checked.tip])? } else { vec![] };
        Ok(PendingShare { pr, branch, push, files })
    }

    /// The existing Push or Open PR confirmation also names the ignored versions
    /// in the branch, including those previously approved to keep on this computer.
    pub fn prepare_share(&self, id: &str, pr: bool) -> Result<Share, String> {
        hold(&self.book).shares.remove(id);
        let plan = self.outgoing(id, pr)?;
        let ticket = new_id();
        let warning = warning(&plan.files, "this push shares").replace('`', "");
        let branch = plan.branch.clone();
        hold(&self.book).shares.insert(id.into(), (ticket.clone(), plan));
        Ok(Share { ticket, branch, warning })
    }

    pub fn cancel_share(&self, id: &str, ticket: &str) {
        let mut book = hold(&self.book);
        if book.shares.get(id).is_some_and(|(t, _)| t == ticket) {
            book.shares.remove(id);
        }
    }

    /// Consume the answer before rechecking, even when the push fails. Callers
    /// without a dialog can never send ignored history on a local yes alone.
    pub fn share(&self, id: &str, title: Option<&str>, ticket: Option<&str>) -> Result<Option<String>, String> {
        let previous = hold(&self.book).shares.remove(id);
        let plan = self.outgoing(id, title.is_some())?;
        if let Some(ticket) = ticket {
            if !previous.is_some_and(|(was, old)| was == ticket && old == plan) {
                return Err("The work or destination changed. Nothing was sent. Check the branch again.".into());
            }
        } else if !plan.files.is_empty() {
            return Err("Sharing files Git ignores needs your permission each time. Check the branch first.".into());
        }
        let own = self.own(id);
        let s = self.session(id)?;
        let note = plan.push.send(&own)?;
        self.write_chat(id, "note", &format!("You pushed the branch {}.", plan.branch));
        if let Some(note) = note {
            self.write_chat(id, "note", note);
        }
        let Some(title) = title else { return Ok(None) };
        let title = if title.trim().is_empty() { &s.title } else { title.trim() };
        let body = s.run.map(|r| r.summary).unwrap_or_default();
        let url = tools::output("gh", &["pr", "create", "--head", &plan.branch, "--title", title, "--body", &body], Some(&own))?.trim().to_string();
        self.write_chat(id, "note", &format!("You opened a pull request: {url}"));
        Ok(Some(url))
    }

    pub fn push(&self, id: &str) -> Result<(), String> {
        self.share(id, None, None).map(drop)
    }

    pub fn pull_request(&self, id: &str, title: &str) -> Result<String, String> {
        self.share(id, Some(title), None)?.ok_or_else(|| "No pull request opened.".into())
    }

    /// Bring the session's commits into the branch the user's own folder is on.
    pub fn merge(&self, id: &str) -> Result<(), String> {
        let own = self.still(id)?;
        let s = self.session(id)?;
        let p = self.project(&s.project)?;
        let dir = Path::new(&p.path);
        if loose(&own)? > 0 {
            return Err("Commit the changes first.".into());
        }
        let branch = whole(&own, id)?;
        if !tools::git(dir, &["status", "--porcelain", "-uno"])?.is_empty() {
            return Err("Your own folder has changes that aren't committed. Commit or put them away first.".into());
        }
        let into = tools::git(dir, &["branch", "--show-current"])?;
        if into.is_empty() {
            return Err("Your own folder isn't on a branch.".into());
        }
        // Git writes over a file it ignores without a word, and that one is in no commit. It can also lie where the work has a
        // folder. A link counts as a file.
        let tip = tools::git(&own, &["rev-parse", "--verify", &format!("refs/heads/{branch}")])?;
        let target = tools::git(dir, &["rev-parse", "HEAD"])?;
        let new = tools::git(dir, &["--no-replace-objects", "diff", "--name-only", "--no-renames", "--diff-filter=d", "-z", &format!("{target}...{tip}")])?;
        let all = tools::git_bytes(dir, &["--no-replace-objects", "ls-tree", "-r", "-t", "--name-only", "--full-tree", "-z", &target], &[], vec![]).map_err(|e| e.1)?;
        let known: HashSet<_> = tools::records(&all)?.collect();
        for f in new.split('\0').filter(|f| !f.is_empty()) {
            let parents = f.match_indices('/').map(|(i, _)| &f[..i]).filter(|p| dir.join(p).symlink_metadata().is_ok_and(|m| !m.is_dir()));
            let same = Some(f).filter(|f| dir.join(f).symlink_metadata().is_ok());
            // A folder there goes with all that is in it.
            let inside = if dir.join(f).is_dir() { tools::git(dir, &["--literal-pathspecs", "ls-files", "--others", "-z", "--", f])? } else { String::new() };
            if let Some(f) = parents.chain(same).find(|p| !known.contains(p.as_bytes())).or(inside.split('\0').find(|p| !p.is_empty())) {
                return Err(format!("Your own folder has a file {f} that is in no commit, and this work brings one too. Move or rename yours first, so it isn't lost."));
            }
        }
        let checked = self.told(id)?;
        if tip != checked.tip || target != tools::git(dir, &["rev-parse", "HEAD"])? || into != tools::git(dir, &["branch", "--show-current"])? {
            return Err("A branch changed. Look at the work again before bringing it in.".into());
        }
        if let Err(e) = tools::git(dir, &["--no-replace-objects", "merge", "--no-edit", &tip]) {
            let _ = tools::git(dir, &["merge", "--abort"]);
            return Err(format!("The two don't fit together, so nothing was changed. Ask Lala to bring {into} into this session first. Git said: {e}"));
        }
        self.edit(id, |s| s.agreed = Some(checked.head))?;
        self.write_chat(id, "note", &format!("You brought this work into {into} in {}.", p.path));
        Ok(())
    }

    /// Copies of projects that sessions still keep on disk.
    pub fn copies(&self) -> Vec<Value> {
        let b = hold(&self.book).sessions.clone();
        let mut v: Vec<Value> = std::fs::read_dir(self.home.join("work")).into_iter().flatten().flatten().filter(|e| e.path().is_dir()).map(|e| {
            let id = e.file_name().to_string_lossy().into_owned();
            let s = b.get(&id);
            json!({"id": id, "title": s.map(|s| s.title.clone()), "settled": s.is_none_or(|s| s.settled), "loose": unsaved(&e.path()).unwrap_or(0), "astray": astray(&e.path(), &id).unwrap_or(0)})
        }).collect();
        v.sort_by_key(|x| x["id"].as_str().map(String::from));
        v
    }

    /// Remove a settled session's copy even though it holds changes nobody saved.
    pub fn drop_copy(&self, id: &str) -> Result<(), String> {
        let s = self.session(id)?;
        if !s.settled {
            return Err("That session is still open.".into());
        }
        let p = self.project(&s.project)?;
        tools::git(Path::new(&p.path), &["worktree", "remove", "--force", &files::plain(&self.own(id))]).map(drop)
    }

    // ---- memory for every session

    /// Every later session reads what is kept, so text from an issue or a web page must not get in by itself. The user decides.
    pub(crate) fn wants_to_remember(&self, id: &str, fact: &str) -> Result<String, String> {
        let fact = fact.split_whitespace().collect::<Vec<_>>().join(" ");
        if fact.is_empty() || fact.len() > 600 {
            return Err("Keep it to one plain sentence.".into());
        }
        let same = |a: &Ask| a.kind == Kind::Memory && a.why == fact;
        if self.memory().lines().any(|l| l.trim_start_matches("- ") == fact) || self.get(id)?.asks.iter().any(same) {
            return Ok("That is kept already, or the user is looking at it.".into());
        }
        self.ask(id, Ask { who: "Lala".into(), q: "Remember this in every session?".into(), why: fact, yes: "Remember it".into(), no: "No".into(), ..crate::ask(Kind::Memory) })?;
        Ok("The user will say yes or no to that. Don't wait for it.".into())
    }

    fn memory(&self) -> String {
        std::fs::read_to_string(self.home.join("memory.md")).unwrap_or_default()
    }

    pub(crate) fn remember(&self, fact: &str) -> Result<(), String> {
        store::write(&self.home.join("memory.md"), format!("{}\n- {fact}\n", self.memory().trim_end()).trim_start())
    }
}

/// The session's branch, if it has everything its copy stands on. Sharing it would leave the rest behind without a word.
fn whole(own: &Path, id: &str) -> Result<String, String> {
    let branch = branch(own, id);
    if astray(own, id)? > 0 {
        return Err(format!("This session's copy has commits that are not on its branch {branch}, so they would stay behind. Ask Lala to put them on that branch first."));
    }
    Ok(branch)
}

fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let t = to.join(e.file_name());
        if e.file_type()?.is_dir() { copy(&e.path(), &t)? } else { std::fs::copy(e.path(), t).map(drop)? }
    }
    Ok(())
}
