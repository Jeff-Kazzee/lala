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

fn git(word: &str) -> bool {
    let name = word.rsplit(['/', '\\']).next().unwrap_or(word);
    name.eq_ignore_ascii_case("git") || name.eq_ignore_ascii_case("git.exe")
}

struct Command {
    words: Vec<String>,
    pipes_output: bool,
}

// Only plain relative names, never options or shell patterns.
fn plain_path(path: &str) -> bool {
    !path.starts_with('-') && path.split('/').all(|part| {
        !matches!(part, "" | "." | "..") && part.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    })
}

fn phrase(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b' ')
}

/// A final -m argument made by cat reading plain prose from one quoted here-document. Keep
/// the add and commit for the usual branch checks. Never skip a command
/// before the message, after the first delimiter, or inside a substitution.
fn before_message(call: &str) -> Option<&str> {
    let (head, doc) = call.split_once(" \"$(cat <<'")?;
    let commit = match head.split_once(" && ") {
        Some((add, commit)) if plain_path(add.strip_prefix("git add ")?) => commit,
        Some(_) => return None,
        None => head,
    };
    if !matches!(commit, "git commit -m" | "git commit -q -m") {
        return None;
    }
    let (tag, rest) = doc.split_once("'\n")?;
    let (body, end) = rest.strip_suffix("\n)\"")?.rsplit_once('\n')?;
    if tag.is_empty() || !tag.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') || tag != end
        || !body.bytes().all(|b| b.is_ascii_alphanumeric() || b" .,\n".contains(&b))
        || body.lines().any(|line| line == tag) {
        return None;
    }
    Some(head)
}

/// Only a two-stage search with a fixed, non-executing consumer. If there
/// is another stage, keep tracing the producer's text through the pipeline.
fn search_summary(pipeline: &[Command]) -> bool {
    let [search, sink] = pipeline else { return false };
    let [program, option, pattern, path] = search.words.as_slice() else { return false };
    program == "grep" && option == "-rn" && phrase(pattern) && plain_path(path)
        && !sink.pipes_output && (sink.words == ["wc", "-l"] || sink.words == ["sort"])
}

/// Read literal arguments, not shell programs. Quotes can contain whitespace and
/// separators. If the shell could be running more code, keep the conservative scan.
fn literal_commands(call: &str) -> Option<Vec<Command>> {
    // Bound per-word allocation. Oversized calls stay on the conservative path.
    if call.len() > 20_000 {
        return None;
    }
    let call = before_message(call).unwrap_or(call);
    let (mut commands, mut words, mut word) = (vec![], vec![], String::new());
    let (mut quote, mut started) = (None, false);
    let mut chars = call.chars().chain(['\n']).peekable();
    while let Some(c) = chars.next() {
        if quote != Some('\'') && matches!(c, '\\' | '$' | '`') {
            return None;
        }
        match quote {
            Some(q) if q == c => quote = None,
            Some(_) => word.push(c),
            None if matches!(c, '\'' | '"') => (quote, started) = (Some(c), true),
            None if matches!(c, '(' | ')') || c == '#' && !started => return None,
            None if c.is_whitespace() || ENDS.contains(&c) => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
                if ENDS.contains(&c) && !words.is_empty() {
                    let pipes_output = c == '|' && chars.peek() != Some(&'|');
                    commands.push(Command { words: std::mem::take(&mut words), pipes_output });
                }
            }
            None => {
                word.push(c);
                started = true;
            }
        }
    }
    quote.is_none().then_some(commands)
}

/// A rebase command can be attached to --exec= or to x in a short option group.
/// With a separate argument the ordinary nested-command scan sees the full word.
fn attached_exec(option: &str) -> Option<&str> {
    if option.starts_with("--") {
        return option.strip_prefix("--exec=");
    }
    let (_, script) = option.strip_prefix('-')?.split_once('x')?;
    Some(script)
}

/// A rebase with two names moves the second one, which can be any branch.
fn two(args: &[&str]) -> bool {
    let mut onto = false;
    args.iter().filter(|a| !std::mem::replace(&mut onto, **a == "--onto") && !a.starts_with('-')).nth(1).is_some()
}

/// Skip Git's global options, including the ones that consume an argument.
fn verb<'a>(words: &'a [&'a str]) -> (&'a str, &'a [&'a str]) {
    let mut args = words.iter();
    while let Some(&word) = args.next() {
        if !word.starts_with('-') {
            return (word, args.as_slice());
        }
        match word {
            "--version" | "-v" | "--help" | "-h" => return ("version", &[]),
            "-c" | "-C" | "--git-dir" | "--work-tree" | "--namespace" | "--config-env" => { args.next(); }
            _ => {}
        }
    }
    ("", &[])
}

impl Moves {
    fn of(call: &str) -> Self {
        let mut m = Self::default();
        let Some(commands) = literal_commands(call) else {
            m.indirect(call);
            return m;
        };
        for pipeline in commands.split_inclusive(|c| !c.pipes_output) {
            // Text can become code downstream, even through several filters.
            // Keep the literal shortcut only when the rest just handles data.
            let last_consumer = pipeline.iter().rposition(|c| {
                !matches!(c.words[0].as_str(), "cat" | "head" | "tail" | "tee" | "grep" | "rg")
            }).unwrap_or(0);
            for (i, stage) in pipeline.iter().enumerate() {
                m.literal(&stage.words);
                if i < last_consumer && !search_summary(pipeline) {
                    m.program(&stage.words[1..].join(" "));
                }
            }
        }
        m
    }

    // Code inside another command cannot be approved as a standalone push
    // or a direct commit. Keep its effects separate from the outer command.
    fn program(&mut self, script: &str) {
        let mut nested = Self::default();
        nested.indirect(script);
        self.sends |= nested.leaves(true);
    }

    fn literal(&mut self, words: &[String]) {
        let args: Vec<_> = words.iter().map(String::as_str).collect();
        match args.as_slice() {
            // Starting a bisect can restore a previous branch. Count it as a
            // switch in the copy, never as a read or as permission for bisect run.
            ["git", "bisect", "start"] => {
                self.moves += 1;
                self.switches = true;
            }
            ["mkdir", "-p", path] if plain_path(path) => {}
            ["sed", "-n", script, path] if plain_path(path)
                && script.strip_prefix('/').and_then(|s| s.strip_suffix("/p")).is_some_and(phrase) => {}
            [program, rest @ ..] if git(program) => {
                let (command, args) = verb(rest);
                if command == "rebase" {
                    for script in args.iter().filter_map(|a| attached_exec(a)) {
                        self.program(script);
                    }
                }
                let nested = command != "commit" && args.iter().any(|a| matches!(*a, "foreach" | "-x" | "--exec" | "--upload-pack")
                    || a.starts_with("--exec=") || a.starts_with("--upload-pack="));
                if nested {
                    self.indirect(&words.join(" "));
                } else {
                    self.git(command, args);
                }
            }
            // These take text or paths. Substitutions were excluded above.
            ["command", "-v" | "-V", ..] => {}
            ["grep" | "rg" | "echo" | "printf" | "cat" | "ls" | "which" | "type" | "rm" | "cp" | "mv" | "chmod", ..] => {}
            // A wrapper may execute an argument, even a quoted one.
            _ => self.indirect(&words.join(" ")),
        }
    }

    /// A nested invocation is never eligible for the checked, standalone push.
    /// Still look for commits, ref moves and transfers anywhere in the call.
    fn indirect(&mut self, call: &str) {
        for part in call.replace("\\\r\n", " ").replace("\\\n", " ").split(ENDS) {
            let words: Vec<_> = part.split(|c: char| c.is_whitespace() || matches!(c, '"' | '\'')).filter(|w| !w.is_empty()).collect();
            self.sends |= words.iter().any(|w| w.starts_with("--push"));
            // Don't rescan a long tail for every possible invocation. In an
            // indirect command multiple candidates are ambiguous.
            let mut invocations = words.iter().enumerate().filter(|(_, w)| git(w));
            if let Some((i, _)) = invocations.next() {
                let (command, args) = verb(&words[i + 1..]);
                self.git(command, args);
                // A commit's message may itself contain the word "git".
                self.sends |= command != "commit" && invocations.next().is_some();
            }
        }
    }

    fn git(&mut self, command: &str, args: &[&str]) {
        let told = |letters: &[char]| args.iter().any(|a| a.starts_with("--force") || a.starts_with('-') && !a.starts_with("--") && a.contains(letters));
        match command {
            "commit" => {
                // A prior switch changes the answer to the direct-commit question.
                self.sends |= self.switches;
                self.commits = true;
            }
            "am" | "commit-tree" | "fast-import" | "filter-branch" | "filter-repo" | "stash" => {
                self.sends |= self.switches;
                self.makes = true;
            }
            "branch" => self.sends |= told(&['f', 'M', 'C']),
            "worktree" => self.sends |= told(&['B', 'C']),
            "fetch" => self.sends |= args.iter().any(|a| a.contains(':')),
            "checkout" | "cherry-pick" | "merge" | "pull" | "rebase" | "reset" | "revert" | "switch" => {
                let switch = matches!(command, "checkout" | "switch");
                self.sends |= switch && told(&['B', 'C']) || command == "pull" && args.iter().any(|a| a.contains(':')) || command == "rebase" && two(args);
                // Restoring paths with checkout leaves the branch alone.
                if command != "checkout" || !args.windows(2).any(|a| a[0] == "--") {
                    self.moves += 1;
                    self.switches |= switch;
                }
            }
            "bisect" if args.first() == Some(&"log") => {}
            "notes" if args.is_empty() || matches!(args.first(), Some(&("list" | "show"))) => {}
            "add" | "apply" | "archive" | "blame" | "cat-file" | "check-ignore" | "cherry" | "clean" | "clone"
            | "config" | "count-objects" | "describe" | "diff" | "diff-tree" | "for-each-ref" | "format-patch"
            | "gc" | "grep" | "hash-object" | "help" | "init" | "log" | "ls-files" | "ls-remote" | "ls-tree"
            | "merge-base" | "mv" | "name-rev" | "range-diff" | "reflog" | "remote" | "replace" | "restore"
            | "rev-list" | "rev-parse" | "rm" | "shortlog" | "show" | "show-ref" | "status" | "submodule" | "tag"
            | "version" | "whatchanged" => {}
            // Pushes, ref writes and unknown commands (including aliases) need the backstop.
            _ => self.sends = true,
        }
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
    fn git_arguments_are_data_and_only_a_real_command_can_move_history() {
        let ordinary = [
            "git clone -q . ../rev-clone", "git notes list", "git hash-object README.md | cat",
            "grep -rn git src | head -3", "grep -rn 'git setup' src | head -3", "echo 'needs git installed' | cat",
            "command -v git && echo ok", "command -V git", "git notes show HEAD", "git log --grep 'git push' -- README.md", "git diff -- git",
        ];
        for call in ordinary {
            let m = Moves::of(call);
            assert!(!m.leaves(true) && !m.any(), "{call}");
        }
        assert!(Moves::of(r#"git -C "$LALA_PROJECT" commit -m 'Document git setup'"#).direct());
        for message in ["Add hooks\n\nThe git setup now works.", "Tidy setup (git hooks)", "Build; git ignores the output", "Document git push | git notes"] {
            for quote in ['\'', '"'] {
                let call = format!("git add -A && git commit -q -m {quote}{message}{quote}");
                let m = Moves::of(&call);
                assert!(m.direct() && !m.leaves(false) && m.leaves(true), "{call}");
                for next in [" && git push", "\ngit ship", "; git update-ref refs/heads/main HEAD", " && gh repo create demo --push"] {
                    let out = Moves::of(&format!("{call}{next}"));
                    assert!(out.leaves(false) && !out.direct(), "{call}{next}");
                }
            }
        }
        for call in [
            "git commit -m \"$(git push)\"", "git commit -m \"a `git push`\"", "echo $(git push) | cat",
            "sh -c 'git push'", "bash -c \"git commit -m one && git push\"", "env git push", "echo HEAD | xargs git push origin",
            "git submodule foreach 'git push'", "git rebase --exec 'git push' HEAD~2", "git -c alias.ship=push ship",
            "git clone -q . ../copy && git push", "git notes list && git up", "grep -rn git src | git send-pack origin HEAD",
        ] {
            assert!(Moves::of(call).leaves(false), "{call}");
        }
    }

    #[test]
    fn literal_messages_and_local_operations_still_have_branch_boundaries() {
        let message = "git add guide.md && git commit -q -m \"$(cat <<'NOTE'\nDocument git setup\nNOTE\n)\"";
        let commit = Moves::of(message);
        assert!(commit.direct() && !commit.leaves(false) && commit.leaves(true));
        let bisect = Moves::of("git bisect start");
        assert!(!bisect.direct() && !bisect.leaves(false) && bisect.leaves(true));
        for call in [
            "mkdir -p tools/git && ls tools/git", "sed -n '/git setup/p' guide.md | cat",
            "grep -rn 'git push' guides | sort", "grep -rn 'git push' guides | wc -l",
        ] {
            assert!(!Moves::of(call).leaves(true), "{call}");
        }
        for call in [
            &format!("{message} && git push"), "git bisect start && git commit -m next", "git bisect run git push",
            "git commit -m \"$(cat <<'END'\nText\nEND\ngit push\nEND\n)\"",
            "mkdir -p tools/git && git push", "sed -n '/git setup/p' guide.md | cat | sh",
            "grep -rn 'git push' guides | sort | sh", "grep -rn 'git push' guides | wc -l | sh",
        ] {
            let m = Moves::of(call);
            assert!(m.leaves(false) && !m.direct(), "{call}");
        }
    }

    #[test]
    fn executable_input_is_not_just_text() {
        for call in [
            "echo 'git push origin HEAD' | sh", "echo git push origin HEAD | sh",
            "printf 'git push origin HEAD' | bash", "echo 'git push origin HEAD' | cat | sh",
            "git rebase -x'git push origin HEAD:refs/heads/x' HEAD~1", "git rebase -x 'git push' HEAD~1",
            "git rebase --exec='git push' HEAD~1", "git rebase -ix'git push' HEAD~1",
        ] {
            let m = Moves::of(call);
            assert!(m.leaves(false) && !m.direct(), "{call}");
        }
        for call in [
            "echo 'git push origin HEAD' | cat", "printf 'git push' | head -1 | tee guide",
            "git commit -m 'Explain git push | sh' && git log -1 | head", "git rebase -i HEAD~3",
            "echo 'git push' || echo retry", "echo 'git push' | cat && node -v", "git status | wc -l", "git rebase -x'cargo test' HEAD~1",
        ] {
            assert!(!Moves::of(call).leaves(false), "{call}");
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
