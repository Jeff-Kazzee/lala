//! Finding and running the programs Lala relies on: Pi, git and gh.
use serde_json::{Value, json};
use std::ffi::OsStr;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

pub fn user_home() -> PathBuf {
    std::env::home_dir().unwrap_or_else(|| PathBuf::from("."))
}

/// Desktop apps often start with a short PATH, on macOS most of all. Add the usual install folders.
pub fn search_path() -> &'static OsStr {
    static P: OnceLock<std::ffi::OsString> = OnceLock::new();
    P.get_or_init(|| {
        let h = user_home();
        let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
            .map(|p| std::env::split_paths(&p).collect())
            .unwrap_or_default();
        let mut more = vec![
            h.join(".pi/agent/bin"),
            h.join(".local/bin"),
            h.join(".npm-global/bin"),
            h.join(".bun/bin"),
            h.join(".volta/bin"),
            h.join(".cargo/bin"),
            h.join(".grok/bin"),
            h.join(".opencode/bin"),
            h.join(".local/share/pi-node/current/bin"),
        ];
        if cfg!(windows) {
            for (var, tail) in [
                ("APPDATA", "npm"),
                ("LOCALAPPDATA", "pi-node\\current"),
                ("ProgramFiles", "nodejs"),
                ("ProgramFiles", "Git\\cmd"),
                ("ProgramFiles", "GitHub CLI"),
            ] {
                more.extend(std::env::var_os(var).map(|v| Path::new(&v).join(tail)));
            }
            more.push(h.join(".pi/agent/win-git-bash/cmd")); // the Git that Pi's installer brings
        } else {
            more.extend(["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin", "/bin"].map(PathBuf::from));
            // Node installed with nvm has a version in its path. Take the newest.
            let mut nvm: Vec<_> = std::fs::read_dir(h.join(".nvm/versions/node"))
                .map(|d| d.flatten().map(|e| e.path().join("bin")).collect())
                .unwrap_or_default();
            nvm.sort();
            more.extend(nvm.pop());
        }
        // Some of these may not exist yet: Pi is often installed while Lala is already open.
        for d in more {
            if !dirs.contains(&d) {
                dirs.push(d);
            }
        }
        // An empty entry means the current folder. There, or in any relative one, an agent's own file would be started as git.
        // One that can't be in a PATH goes too, or the whole list would come out empty.
        std::env::join_paths(dirs.iter().filter(|d| d.is_absolute() && std::env::join_paths([d]).is_ok())).unwrap_or_default()
    })
}

pub fn find(name: &str) -> Option<PathBuf> {
    let ends: &[&str] = if cfg!(windows) { &[".exe", ".cmd"] } else { &[""] };
    std::env::split_paths(search_path())
        .flat_map(|d| ends.iter().map(move |e| d.join(format!("{name}{e}"))))
        .find(|p| p.is_file())
}

/// What is missing, what it is for and the exact way to get it. `github` is whether a project is on GitHub, `stopped` what
/// went wrong with a Pi that is there, whatever it was.
pub fn ready(github: bool, stopped: Option<&str>) -> Vec<Value> {
    let gone = |n: &str| find(n).is_none();
    let absent = gone("pi") && std::env::var_os("LALA_PI").is_none();
    let stopped = stopped.filter(|_| !absent);
    let no_pi = absent || stopped.is_some();
    let (place, line) = if cfg!(windows) {
        ("Open the Start menu, type PowerShell and open it", "powershell -c \"irm https://pi.dev/install.ps1 | iex\"")
    } else {
        ("Open a terminal", "curl -fsSL https://pi.dev/install.sh | sh")
    };
    let mut all = Vec::new();
    if no_pi {
        let why = stopped.map(|s| format!("Pi is the program behind Lala that runs the agents. It is on this computer, but Lala can't use it. The reason: {s}"));
        all.push(json!({
            "title": stopped.map_or("Pi is missing", |_| "Pi isn't working"), "why": why.as_deref().unwrap_or("Lala is the window. Pi is the free program behind it that runs the agents, so nothing works without it."),
            "how": format!("{}{place}. Paste this line, press Enter, and say yes to what it asks:", stopped.map_or("", |_| "Press Look again first. If this stays, install Pi again. That also brings Node.js and replaces an old Pi. ")), "line": line,
            "then": "It comes from https://pi.dev. When it is done, come back and press Look again.",
        }));
    }
    // On Windows the line above brings Git too.
    if gone("git") && !(no_pi && cfg!(windows)) {
        all.push(json!({"title": "Git is missing", "why": "Git gives each session its own copy of your project, so your files stay as they are until you say yes.", "how": "Get it at https://git-scm.com/downloads, then press Look again."}));
    }
    if github && !no_pi && gone("gh") {
        all.push(json!({"title": "GitHub CLI is missing", "why": "It shows your issues and pull requests here. Everything else works without it.", "how": "Get it at https://cli.github.com, then press Look again."}));
    }
    all
}

pub fn command(program: impl AsRef<OsStr>) -> Command {
    let mut c = Command::new(program);
    c.env("PATH", search_path());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // no console window
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        c.process_group(0); // so a stop reaches everything Pi started
    }
    c
}

/// Stop a process and everything it started.
pub fn kill_tree(child: &mut Child) {
    let id = child.id().to_string();
    let _ = if cfg!(windows) {
        command("taskkill").args(["/T", "/F", "/PID", &id]).stdout(Stdio::null()).stderr(Stdio::null()).status()
    } else {
        command("kill").args(["-KILL", "--", &format!("-{id}")]).stderr(Stdio::null()).status()
    };
    let _ = child.kill();
    let _ = child.wait();
}

/// Run a short command and return what it printed, or its error as a plain sentence.
pub fn output(program: &str, args: &[&str], cwd: Option<&Path>) -> Result<String, String> {
    output_within(program, args, cwd, 120)
}

/// The same, for something that may hang.
pub fn output_within(program: &str, args: &[&str], cwd: Option<&Path>, seconds: u64) -> Result<String, String> {
    output_with(program, args, cwd, seconds, &[])
}

pub fn output_with(program: &str, args: &[&str], cwd: Option<&Path>, seconds: u64, env: &[(&str, &str)]) -> Result<String, String> {
    let (status, out, err) = ended(program, args, cwd, seconds, env, None)?;
    if !status.success() {
        return Err(said(&err));
    }
    if program == "git" && args.contains(&"-z") {
        String::from_utf8(out).map_err(|_| "Git returned a file name Lala can't display safely.".into())
    } else {
        Ok(String::from_utf8_lossy(&out).into_owned())
    }
}

/// What a command that failed has to say for itself.
fn said(err: &str) -> String {
    err.lines().find(|l| !l.trim().is_empty()).unwrap_or("It failed without saying why.").trim().to_string()
}

/// Run a command to its end, with `input` for it to read: how it ended, what it printed and what it complained about.
fn ended(program: &str, args: &[&str], cwd: Option<&Path>, seconds: u64, env: &[(&str, &str)], input: Option<Vec<u8>>) -> Result<(ExitStatus, Vec<u8>, String), String> {
    let exe = find(program).ok_or_else(|| format!("{program} is not installed, or Lala can't find it."))?;
    let mut c = command(exe);
    // Never let git or gh stop to ask a question nobody can see.
    c.args(args).stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped()).env("GIT_TERMINAL_PROMPT", "0").env("GCM_INTERACTIVE", "never").env("GH_PROMPT_DISABLED", "1").envs(env.iter().copied());
    if let Some(d) = cwd {
        c.current_dir(d);
    }
    let mut child = c.spawn().map_err(|e| format!("Couldn't start {program}: {e}"))?;
    // Write alongside the readers so a long reply cannot deadlock with the input pipe.
    let send = child.stdin.take().zip(input).map(|(mut to, t)| std::thread::spawn(move || to.write_all(&t)));
    let read = |r: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut b = Vec::new();
            if let Some(mut r) = r {
                r.read_to_end(&mut b)?;
            }
            Ok::<_, std::io::Error>(b)
        })
    };
    let out = read(child.stdout.take().map(|r| Box::new(r) as _));
    let err = read(child.stderr.take().map(|r| Box::new(r) as _));
    let start = Instant::now();
    let mut pause = 1;
    let status = loop {
        if let Some(s) = child.try_wait().map_err(|e| e.to_string())? {
            break s;
        }
        if start.elapsed().as_secs() >= seconds {
            kill_tree(&mut child);
            return Err(format!("{program} took too long to answer."));
        }
        std::thread::sleep(Duration::from_millis(pause));
        pause = (pause * 2).min(50);
    };
    if let Some(sent) = send
        && !matches!(sent.join(), Ok(Ok(()))) && matches!(status.code(), Some(0 | 1))
    {
        return Err(format!("Couldn't send all the input to {program}."));
    }
    let collect = |r: std::thread::JoinHandle<std::io::Result<Vec<u8>>>| {
        r.join().ok().and_then(Result::ok).ok_or_else(|| format!("Couldn't read all the output from {program}."))
    };
    let (out, err) = (collect(out)?, collect(err)?);
    Ok((status, out, String::from_utf8_lossy(&err).into_owned()))
}

pub fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    git_with(dir, args, &[])
}

/// Git can be set to leave new files out of its status, and to ask another program what changed. Here it always looks for
/// itself, also when it checks that a copy is clean before it removes one, or work that nobody saved would go with it.
pub fn git_with(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Result<String, String> {
    output_with("git", &[OWN, args].concat(), Some(dir), 120, env).map(|s| s.trim_end().to_string())
}

const OWN: &[&str] = &["-c", "status.showUntrackedFiles=normal", "-c", "core.fsmonitor=false"];

/// The same with something for git to read. An error has the number git ended with: for some commands 1 only means no.
pub(crate) fn git_fed(dir: &Path, args: &[&str], env: &[(&str, &str)], input: String) -> Result<String, (Option<i32>, String)> {
    let out = git_bytes(dir, args, env, input.into_bytes())?;
    String::from_utf8(out).map_err(|_| (None, "Git returned text Lala couldn't read.".into()))
}

/// Path lists in Git are byte strings separated by NUL, including on repositories
/// that otherwise use UTF-8. Preserve the bytes all the way to Git's next command.
pub(crate) fn git_bytes(dir: &Path, args: &[&str], env: &[(&str, &str)], input: Vec<u8>) -> Result<Vec<u8>, (Option<i32>, String)> {
    let (status, out, err) = ended("git", &[OWN, args].concat(), Some(dir), 120, env, Some(input)).map_err(|e| (None, e))?;
    // Git can skip unreadable paths or broken refs with only a warning. A partial
    // answer cannot serve as evidence, even with exit code 0 (or 1 for no match).
    if matches!(status.code(), Some(0 | 1)) && !err.trim().is_empty() {
        return Err((None, format!("Git couldn't confirm the full result: {}", said(&err))));
    }
    if status.success() { Ok(out) } else { Err((status.code(), said(&err))) }
}

/// Read complete NUL-terminated records only. An empty result is also valid.
pub(crate) fn records(bytes: &[u8]) -> Result<impl Iterator<Item = &[u8]>, String> {
    if !bytes.is_empty() && !bytes.ends_with(&[0]) {
        return Err("Git didn't finish listing the files.".into());
    }
    Ok(bytes.split_inclusive(|&b| b == 0).map(|r| &r[..r.len() - 1]))
}

/// owner/name for a folder whose origin is on GitHub.
pub fn github_repo(dir: &Path) -> Option<String> {
    let url = git(dir, &["remote", "get-url", "origin"]).ok()?;
    let tail = url.split_once("github.com")?.1.trim_start_matches([':', '/']);
    let mut parts = tail.trim_end_matches('/').trim_end_matches(".git").split('/');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(o), Some(n), None) if !o.is_empty() && !n.is_empty() => Some(format!("{o}/{n}")),
        _ => None,
    }
}

#[test]
fn a_program_installed_while_lala_is_open_is_found() {
    let dirs: Vec<_> = std::env::split_paths(search_path()).collect();
    assert!(dirs.contains(&user_home().join(".pi/agent/bin")), "{dirs:?}");
}
