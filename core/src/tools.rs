//! Finding and running the programs Mazu relies on: Pi, git and gh.
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;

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
        ];
        if cfg!(windows) {
            for (var, tail) in [
                ("APPDATA", "npm"),
                ("ProgramFiles", "nodejs"),
                ("ProgramFiles", "Git\\cmd"),
                ("ProgramFiles", "GitHub CLI"),
            ] {
                more.extend(std::env::var_os(var).map(|v| Path::new(&v).join(tail)));
            }
        } else {
            more.extend(["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin", "/bin"].map(PathBuf::from));
            // Node installed with nvm has a version in its path. Take the newest.
            let mut nvm: Vec<_> = std::fs::read_dir(h.join(".nvm/versions/node"))
                .map(|d| d.flatten().map(|e| e.path().join("bin")).collect())
                .unwrap_or_default();
            nvm.sort();
            more.extend(nvm.pop());
        }
        for d in more {
            if d.is_dir() && !dirs.contains(&d) {
                dirs.push(d);
            }
        }
        std::env::join_paths(dirs).unwrap_or_default()
    })
}

pub fn find(name: &str) -> Option<PathBuf> {
    let ends: &[&str] = if cfg!(windows) { &[".exe", ".cmd"] } else { &[""] };
    std::env::split_paths(search_path())
        .flat_map(|d| ends.iter().map(move |e| d.join(format!("{name}{e}"))))
        .find(|p| p.is_file())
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
    let exe = find(program).ok_or_else(|| format!("{program} is not installed, or Mazu can't find it."))?;
    let mut c = command(exe);
    // Never let git or gh stop to ask a question nobody can see.
    c.args(args).stdin(Stdio::null()).env("GIT_TERMINAL_PROMPT", "0").env("GCM_INTERACTIVE", "never").env("GH_PROMPT_DISABLED", "1");
    if let Some(d) = cwd {
        c.current_dir(d);
    }
    let o = c.output().map_err(|e| format!("Couldn't start {program}: {e}"))?;
    if o.status.success() {
        Ok(String::from_utf8_lossy(&o.stdout).into_owned())
    } else {
        let e = String::from_utf8_lossy(&o.stderr);
        Err(e.lines().find(|l| !l.trim().is_empty()).unwrap_or("It failed without saying why.").trim().to_string())
    }
}

pub fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    output("git", args, Some(dir)).map(|s| s.trim_end().to_string())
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
