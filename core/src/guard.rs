//! What agents may do without asking: the list behind "Always allow".
//! It is allowed.json in Lala's folder. The gate in lala.ts says what an agent wants, and this says what the user allowed.
use crate::store::{Message, Mode, Session};
use crate::{Lala, hold, store, tools, work};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum What {
    /// A command. A text that ends in " *" allows everything that starts with the words before it.
    Run,
    /// A tool by its name, such as a connected service's. A plugin's has the plugin behind it, so another plugin's never fits.
    Tool,
    /// Changing files under a folder. "." is the project itself.
    Folder,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Rule {
    pub kind: What,
    pub text: String,
    /// None is every project.
    #[serde(default)]
    pub project: Option<String>,
}

/// A command that is one command. Anything that chains, redirects or fills in needs a rule of its own.
fn alone(c: &str) -> bool {
    !c.contains(['|', ';', '&', '<', '>', '`', '$', '(', ')', '{', '}', '\r', '\n'])
}

impl Rule {
    pub fn fits(&self, kind: What, text: &str) -> bool {
        if kind != self.kind {
            return false;
        }
        match self.kind {
            What::Run => {
                let text = text.trim();
                match self.text.strip_suffix(" *") {
                    Some(start) => alone(text) && text.strip_prefix(start).is_some_and(|rest| rest.is_empty() || rest.starts_with(' ')),
                    None => text == self.text,
                }
            }
            What::Tool => text == self.text,
            What::Folder if self.text == "." || text == "." => text == self.text,
            What::Folder => Path::new(text).starts_with(&self.text),
        }
    }

    pub fn words(&self) -> String {
        match self.kind {
            What::Run => self.text.strip_suffix('*').map_or_else(|| self.text.clone(), |t| format!("{t}…")),
            What::Tool => self.text.clone(),
            What::Folder if self.text == "." => "changes to this project's files".into(),
            What::Folder => format!("changes in {}", self.text),
        }
    }
}

/// If the judge's yes is enough for this call. It only speaks for the user in Auto,
/// and never about a call without a kind, such as one that changes Lala's own settings.
pub(crate) fn judge_may(mode: Mode, g: &Value) -> bool {
    mode == Mode::Auto && serde_json::from_value::<What>(g["kind"].clone()).is_ok() && g["judged"]["safe"] == true
}

/// What the git commands in a call do with commits, as far as the words tell. A word too many only costs a look at the history.
#[derive(Default)]
pub(crate) struct Moves {
    /// Makes a commit out of files, or might.
    makes: bool,
    /// How many move the branch of the folder they run in.
    moves: usize,
    /// One of those can put that folder on another branch first.
    switches: bool,
    /// Takes commits to another branch or away.
    sends: bool,
    /// Something Lala doesn't know, so it could do anything.
    unknown: bool,
    /// The git commands it doesn't know.
    odd: Vec<String>,
    /// The words around those that move or send, or might. Some of them name commits.
    pub(crate) names: Vec<String>,
    /// What can go along that they don't name, in words for `git rev-list`. Empty only when they surely name it all.
    pub(crate) along: &'static [&'static str],
}

const EVERY_BRANCH: &[&str] = &["--branches", "--tags"];
const EVERYTHING: &[&str] = &["--all"];

/// A push that says all it sends. It comes first in the call, so nothing changed the folder or the branch before it, and it has
/// no option, pattern or variable that could take more along.
fn plain(call: &str) -> bool {
    let mut words = call.trim_start().split(ENDS).next().unwrap_or_default().split_whitespace();
    words.next() == Some("git") && words.next() == Some("push") && words.all(|w| {
        matches!(w, "-u" | "--set-upstream" | "-f" | "--force" | "--force-with-lease" | "-q" | "--quiet" | "-v" | "--verbose" | "--no-verify")
            || w.trim_start_matches('+').starts_with(|c: char| c.is_ascii_alphanumeric()) && w.chars().all(|c| c.is_ascii_alphanumeric() || "+:/._-@".contains(c))
    })
}

/// Where one command ends and another can begin.
const ENDS: [char; 10] = [';', '|', '&', '\r', '\n', '(', ')', '`', '<', '>'];

/// A rebase with two names moves the second one, which can be any branch.
fn two(args: &[&str]) -> bool {
    let mut onto = false;
    args.iter().filter(|a| !std::mem::replace(&mut onto, **a == "--onto") && !a.starts_with('-')).nth(1).is_some()
}

impl Moves {
    /// `short` are names whose meaning is in the call too.
    fn of(call: &str, short: &HashSet<String>) -> Self {
        const NOTHING: &str = " add apply blame branch cat-file check-ignore cherry clean config count-objects describe diff diff-tree fetch for-each-ref gc grep help init log ls-files ls-remote ls-tree merge-base mv name-rev range-diff reflog remote replace restore rev-list rev-parse rm shortlog show show-ref status submodule tag version whatchanged worktree ";
        const MAKES: &str = " am commit commit-tree fast-import filter-branch filter-repo stash ";
        const MOVES: &str = " checkout cherry-pick merge pull rebase reset revert switch ";
        const SENDS: &str = " push send-pack subtree symbolic-ref update-ref ";
        // Other programs push too.
        let mut m = Moves { unknown: call.to_ascii_lowercase().contains("push"), ..Default::default() };
        let mut sent = 0;
        for part in call.replace("\\\r\n", " ").replace("\\\n", " ").split(ENDS) {
            let words: Vec<&str> = part.split(|c: char| c.is_whitespace() || c == '"' || c == '\'').filter(|w| !w.is_empty()).collect();
            let git = |w: &str| matches!(w.rsplit(['/', '\\']).next().unwrap_or(w).to_ascii_lowercase().as_str(), "git" | "git.exe");
            // Some move another branch when told to. Right after "git" a -C is only a folder.
            let options: Vec<&str> = words.iter().enumerate().filter(|(i, _)| *i > 0 && !git(words[i - 1])).map(|(_, w)| *w).collect();
            let told = |letters: &[char]| options.iter().any(|a| a.starts_with("--force") || a.starts_with('-') && !a.starts_with("--") && a.contains(letters));
            let (branch, checkout, fetch) = (told(&['f', 'M', 'C']), told(&['B', 'C']), words.iter().any(|a| a.contains(':')));
            // gh can push too.
            sent += usize::from(words.iter().any(|w| w.starts_with("--push")));
            let mut names = false;
            for (i, _) in words.iter().enumerate().filter(|(_, w)| git(w)) {
                // What stands before the command are options, and some of them take a word.
                let mut args = words[i + 1..].iter();
                let mut command = *args.next().unwrap_or(&"");
                while command.starts_with('-') {
                    if matches!(command, "-c" | "-C" | "--git-dir" | "--work-tree" | "--namespace" | "--config-env") {
                        args.next();
                    }
                    command = args.next().unwrap_or(&"");
                }
                let is = |list: &str| list.contains(&format!(" {command} "));
                let sends = is(SENDS) || command == "branch" && branch || matches!(command, "checkout" | "switch" | "worktree") && checkout || matches!(command, "fetch" | "pull") && fetch || command == "rebase" && two(args.as_slice());
                sent += usize::from(sends);
                let short = short.contains(command);
                let odd = !short && (command.is_empty() || ![NOTHING, MAKES, MOVES, SENDS].iter().any(|l| is(l)));
                m.makes |= is(MAKES) || odd;
                m.moves += usize::from(is(MOVES));
                m.switches |= matches!(command, "checkout" | "switch");
                if odd {
                    m.unknown = true;
                    m.odd.push(command.into());
                }
                names |= sends || odd || short || is(MOVES);
            }
            // What another command prints can be a name here.
            if names || call.contains(['$', '`']) {
                m.names.extend(words.iter().map(|w| w.to_string()));
            }
        }
        m.sends = sent > 0;
        let only = sent == 1 && m.moves == 0 && !m.makes && short.is_empty() && plain(call);
        if !only && (m.sends || m.moves > 0 || !m.odd.is_empty() || !short.is_empty()) {
            m.along = if call.contains('*') || call.contains("mirror") { EVERYTHING } else { EVERY_BRANCH };
        }
        m
    }

    /// Whether commits may leave the session's copy. `theirs` is a call that touches the user's own folder.
    pub(crate) fn leaves(&self, theirs: bool) -> bool {
        self.sends || self.unknown || self.switches && self.moves > 1 || theirs && self.any()
    }

    /// Whether it does anything with commits that depends on where it runs.
    fn any(&self) -> bool {
        self.makes || self.moves > 0
    }

    /// A commit is made and leaves in the same call, so there is no moment to look at it.
    fn at_once(&self, theirs: bool) -> bool {
        self.makes && (self.sends || theirs && self.moves > 0)
    }
}

impl Lala {
    pub fn allowed(&self) -> Vec<Rule> {
        store::read_json(&self.home.join("allowed.json")).unwrap_or_default()
    }

    pub fn allow(&self, mut r: Rule) -> Result<(), String> {
        r.text = r.text.trim().into();
        if r.text.is_empty() || r.text == "*" {
            return Err("Say which command. To allow everything, use YOLO.".into());
        }
        if let Some(p) = &r.project {
            self.project(p)?;
        }
        let _one = hold(&self.guard);
        let mut all = self.allowed();
        if !all.contains(&r) {
            all.push(r);
        }
        store::write_json(&self.home.join("allowed.json"), &all)
    }

    /// Take rules off the list.
    pub fn forbid(&self, gone: impl Fn(&Rule) -> bool) -> Result<(), String> {
        let _one = hold(&self.guard);
        let mut all = self.allowed();
        let n = all.len();
        all.retain(|r| !gone(r));
        if all.len() == n { Ok(()) } else { store::write_json(&self.home.join("allowed.json"), &all) }
    }

    /// The user's own words in this session, for the judge. Buttons they pressed on tool calls are not a wish.
    fn words(&self, id: &str) -> Vec<String> {
        let all = store::read_lines::<Message>(&self.dir(id).join("chat.jsonl"));
        let button = |t: &str| matches!(t, "Allow once" | "Don't allow") || t.starts_with("Always allow ");
        let (mut out, mut room) = (Vec::new(), 6000);
        for m in all.iter().rev().filter(|m| m.who == "you" && !button(&m.text)).take(12) {
            let t: String = m.text.chars().take(room).collect();
            room -= t.chars().count();
            out.push(t);
            if room == 0 {
                break;
            }
        }
        out.reverse();
        out
    }

    /// What a call does with commits. A git command that Lala doesn't know can be a short name for others, so read what it stands for.
    pub(crate) fn moves(&self, id: &str, call: &str) -> Moves {
        let (mut whole, mut asked, mut short) = (call.to_string(), HashSet::new(), HashSet::new());
        loop {
            let mut m = Moves::of(&whole, &short);
            let before = short.len();
            for o in m.odd.iter().filter(|o| asked.len() < 50 && asked.insert(o.to_string())) {
                if let Ok(a) = tools::git(&self.own(id), &["config", "--get", &format!("alias.{o}")]) {
                    whole += &a.strip_prefix('!').map_or_else(|| format!("\ngit {a}"), |a| format!("\n{a}"));
                    short.insert(o.to_string());
                }
            }
            if short.len() == before {
                // The settings can make a push take more along than it says.
                let set = tools::git(&self.own(id), &["config", "--get-regexp", r"^(push\.default|remote\..*\.(push|mirror))$"]).unwrap_or_default();
                if m.sends && set.lines().any(|l| !["simple", "current", "upstream", "tracking", "nothing"].iter().any(|d| l == format!("push.default {d}"))) {
                    m.along = EVERYTHING;
                }
                return m;
            }
        }
    }

    /// Whether what a call moves is the user's: it touches their own folder, or the session's copy stands on another branch.
    pub(crate) fn theirs(&self, id: &str, moves: &Moves, call: &Value) -> bool {
        call["theirs"] == true || moves.any() && self.away(id)
    }

    /// What the user has to know about files git ignores before a call goes ahead. Empty if none can leave with it.
    pub(crate) fn hides(&self, s: &Session, moves: &Moves, theirs: bool) -> String {
        if !moves.leaves(theirs) {
            return String::new();
        }
        let named = work::warning(&self.exposed(s, &moves.names), "this work holds");
        if named.is_empty() && !moves.along.is_empty() {
            return work::warning(&self.exposed_with(s, &moves.names, moves.along), "this could take another branch along, which holds");
        }
        named
    }

    /// Everything on the list that covers this call in this session, and what the user asked for.
    pub(crate) fn may(&self, id: &str, call: &Value) -> Value {
        let s = self.session(id).unwrap_or_default();
        let kind = serde_json::from_value::<What>(call["kind"].clone()).ok();
        let text = call["text"].as_str().unwrap_or_default();
        let moves = self.moves(id, text);
        let theirs = self.theirs(id, &moves, call);
        if kind == Some(What::Run) && moves.at_once(theirs) && self.own(id).is_dir() {
            return json!({ "no": "Lala looks at new commits before they leave the session's copy, so this can't be one call. Make the commit first. Then send it on in a call of its own. If this sends nothing, leave the words of that git command out." });
        }
        // What was always allowed is the command. That files git ignores would go out with it, nobody has said yes to.
        let hides = !self.hides(&s, &moves, theirs).is_empty();
        let rules: Vec<String> = self.allowed().into_iter().filter(|r| !hides && r.project.as_ref().is_none_or(|p| *p == s.project) && kind.is_some_and(|k| r.fits(k, text))).map(|r| r.text).collect();
        json!({ "rules": rules, "asked": self.words(id) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_judge_only_speaks_in_auto_and_never_about_settings() {
        let yes = json!({ "kind": "run", "judged": { "safe": true, "why": "Fine." } });
        assert!(judge_may(Mode::Auto, &yes));
        for mode in [Mode::Ask, Mode::Plan] {
            assert!(!judge_may(mode, &yes));
        }
        for g in [json!({ "judged": { "safe": true } }), json!({ "kind": "settings", "judged": { "safe": true } }), json!({ "kind": "run", "judged": { "safe": false } }), json!({ "kind": "run", "judged": { "safe": "true" } }), json!({ "kind": "run" })] {
            assert!(!judge_may(Mode::Auto, &g), "{g}");
        }
    }

    #[test]
    fn commits_leave_only_by_a_command_that_lala_can_look_at_first() {
        let moves = |call: &str| Moves::of(call, &HashSet::new());
        // What stays in the copy, what leaves it, and what leaves only when it touches the user's own folder.
        for (call, copy, theirs) in [
            ("cargo test", false, false), ("git add -f .env && git commit -m one", false, true), ("git status && git diff > a.patch", false, false),
            ("git rebase -i HEAD~3", false, true), ("git reset --soft HEAD~2", false, true), ("git merge origin/main", false, true), ("git fetch origin main", false, false),
            ("git branch --show-current", false, false), ("git checkout -b next", false, true), ("git -C /x checkout next", false, true), ("cat .github/x.yml", false, false),
            ("git push", true, true), ("git -C /x -c a.b=c --no-pager push", true, true), ("/usr/bin/git push", true, true), (r"C:\Git\bin\git.exe push", true, true), ("sh -c 'git push'", true, true),
            ("git update-ref refs/heads/main HEAD", true, true), ("git branch -f main", true, true), ("git branch --force main", true, true), ("git checkout -qB main", true, true), ("git switch -C main", true, true),
            ("git worktree list", false, false), ("git submodule update --init", false, false), ("git worktree add -B main ../x next", true, true),
            ("git fetch . HEAD:main", true, true), ("git -c alias.x=send-pack x", true, true), ("git bundle create a HEAD", true, true), ("git up", true, true), ("git send-pack origin HEAD", true, true),
            ("git pull . HEAD:main", true, true), ("git checkout main && git merge next", true, true), ("git rebase next main", true, true), ("git rebase --onto HEAD~3 HEAD~1", false, true), ("echo send-pack | xargs git", true, true), ("gh repo create --source . --push", true, true),
        ] {
            assert_eq!((moves(call).leaves(false), moves(call).leaves(true)), (copy, theirs), "{call}");
        }
        for (call, copy, theirs) in [
            ("git add -A && git commit -m one && git push", true, true), ("git commit -qm one\ngit update-ref refs/heads/main HEAD", true, true), ("git commit \\\n -m one; git push", true, true), ("git -c user.name='A B' commit -m one && git push", true, true), ("bash -c \"git commit -m x && git push\"", true, true),
            ("git commit -m one && git -C /x merge next", false, true), ("git commit -m one", false, false), ("git fetch && git rebase origin/main && git push", false, false), ("git push && git push --tags", false, false),
            ("git commit -qm one && gh repo create demo --source . --push", true, true), ("git commit -m 'push button: one\n\nWe push it.'", false, false),
        ] {
            assert_eq!((moves(call).at_once(false), moves(call).at_once(true)), (copy, theirs), "{call}");
        }
        assert_eq!(moves("git log a && git push origin next:main").names, ["git", "push", "origin", "next:main"]);
        assert!(moves("git push origin $(git rev-parse a):x").names.contains(&"a".into()));
        // Only a push that surely names all it sends gets by without a look at every branch.
        for (call, along) in [
            ("git push", &[][..]), (" git push -u origin HEAD 2>&1 | tail -3", &[]), ("git push --force-with-lease origin next +a:refs/heads/b", &[]), ("git push origin HEAD\ngh pr create --fill", &[]), ("git commit -m one", &[]), ("npm run push", &[]),
            ("git push --all", EVERY_BRANCH), ("git push origin :", EVERY_BRANCH), ("git push origin +:", EVERY_BRANCH), ("git push origin $B", EVERY_BRANCH), ("git push origin HEAD --follow-tags", EVERY_BRANCH), ("git worktree add ../x a && cd ../x && git push", EVERY_BRANCH), ("cd /x && git push", EVERY_BRANCH), ("git -C /x push", EVERY_BRANCH), ("X=1 git push", EVERY_BRANCH),
            ("git push origin a && git push --tags", EVERY_BRANCH), ("git push origin a; git checkout b && git merge c", EVERY_BRANCH), ("git push origin a; gh repo create --push", EVERY_BRANCH), ("git push origin a && git up", EVERY_BRANCH), ("git merge -", EVERY_BRANCH), ("git push \\\n --all", EVERY_BRANCH),
            ("git push --mirror", EVERYTHING), ("git push origin 'refs/heads/*'", EVERYTHING), ("git config remote.origin.mirror true; git push", EVERYTHING),
        ] {
            assert_eq!(moves(call).along, along, "{call}");
        }
        let long = std::time::Instant::now();
        assert!(moves(&"git branch git push x ".repeat(20_000)).leaves(false) && long.elapsed().as_secs() < 5);
    }

    #[test]
    fn a_rule_covers_what_it_says_and_no_more() {
        let run = |t: &str| Rule { kind: What::Run, text: t.into(), project: None };
        let starts = run("npm run *");
        for (c, ok) in [("npm run", true), ("npm run build", true), (" npm run build --watch ", true), ("npm runx", false), ("npm run build; rm x", false), ("npm run build && git push", false), ("npm run $(rm x)", false), ("npm run a\nrm x", false), ("sudo npm run build", false)] {
            assert_eq!(starts.fits(What::Run, c), ok, "{c}");
        }
        assert!(run("git push origin main && ls").fits(What::Run, "git push origin main && ls"));
        assert!(!run("git push origin main").fits(What::Run, "git push origin main --force"));
        assert!(!run("npm run *").fits(What::Tool, "npm run x"));
        let tool = Rule { kind: What::Tool, text: "send (npm:one)".into(), project: None };
        for (t, ok) in [("send (npm:one)", true), ("send (npm:two)", false), ("send", false), ("send (npm:one) x", false), ("resend (npm:one)", false)] {
            assert_eq!(tool.fits(What::Tool, t), ok, "{t}");
        }
        let dir = |t: &str| Rule { kind: What::Folder, text: t.into(), project: None };
        assert!(dir("/home/a/notes").fits(What::Folder, "/home/a/notes/deep"));
        assert!(!dir("/home/a/notes").fits(What::Folder, "/home/a/notes-old"));
        assert!(!dir("/").fits(What::Folder, ".") && !dir(".").fits(What::Folder, "/home"));
    }
}
