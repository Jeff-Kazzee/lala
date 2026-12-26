//! What agents may do without asking: the list behind "Always allow".
//! It is allowed.json in Lala's folder. The gate in lala.ts says what an agent wants, and this says what the user allowed.
use crate::store::{Message, Mode};
use crate::{Lala, hold, push, store};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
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

/// A backstop for shell calls. It can route a request to the checked push or stop it.
/// It never selects commits, expands aliases, or authorizes sending any history.
#[derive(Default)]
struct Moves {
    commits: bool,
    makes: bool,
    moves: usize,
    switches: bool,
    sends: bool,
}

/// Where one command ends and another can begin.
const ENDS: [char; 10] = [';', '|', '&', '\r', '\n', '(', ')', '`', '<', '>'];

/// A rebase with two names moves the second one, which can be any branch.
fn two(args: &[&str]) -> bool {
    let mut onto = false;
    args.iter().filter(|a| !std::mem::replace(&mut onto, **a == "--onto") && !a.starts_with('-')).nth(1).is_some()
}

impl Moves {
    fn of(call: &str) -> Self {
        const NOTHING: &str = " add apply archive blame branch cat-file check-ignore cherry clean config count-objects describe diff diff-tree fetch for-each-ref format-patch gc grep help init log ls-files ls-remote ls-tree merge-base mv name-rev range-diff reflog remote replace restore rev-list rev-parse rm shortlog show show-ref status submodule tag version whatchanged worktree ";
        const MAKES: &str = " am commit-tree fast-import filter-branch filter-repo stash ";
        const MOVES: &str = " checkout cherry-pick merge pull rebase reset revert switch ";
        const SENDS: &str = " push send-pack subtree symbolic-ref update-ref ";
        let mut m = Self::default();
        for part in call.replace("\\\r\n", " ").replace("\\\n", " ").split(ENDS) {
            let words: Vec<&str> = part.split(|c: char| c.is_whitespace() || c == '"' || c == '\'').filter(|w| !w.is_empty()).collect();
            let git = |w: &str| matches!(w.rsplit(['/', '\\']).next().unwrap_or(w).to_ascii_lowercase().as_str(), "git" | "git.exe");
            // Some move another branch when told to. Right after "git" a -C is only a folder.
            let options: Vec<&str> = words.iter().enumerate().filter(|(i, _)| *i > 0 && !git(words[i - 1])).map(|(_, w)| *w).collect();
            let told = |letters: &[char]| options.iter().any(|a| a.starts_with("--force") || a.starts_with('-') && !a.starts_with("--") && a.contains(letters));
            let (branch, checkout, fetch) = (told(&['f', 'M', 'C']), told(&['B', 'C']), words.iter().any(|a| a.contains(':')));
            // gh can push too.
            m.sends |= words.iter().any(|w| w.starts_with("--push"));
            // Here "git" is a file name. The usual rules for deleting or replacing a file still apply.
            if matches!(words.first(), Some(&("rm" | "cp" | "mv" | "chmod"))) {
                continue;
            }
            for (i, _) in words.iter().enumerate().filter(|(_, w)| git(w)) {
                // What stands before the command are options, and some of them take a word.
                let mut args = words[i + 1..].iter();
                let mut command = *args.next().unwrap_or(&"");
                while command.starts_with('-') {
                    if matches!(command, "--version" | "-v" | "--help" | "-h") {
                        command = "version";
                        break;
                    }
                    if matches!(command, "-c" | "-C" | "--git-dir" | "--work-tree" | "--namespace" | "--config-env") {
                        args.next();
                    }
                    command = args.next().unwrap_or(&"");
                }
                // The rest of a commit is its arguments, including the message. The next
                // command (including one inside a substitution) gets its own part above.
                if command == "commit" {
                    // It must be a separate call if the branch changed first, so the
                    // direct-commit question can use the branch Git is actually on.
                    m.sends |= m.switches;
                    m.commits = true;
                    break;
                }
                if command == "bisect" && args.as_slice().first() == Some(&"log") {
                    continue;
                }
                let is = |list: &str| list.contains(&format!(" {command} "));
                let sends = is(SENDS) || command == "branch" && branch || matches!(command, "checkout" | "switch" | "worktree") && checkout || matches!(command, "fetch" | "pull") && fetch || command == "rebase" && two(args.as_slice());
                m.sends |= sends || command.is_empty() || ![NOTHING, MAKES, MOVES, SENDS].iter().any(|l| is(l));
                // "checkout <tree> -- <path>" restores files and stays on this branch.
                let paths = command == "checkout" && args.as_slice().windows(2).any(|a| a[0] == "--");
                m.sends |= m.switches && is(MAKES);
                m.makes |= is(MAKES);
                m.moves += usize::from(is(MOVES) && !paths);
                m.switches |= matches!(command, "checkout" | "switch") && !paths;
            }
        }
        m
    }

    /// Whether commits may leave the session's copy. `theirs` is a call that touches the user's own folder.
    fn leaves(&self, theirs: bool) -> bool {
        self.sends || self.switches && self.moves > 1 || theirs && self.any()
    }

    /// Whether it does anything with commits that depends on where it runs.
    fn any(&self) -> bool {
        self.commits || self.makes || self.moves > 0
    }

    // Only a commit itself can ask to go straight into another branch. Never a transfer or ref move.
    fn direct(&self) -> bool {
        self.commits && !self.makes && !self.sends && self.moves == 0
    }
}

/// A crew may get back to its original branch without carrying another branch's history there.
fn back(call: &str, branch: &str) -> bool {
    matches!(call.split_ascii_whitespace().collect::<Vec<_>>().as_slice(),
        ["git", "switch" | "checkout", name] | ["git", "switch" | "checkout", "-q" | "--quiet", name] if *name == branch)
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

    /// Everything on the list that covers this call in this session, and what the user asked for.
    pub(crate) fn may(&self, id: &str, call: &Value) -> Value {
        let Ok(s) = self.get(id) else { return json!({ "no": "Lala couldn't find this session." }) };
        let kind = serde_json::from_value::<What>(call["kind"].clone()).ok();
        let text = call["text"].as_str().unwrap_or_default();
        let mut push = false;
        if matches!(kind, Some(What::Run) | None) {
            let moves = Moves::of(text);
            let copy = self.own(id).is_dir();
            let project = copy && call["theirs"] == true;
            let away = copy && !project && moves.any() && self.away(id);
            let returning = away && moves.switches && back(text, &crate::work::branch(&self.own(id), id));
            if moves.leaves(project || away) && !returning {
                if moves.direct() {
                    // A saved rule for a session commit is not approval to commit in the user's own project.
                    return json!({ "direct": true });
                }
                // An approval here only ever covers the command. Rust still inspects its payload.
                push = kind.is_some() && copy && text.split_ascii_whitespace().take(2).eq(["git", "push"]);
                if !push {
                    self.write_chat(id, "note", push::UNSUPPORTED);
                    return json!({ "no": push::UNSUPPORTED });
                }
            }
        }
        let rules: Vec<String> = self.allowed().into_iter().filter(|r| r.project.as_ref().is_none_or(|p| *p == s.project) && kind.is_some_and(|k| r.fits(k, text))).map(|r| r.text).collect();
        json!({ "rules": rules, "asked": self.words(id), "push": push })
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
        let moves = Moves::of;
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
        for call in [
            "git add -A && git commit -m one && git push", "git commit -qm one\ngit update-ref refs/heads/main HEAD", "git commit \\\n -m one; git push", "git -c user.name='A B' commit -m one && git push", "bash -c \"git commit -m x && git push\"",
            "git fetch && git rebase origin/main && git push", "git push && git push --tags", "git commit -qm one && gh repo create demo --source . --push",
            "git log a && git push origin next:main", "git push origin $(git rev-parse a):x", " git push -u origin HEAD 2>&1 | tail -3", "git push --force-with-lease origin next +a:refs/heads/b", "git push origin HEAD\ngh pr create --fill",
            "git push --all", "git push origin :", "git push origin +:", "git push origin $B", "git push origin HEAD --follow-tags", "git worktree add ../x a && cd ../x && git push", "cd /x && git push", "git -C /x push", "X=1 git push",
            "git push origin a && git push --tags", "git push origin a; git checkout b && git merge c", "git push origin a; gh repo create --push", "git push origin a && git up", "git push \\\n --all",
            "git push --mirror", "git push origin 'refs/heads/*'", "git config remote.origin.mirror true; git push",
        ] {
            assert!(moves(call).leaves(false), "{call}");
        }
        assert!(!moves("git commit -m 'push button: one\n\nWe push it.'").leaves(false));
        assert!(moves("git commit -m one && git -C /x merge next").leaves(true));
        let long = std::time::Instant::now();
        assert!(moves(&"git branch git push x ".repeat(20_000)).leaves(false) && long.elapsed().as_secs() < 5);
    }

    #[test]
    fn ordinary_git_arguments_do_not_change_the_approval_boundary() {
        for call in ["git --version", "git archive HEAD", "git format-patch -1 HEAD", "git bisect log", "rm -rf vendor/git"] {
            assert!(!Moves::of(call).leaves(true), "{call}");
        }
        for call in ["git commit -m 'Fix git hooks'", "node -v && git commit -m 'Document git setup'", "git -C /project commit -m local"] {
            let m = Moves::of(call);
            assert!(m.direct() && m.leaves(true) && !m.leaves(false), "{call}");
        }
        for call in ["git commit -m one && git checkout -q --detach HEAD~2", "git checkout -q HEAD~1 -- .gitignore && git commit -m two"] {
            assert!(!Moves::of(call).leaves(false), "{call}");
        }
        for call in ["git commit -m 'git hooks' && git push", "git commit -m $(git push)", "git commit -m x && git ship",
            "git commit -m x && git update-ref refs/heads/main HEAD", "git switch other && git commit -m x"] {
            let m = Moves::of(call);
            assert!(m.leaves(false) && !m.direct(), "{call}");
        }
        for call in ["git switch lala/one", "git checkout -q lala/one", "git switch --quiet lala/one"] {
            assert!(back(call, "lala/one") && !back(call, "lala/two"), "{call}");
        }
        for call in ["git switch -C lala/one", "git checkout -B lala/one", "git checkout lala/one && git merge other"] {
            assert!(!back(call, "lala/one"), "{call}");
        }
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
