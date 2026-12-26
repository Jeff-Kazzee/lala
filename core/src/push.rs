//! A push is a set of exact commit ids and destination branches. The words of a
//! command can request that set, but never decide which commits the guard sees.
use crate::{Lala, guard, tools, work};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) const UNSUPPORTED: &str = "Lala can't check this way of sharing work. Use git push origin HEAD or name the branches in a push of its own. To merge into your project, use Bring into.";
const CHANGED: &str = "The work or its destination changed while Lala was checking. Nothing was sent. Check it again.";

#[derive(PartialEq, Eq)]
pub(crate) struct Push {
    remote: String,
    // Compare the effective destination after a question. Never put a URL in the question, command or log.
    url: String,
    // Destination -> (source, commit). BTreeMap keeps the order stable across checks.
    branches: BTreeMap<String, (String, String)>,
    quiet: bool,
    upstream: bool,
    all: bool,
}

fn config(dir: &Path, key: &str) -> Result<Option<String>, String> {
    // Scalar settings use Git's last value, including local overrides. A list of
    // upstream branches must still be unambiguous. Any configured refspec stops a default push.
    let get = if key.ends_with(".merge") { "--get-all" } else { "--get" };
    match tools::git_fed(dir, &["config", "-z", get, key], &[], String::new()) {
        Ok(values) => Ok(Some(values.strip_suffix('\0').filter(|v| !v.contains('\0')).ok_or(UNSUPPORTED)?.into())),
        Err((Some(1), _)) => Ok(None),
        Err(_) => Err(UNSUPPORTED.into()),
    }
}

/// Only words we can pass literally in both shells. No option, expression, pattern or substitution.
fn word(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_') && s.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-/#".contains(&c))
}

fn branch(name: &str) -> Result<&str, String> {
    let name = name.strip_prefix("refs/heads/").unwrap_or(name);
    if !word(name) || name.starts_with("refs/") || name == "HEAD" {
        return Err(UNSUPPORTED.into());
    }
    Ok(name)
}

/// A raw commit refspec cannot use Git's -u. After a successful push, set the
/// same two keys as Git, even when the fetch settings exclude this branch.
pub struct Tracking {
    from: String,
    remote: String,
    to: String,
}

impl Tracking {
    pub(crate) fn set(&self, dir: &Path) -> Result<(), &'static str> {
        for (key, value) in [("remote", self.remote.as_str()), ("merge", self.to.as_str())] {
            tools::git(dir, &["config", "--local", "--replace-all", &format!("branch.{}.{key}", self.from), value])
                .map_err(|_| "The push succeeded, but Git couldn't set the upstream branch.")?;
        }
        Ok(())
    }
}

impl Push {
    pub(crate) fn plan(dir: &Path, call: &str) -> Result<Self, String> {
        let mut words = call.split_ascii_whitespace();
        if words.next() != Some("git") || words.next() != Some("push") || call.contains(['\n', '\r']) {
            return Err(UNSUPPORTED.into());
        }
        let (mut all, mut quiet, mut upstream, mut names) = (false, false, false, vec![]);
        for w in words {
            match w {
                "--all" => all = true,
                "-q" | "--quiet" => quiet = true,
                "-u" | "--set-upstream" => upstream = true,
                _ if !w.starts_with('-') => names.push(w),
                _ => return Err(UNSUPPORTED.into()),
            }
        }
        let git = |a: &[&str]| tools::git(dir, a).map_err(|_| UNSUPPORTED);
        let head = git(&["branch", "--show-current"])?;
        let remote = match names.first() {
            Some(r) => r.to_string(),
            None => config(dir, &format!("branch.{head}.pushRemote"))?.or(config(dir, "remote.pushDefault")?)
                .or(config(dir, &format!("branch.{head}.remote"))?).unwrap_or_else(|| "origin".into()),
        };
        if !word(&remote) || remote.contains('/') || config(dir, &format!("remote.{remote}.mirror"))?.is_some_and(|v| v != "false") {
            return Err(UNSUPPORTED.into());
        }
        let url = git(&["remote", "get-url", "--push", "--all", &remote])?;
        if url.is_empty() || url.contains(['\n', '\r']) {
            return Err(UNSUPPORTED.into());
        }
        let mut branches = BTreeMap::new();
        let specs = names.get(1..).unwrap_or_default();
        if all {
            if !specs.is_empty() || upstream {
                return Err(UNSUPPORTED.into());
            }
            let heads = tools::git_fed(dir, &["for-each-ref", "--format=%(refname) %(objectname)", "refs/heads/"], &[], String::new()).map_err(|_| UNSUPPORTED)?;
            for line in heads.lines() {
                let (name, sha) = line.split_once(' ').ok_or(UNSUPPORTED)?;
                let name = branch(name)?;
                branches.insert(name.to_string(), (name.to_string(), sha.to_string()));
            }
        } else {
            let mut specs = specs.to_vec();
            if specs.is_empty() {
                // Resolve only unambiguous defaults. A configured refspec may take other branches too.
                let current = match config(dir, "push.default")?.as_deref().unwrap_or("simple") {
                    "current" => true,
                    "simple" | "upstream" => config(dir, &format!("branch.{head}.remote"))? == Some(remote.clone())
                        && config(dir, &format!("branch.{head}.merge"))? == Some(format!("refs/heads/{head}")),
                    _ => false,
                };
                if !current || config(dir, &format!("remote.{remote}.push"))?.is_some() {
                    return Err(UNSUPPORTED.into());
                }
                specs.push("HEAD");
            }
            for spec in specs {
                let (src, into) = spec.split_once(':').map_or((spec, None), |(a, b)| (a, Some(b)));
                let from = branch(if src == "HEAD" { &head } else { src })?;
                let to = branch(into.unwrap_or(from))?;
                // Git can warn about an ambiguous short name and still exit successfully.
                if src != "HEAD" && !src.starts_with("refs/heads/") {
                    let resolved = tools::git_fed(dir, &["-c", "core.warnAmbiguousRefs=true", "rev-parse", "--verify", "--symbolic-full-name", src], &[], String::new()).map_err(|_| UNSUPPORTED)?;
                    if resolved.trim_end() != format!("refs/heads/{from}") {
                        return Err(UNSUPPORTED.into());
                    }
                }
                git(&["check-ref-format", &format!("refs/heads/{to}")])?;
                let sha = git(&["--no-replace-objects", "rev-parse", "--verify", &format!("refs/heads/{from}^{{commit}}")])?;
                if branches.insert(to.to_string(), (from.to_string(), sha)).is_some() {
                    return Err(UNSUPPORTED.into());
                }
            }
        }
        if branches.is_empty() || upstream && branches.len() != 1 || branches.values().any(|(_, id)| !work::oid(id)) {
            return Err(UNSUPPORTED.into());
        }
        Ok(Self { remote, url, branches, quiet, upstream, all })
    }

    /// Only after permission to contact the remote. Unchanged destinations are omitted
    /// from BOTH the inspection and the push. A local tracking ref never counts as a receipt.
    fn outgoing(&self, dir: &Path, allowed: bool) -> Self {
        let mut branches = self.branches.clone();
        if allowed && self.all && tools::git(dir, &["remote", "get-url", "--all", &self.remote]).as_ref() == Ok(&self.url)
            && let Ok(list) = tools::git(dir, &["ls-remote", "--refs", "--heads", "--", &self.remote])
        {
            for (sha, dst) in list.lines().filter_map(|l| l.split_once("\trefs/heads/")) {
                if branches.get(dst).is_some_and(|(_, id)| id == sha) {
                    branches.remove(dst);
                }
            }
        }
        Self { branches, remote: self.remote.clone(), url: self.url.clone(), ..*self }
    }

    fn args(&self) -> Vec<String> {
        let mut args = vec!["--no-replace-objects".into(), "-c".into(), format!("remote.{}.mirror=false", self.remote), "push".into(),
            "--no-follow-tags".into(), "--recurse-submodules=no".into()];
        if self.quiet {
            args.push("--quiet".into());
        }
        args.extend(["--".into(), self.remote.clone()]);
        // ~0 makes the source a commit expression, never a branch with the same spelling as an id.
        args.extend(self.branches.iter().map(|(to, (_, sha))| format!("{sha}~0:refs/heads/{to}")));
        args
    }

    fn tracking(&self) -> Option<Tracking> {
        let (to, (from, _)) = self.branches.first_key_value()?;
        self.upstream.then(|| Tracking { from: from.clone(), remote: self.remote.clone(), to: format!("refs/heads/{to}") })
    }

    fn command(&self) -> Result<String, String> {
        if self.branches.is_empty() {
            return Ok("echo Everything up-to-date".into());
        }
        let command = format!("git {}", self.args().join(" "));
        if command.len() > 30_000 {
            return Err("Too many branches for one push. Send them in smaller groups.".into());
        }
        Ok(command)
    }

    /// The Push and Open PR buttons use the same pinned refspec, even if Git has other defaults.
    pub(crate) fn button(dir: &Path, branch: &str, checked: &work::Checked) -> Result<Self, String> {
        let push = Self::plan(dir, &format!("git push -u origin refs/heads/{branch}"))?;
        if branch != checked.branch || push.branches.get(branch).is_none_or(|(_, sha)| *sha != checked.tip) {
            return Err(CHANGED.into());
        }
        Ok(push)
    }

    pub(crate) fn send(&self, dir: &Path) -> Result<Option<&'static str>, String> {
        tools::git(dir, &self.args().iter().map(String::as_str).collect::<Vec<_>>())?;
        Ok(self.tracking().and_then(|t| t.set(dir).err()))
    }
}

pub(crate) type Command = Result<(String, Option<Tracking>), String>;

impl Lala {
    pub(crate) fn agent_push(&self, id: &str, who: &str, g: &Value, stop: &AtomicBool) -> Command {
        let check = || -> Command {
            let s = self.get(id)?;
            let own = self.own(id);
            let cwd = Path::new(g["cwd"].as_str().ok_or(UNSUPPORTED)?);
            if s.base.is_none() || cwd.canonicalize().map_err(|_| UNSUPPORTED)? != own.canonicalize().map_err(|_| UNSUPPORTED)? {
                return Err(UNSUPPORTED.into());
            }
            let call = g["what"].as_str().ok_or(UNSUPPORTED)?.trim();
            let plan = Push::plan(&own, call)?;
            let saved = g["allowed"] == true && self.allowed().iter().any(|r| r.project.as_ref().is_none_or(|p| *p == s.project)
                && r.fits(guard::What::Run, call) && (r.text == call || r.text.starts_with("git push ")));
            let outgoing = plan.outgoing(&own, saved || guard::judge_may(s.mode, g));
            let command = outgoing.command()?;
            let tips: Vec<_> = outgoing.branches.values().map(|(_, sha)| sha.clone()).collect();
            let files = self.inspect(&s, &tips).map_err(|_| "Lala couldn't check the whole history. Nothing was sent.")?;
            let warning = work::warning(&files, "this work holds").replace('`', "");
            if (!saved || !files.is_empty()) && !self.permit(id, who, g, stop, &warning) {
                return Err("The user said no. Carry on without sending it.".into());
            }
            if stop.load(Ordering::Relaxed) || plan != Push::plan(&own, call)? || files != self.inspect(&self.get(id)?, &tips).map_err(|_| CHANGED)? {
                return Err(CHANGED.into());
            }
            Ok((command, outgoing.tracking()))
        };
        check().inspect_err(|no| {
            if no == UNSUPPORTED || no == CHANGED {
                self.write_chat(id, "note", no);
            }
        })
    }
}

#[test]
fn an_upstream_push_runs_as_one_native_git_command() {
    // Pi can fall back to Windows PowerShell 5.1, where a second command joined
    // with && prevents even the push from running.
    #[cfg(windows)]
    let shells = ["powershell", "pwsh"];
    #[cfg(not(windows))]
    let shells = ["sh"];
    for shell in shells {
        if shell == "pwsh" && tools::find(shell).is_none() {
            continue;
        }
        let d = tempfile::tempdir().unwrap();
        let (here, there) = (d.path().join("work"), d.path().join("remote.git"));
        tools::git(d.path(), &["init", "-q", "-b", "topic", "work"]).unwrap();
        tools::git(d.path(), &["init", "-q", "--bare", "remote.git"]).unwrap();
        let git = |a: &[&str]| tools::git(&here, a).unwrap();
        git(&["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "one", "--allow-empty"]);
        git(&["remote", "add", "origin", there.to_str().unwrap()]);
        git(&["config", "remote.origin.fetch", "+refs/heads/main:refs/remotes/origin/main"]);
        let plan = Push::plan(&here, "git push -u origin HEAD:fix/#12").unwrap();
        let command = plan.command().unwrap();
        assert!(!command.contains("&&"));
        let flags: &[&str] = if shell == "sh" { &["-c"] } else { &["-NoProfile", "-NonInteractive", "-Command"] };
        let out = tools::command(shell).args(flags).arg(&command).current_dir(&here).output().unwrap();
        assert!(out.status.success(), "{shell}: {}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(tools::git(&there, &["rev-parse", "refs/heads/fix/#12"]).unwrap(), git(&["rev-parse", "HEAD"]));
        plan.tracking().unwrap().set(&here).unwrap();
        assert_eq!(git(&["config", "branch.topic.remote"]), "origin");
        assert_eq!(git(&["config", "branch.topic.merge"]), "refs/heads/fix/#12");
        eprintln!("{shell} sent the pinned tip and Rust set the upstream");
    }
}
