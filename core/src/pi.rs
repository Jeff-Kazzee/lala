//! Pi processes, driven over Pi's RPC mode: JSON records, one per line, split on LF only.
//! `turn` runs one agent until it settles. `ask` puts a few questions to Pi and leaves.
use crate::tools;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Pi's own file and shell tools. A role gets the ones it names and no others.
const BUILT_IN: [&str; 8] = ["read", "bash", "powershell", "edit", "write", "grep", "find", "ls"];

#[derive(Default)]
pub struct Spec<'a> {
    /// "lead", "worker", "checker", or "ask" for a process that only answers questions.
    pub role: &'a str,
    pub cwd: PathBuf,
    /// Pi keeps the conversation here, so a turn can pick up after Lala itself was closed. None keeps nothing.
    pub memory: Option<PathBuf>,
    pub id: &'a str,
    pub system: String,
    pub tools: Vec<String>,
    /// Lala's own extension. Everything else Pi loads is up to Pi's settings, which Setup changes.
    pub extension: PathBuf,
    /// The project's own Pi files may load: its skills, plugins and MCP servers.
    pub trusted: bool,
    /// "ask", "auto", "plan" or "full"
    pub mode: &'a str,
    /// Commands of the user's own that run around an agent's work.
    pub hooks: PathBuf,
    /// Where agents may keep a draft without asking.
    pub drafts: PathBuf,
    /// The user's own folder, also when `cwd` is the session's copy of it.
    pub project: PathBuf,
    /// The model that judges calls in "auto", as "provider/id".
    pub judge: Option<String>,
    pub model: Option<String>,
    pub thinking: Option<String>,
    pub agent_dir: Option<PathBuf>,
    /// Working time left. Waiting for the user doesn't count.
    pub time: Duration,
    /// New tokens left (cached ones don't count).
    pub tokens: u64,
}

/// What Pi asks of Lala while a turn runs.
pub trait Host {
    fn text(&self, delta: &str);
    fn said(&self, text: &str);
    fn doing(&self, tool: &str, detail: &str);
    /// Something needs the user: {why, what, rule}.
    fn gate(&self, g: &Value) -> bool;
    /// Ask for a push of an exact set of commits. The raw command is never run.
    fn push(&self, g: &Value) -> crate::push::Command;
    /// What the user already allowed that covers {kind, text}.
    fn may(&self, call: &Value) -> Value;
    fn call(&self, name: &str, args: Value) -> String;
    /// A plugin asks the user something. The reply goes back to Pi as it is.
    fn form(&self, request: &Value) -> Value;
    /// A plugin shows something and expects no answer.
    fn show(&self, request: &Value);
    /// Something the user said that should reach the agent before it finishes.
    fn steer(&self) -> Option<(String, Vec<Value>)> {
        None
    }
}

#[derive(Debug, Default, Clone)]
pub struct Turn {
    pub text: String,
    pub input: u64,
    pub cached: u64,
    pub output: u64,
    pub cost: f64,
    pub provider: String,
    pub model: String,
    /// Paid for by a subscription instead of per token.
    pub plan: bool,
    /// How much the model had to read last time: how full this agent's memory is.
    pub context: u64,
    /// What the ChatGPT plan reported about its limits.
    pub limits: Option<Value>,
    /// What judging this agent's calls cost, one entry for each call.
    pub judged: Vec<Turn>,
    pub worked: Duration,
}

impl Turn {
    /// Count one answer of a model.
    fn add(&mut self, m: &Value, plans: &Value) {
        let n = |k: &str| m["usage"][k].as_u64().unwrap_or(0);
        self.input += n("input") + n("cacheWrite");
        self.cached += n("cacheRead");
        self.output += n("output");
        self.cost += m["usage"]["cost"]["total"].as_f64().unwrap_or(0.0);
        self.provider = m["provider"].as_str().unwrap_or_default().to_string();
        self.model = m["model"].as_str().unwrap_or_default().to_string();
        self.plan = plan_by_key(&self.provider) || plans.as_array().is_some_and(|p| p.iter().any(|x| *x == self.provider.as_str()));
    }

    /// New tokens, the judge's included.
    pub fn tokens(&self) -> u64 {
        self.input + self.output + self.judged.iter().map(Turn::tokens).sum::<u64>()
    }
}

#[derive(Debug, PartialEq)]
pub enum Fail {
    Stopped,
    OutOfTime,
    OutOfTokens,
    Broken(String),
}

/// Split only on LF. JSON strings may hold U+2028, which other line readers treat as a line end.
pub fn records(r: impl Read, mut each: impl FnMut(Value) -> bool) {
    let mut r = BufReader::new(r);
    let mut buf = Vec::new();
    while matches!(r.read_until(b'\n', &mut buf), Ok(n) if n > 0) {
        if let Ok(v) = serde_json::from_slice::<Value>(&buf)
            && !each(v)
        {
            break;
        }
        buf.clear();
    }
}

/// These plans are paid by subscription but signed in to with a key, so Pi can't tell.
pub fn plan_by_key(provider: &str) -> bool {
    matches!(provider, "github-copilot" | "kimi-coding" | "opencode-go" | "zai" | "zai-coding-cn") || provider.starts_with("qwen-token-plan") || provider.starts_with("xiaomi-token-plan")
}

/// What an agent wants to do, with every character that hides, moves or turns around the others made visible.
pub fn seen(s: &str) -> String {
    s.replace("\r\n", "\n").chars().fold(String::new(), |mut out, c| {
        let hides = matches!(c, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{e0000}'..='\u{e007f}');
        if hides || (c.is_control() && c != '\n' && c != '\t') { out += &format!("\\u{{{:x}}}", c as u32) } else { out.push(c) }
        out
    })
}

#[test]
fn nothing_hides_in_a_command() {
    assert_eq!(seen("git log\r\n\techo a"), "git log\n\techo a");
    assert_eq!(seen("ls \u{202e}x\u{200b} \u{1b}[2K\r"), "ls \\u{202e}x\\u{200b} \\u{1b}[2K\\u{d}");
}

/// Plugins write for a terminal. Take out its colour codes.
pub fn plain(s: &str) -> String {
    let (mut out, mut c) = (String::new(), s.chars().peekable());
    while let Some(x) = c.next() {
        if x == '\u{1b}' {
            if c.next_if_eq(&'[').is_some() {
                while c.next().is_some_and(|x| !('@'..='~').contains(&x)) {}
            }
        } else if x == '\n' || !x.is_control() {
            out.push(x);
        }
    }
    out.trim().to_string()
}

/// A notice for the chat. A server that is down often answers with a whole web page, which helps nobody. Of Pi's own list of
/// servers it keeps which one and what state. `/mcp` says more.
pub fn brief(s: &str) -> String {
    if s.starts_with("MCP servers need attention:") {
        return s.lines().filter_map(|l| match (l.split_once(": failed: "), l.split_once("mcp.json: ")) {
            (Some((name, _)), _) => Some(format!("{name}: failed")),
            (_, Some((folder, _))) => Some(format!("{folder}mcp.json has a mistake in it")),
            _ => (!l.starts_with(' ') || l.ends_with(": needs sign-in") || l.ends_with("(parameter names providers reject)")).then(|| l.to_string()),
        }).collect::<Vec<_>>().join("\n");
    }
    let low = s.to_ascii_lowercase();
    let mut out = match low.find("<!doctype").or_else(|| low.find("<html")) {
        Some(i) => format!("{} it sent a web page instead of an answer. {}", s[..i].trim_end(), s[i..].rsplit_once("... ").map_or("", |t| t.1)).trim().to_string(),
        None => s.to_string(),
    };
    if let Some((i, _)) = out.char_indices().nth(400) {
        out.truncate(i);
        out.push('…');
    }
    out
}

/// The file that holds an agent's memory, newest last. Pi keeps one for each folder the agent worked in.
pub fn memories(dir: &Path, id: &str) -> Vec<PathBuf> {
    let end = format!("_{id}.jsonl");
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().ends_with(&end)).collect();
    v.sort();
    v
}

/// Whether a member of the session's crew number `run` has a memory here.
pub(crate) fn met(dir: &Path, run: u32) -> bool {
    let (worker, checker) = (format!("-{run}-worker.jsonl"), format!("-{run}-checker-"));
    std::fs::read_dir(dir).into_iter().flatten().flatten().any(|f| {
        let f = f.file_name().to_string_lossy().into_owned();
        f.ends_with(&worker) || (f.contains(&checker) && f.ends_with(".jsonl"))
    })
}

/// Pi looks for a memory by folder too. When a session gets its own copy of the project the folder changes, and
/// the agent would forget everything. This finds the memory to carry over, or None when Pi will find one itself.
fn moved(dir: &Path, id: &str, cwd: &Path) -> Option<PathBuf> {
    let real = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    let all = memories(dir, id);
    let here = all.iter().any(|f| {
        let mut line = String::new();
        std::fs::File::open(f).is_ok_and(|f| BufReader::new(f).read_line(&mut line).is_ok())
            && serde_json::from_str::<Value>(&line).is_ok_and(|v| v["cwd"].as_str().is_some_and(|c| real(Path::new(c)) == real(cwd)))
    });
    if here { None } else { all.into_iter().next_back() }
}

struct Live {
    child: Child,
    stdin: Option<ChildStdin>,
    rx: Receiver<Value>,
    errors: JoinHandle<String>,
}

fn start(spec: &Spec) -> Result<Live, String> {
    let exe = std::env::var_os("LALA_PI").map(PathBuf::from).or_else(|| tools::find("pi"))
        .ok_or("Lala needs the program Pi to run agents, and can't find it. New session in the window shows how to get it.")?;
    // A .js path runs with node. That is how the tests point at one exact Pi version.
    let mut c = if exe.extension().is_some_and(|e| e == "js") {
        let mut c = tools::command(tools::find("node").ok_or("Node.js is not installed.")?);
        c.arg(exe);
        c
    } else {
        tools::command(exe)
    };
    c.args(["--mode", "rpc", "--offline", if spec.trusted { "--approve" } else { "--no-approve" }]);
    match &spec.memory {
        Some(dir) => {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            if let Some(old) = moved(dir, spec.id, &spec.cwd) {
                c.arg("--fork").arg(old);
            }
            c.args(["--session-id", spec.id]).arg("--session-dir").arg(dir);
            if !spec.system.is_empty() {
                let system = dir.join(format!("{}.md", spec.id));
                std::fs::write(&system, &spec.system).map_err(|e| e.to_string())?;
                c.arg("--append-system-prompt").arg(&system);
            }
        }
        None => {
            c.arg("--no-session");
        }
    }
    let kept: Vec<&str> = BUILT_IN.into_iter().filter(|t| !spec.tools.iter().any(|w| w == t)).collect();
    c.args(["--exclude-tools", &kept.join(",")]).env("LALA_TOOLS", spec.tools.join(","));
    c.arg("-e").arg(&spec.extension).env("LALA_MODE", spec.mode).env("LALA_HOOKS", &spec.hooks).env("LALA_DRAFTS", &spec.drafts).env("LALA_PROJECT", &spec.project).env("LALA_JUDGE", spec.judge.as_deref().unwrap_or_default());
    if let Some(m) = &spec.model {
        c.args(["--model", m]);
    }
    if let Some(t) = &spec.thinking {
        c.args(["--thinking", t]);
    }
    if let Some(d) = &spec.agent_dir {
        c.env("PI_CODING_AGENT_DIR", d);
    }
    c.current_dir(&spec.cwd)
        .env("LALA_ROLE", spec.role)
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = c.spawn().map_err(|e| format!("Couldn't start Pi: {e}"))?;
    let (tx, rx) = mpsc::channel();
    let stdout = child.stdout.take().expect("piped");
    std::thread::spawn(move || records(stdout, |v| tx.send(v).is_ok()));
    let mut stderr = child.stderr.take().expect("piped");
    let errors = std::thread::spawn(move || {
        let mut s = Vec::new();
        let _ = stderr.read_to_end(&mut s);
        String::from_utf8_lossy(&s).into_owned()
    });
    Ok(Live { stdin: child.stdin.take(), child, rx, errors })
}

impl Live {
    fn send(&mut self, v: &Value) {
        if let Some(w) = &mut self.stdin {
            let _ = w.write_all(format!("{v}\n").as_bytes()).and_then(|()| w.flush());
        }
    }

    /// Closing stdin asks Pi to finish saving and leave. Give it a moment before insisting. Returns why it broke, if it did.
    fn finish(mut self, patience: u32, broke: bool) -> String {
        drop(self.stdin.take());
        for _ in 0..patience {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        tools::kill_tree(&mut self.child);
        if !broke {
            return String::new();
        }
        let all = self.errors.join().unwrap_or_default();
        let last = all.lines().rfind(|l| !l.trim().is_empty()).unwrap_or_default().to_string();
        format!("Pi stopped early. {last}")
    }
}

/// Send commands one after the other and collect what they return. `on` sees everything Pi shows or asks on the way
/// and may answer it. A prompt here is always one for Lala's own `/lala` command, which answers with a status.
pub fn ask(spec: &Spec, commands: &[Value], on: &mut dyn FnMut(&Value) -> Option<Value>, stop: &AtomicBool) -> Result<Vec<Value>, String> {
    let mut live = start(spec)?;
    let (mut out, start, mut waited) = (Vec::new(), Instant::now(), Duration::ZERO);
    let end = loop {
        let Some(next) = commands.get(out.len()) else { break Ok(()) };
        let (mut next, prompt) = (next.clone(), next["type"] == "prompt");
        next["id"] = out.len().to_string().into();
        live.send(&next);
        let got = loop {
            if stop.load(Ordering::Relaxed) {
                break Err("Stopped.".to_string());
            }
            if start.elapsed().saturating_sub(waited) > spec.time {
                break Err("Pi took too long to answer.".to_string());
            }
            match live.rx.recv_timeout(Duration::from_millis(100)) {
                Ok(v) if v["type"] == "response" && v["id"] == next["id"] => {
                    if v["success"] == false {
                        break Err(v["error"].as_str().unwrap_or("Pi said no.").to_string());
                    }
                    if !prompt {
                        break Ok(v["data"].clone());
                    }
                }
                Ok(v) if v["statusKey"] == "lala:answer" && prompt => {
                    let a: Value = serde_json::from_str(v["statusText"].as_str().unwrap_or_default()).unwrap_or_default();
                    break a["error"].as_str().map_or(Ok(a["ok"].clone()), |e| Err(e.to_string()));
                }
                Ok(v) if v["type"] == "extension_ui_request" => {
                    let t = Instant::now();
                    let reply = on(&v);
                    waited += t.elapsed();
                    if matches!(v["method"].as_str(), Some("select" | "confirm" | "input" | "editor")) {
                        let mut r = json!({"type": "extension_ui_response", "id": v["id"]});
                        r.as_object_mut().expect("object").extend(reply.unwrap_or_else(|| json!({"cancelled": true})).as_object().expect("object").clone());
                        live.send(&r);
                    }
                }
                Ok(_) | Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break Err(String::new()),
            }
        };
        match got {
            Ok(v) => out.push(v),
            Err(e) => break Err(e),
        }
    };
    let broke = end.as_ref().is_err_and(String::is_empty);
    let why = live.finish(if end.is_ok() { 50 } else { 5 }, broke);
    end.map(|()| out).map_err(|e| if e.is_empty() { why } else { e })
}

/// `pictures` are ready to send: {type, data, mimeType}.
pub fn turn(spec: &Spec, prompt: &str, pictures: &[Value], host: &dyn Host, stop: &AtomicBool) -> (Turn, Result<(), Fail>) {
    let mut out = Turn::default();
    let end = run(spec, prompt, pictures, host, stop, &mut out);
    (out, end)
}

fn run(spec: &Spec, prompt: &str, pictures: &[Value], host: &dyn Host, stop: &AtomicBool, out: &mut Turn) -> Result<(), Fail> {
    let mut live = start(spec).map_err(Fail::Broken)?;
    let mut first = json!({"id": "go", "type": "prompt", "message": prompt});
    if !pictures.is_empty() {
        first["images"] = pictures.into();
    }
    live.send(&first);
    let start = Instant::now();
    let mut waited = Duration::ZERO;
    let mut plans = Value::Null;
    // Only the matching, successful shell call can set an upstream. On cancellation,
    // failure or end of turn the pending setting is discarded.
    let mut tracking = std::collections::HashMap::<String, crate::push::Tracking>::new();
    let mut failed: Option<String> = None;
    // A plugin's command answers without a run, but it may start one just after.
    let mut handled: Option<Instant> = None;
    let end = loop {
        if stop.load(Ordering::Relaxed) {
            break Err(Fail::Stopped);
        }
        if start.elapsed().saturating_sub(waited) > spec.time {
            break Err(Fail::OutOfTime);
        }
        if out.tokens() > spec.tokens {
            break Err(Fail::OutOfTokens);
        }
        if handled.is_some_and(|t| t.elapsed() > Duration::from_millis(700)) {
            break Ok(());
        }
        if let Some((text, pictures)) = host.steer() {
            let mut m = json!({"type": "steer", "message": text});
            if !pictures.is_empty() {
                m["images"] = pictures.into();
            }
            live.send(&m);
        }
        let v = match live.rx.recv_timeout(Duration::from_millis(150)) {
            Ok(v) => v,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break Err(Fail::Broken(String::new())),
        };
        let s = |k: &str| v[k].as_str().unwrap_or_default();
        match s("type") {
            "response" if v["success"] == false => break Err(Fail::Broken(s("error").to_string())),
            "response" if v["data"]["disposition"] == "handled" => handled = Some(Instant::now()),
            "agent_start" => handled = None,
            "message_update" if v["assistantMessageEvent"]["type"] == "text_delta" => {
                host.text(v["assistantMessageEvent"]["delta"].as_str().unwrap_or_default());
            }
            "message_end" if v["message"]["role"] == "assistant" => {
                let m = &v["message"];
                let n = |k: &str| m["usage"][k].as_u64().unwrap_or(0);
                out.add(m, &plans);
                let full = n("input") + n("cacheWrite") + n("cacheRead") + n("output");
                if full > 0 {
                    out.context = full;
                }
                failed = (m["stopReason"] == "error").then(|| m["errorMessage"].as_str().unwrap_or("The model stopped with an error.").to_string());
                let t: String = m["content"].as_array().into_iter().flatten().filter_map(|p| p["text"].as_str()).collect();
                if !t.trim().is_empty() {
                    out.text = t.trim().to_string();
                    host.said(&out.text);
                }
            }
            "tool_execution_end" => {
                if let Some(track) = tracking.remove(s("toolCallId"))
                    && matches!(s("toolName"), "bash" | "powershell") && v["isError"] == false
                    && let Err(note) = track.set(&spec.cwd)
                {
                    host.show(&json!({ "method": "notify", "message": note }));
                }
            }
            "tool_execution_start" => {
                let a = &v["args"];
                let d = ["command", "path", "pattern"].iter().find_map(|k| a[*k].as_str()).unwrap_or_default();
                host.doing(s("toolName"), d);
            }
            "extension_ui_request" => {
                let t = Instant::now();
                let told = || serde_json::from_str::<Value>(s("statusText")).unwrap_or_default();
                let reply = match (s("method"), s("title")) {
                    ("confirm", "lala:gate") => {
                        json!({"confirmed": host.gate(&serde_json::from_str(s("message")).unwrap_or_default())})
                    }
                    ("input", "lala:push") => {
                        let call: Value = serde_json::from_str(s("placeholder")).unwrap_or_default();
                        let reply = match host.push(&call) {
                            Ok((command, track)) => {
                                if let Some(track) = track && let Some(id) = call["toolCallId"].as_str().filter(|id| !id.is_empty()) {
                                    tracking.insert(id.into(), track);
                                }
                                json!({ "command": command })
                            }
                            Err(no) => json!({ "no": no }),
                        };
                        json!({"value": reply.to_string()})
                    }
                    ("input", "lala:may") => json!({"value": host.may(&serde_json::from_str(s("placeholder")).unwrap_or_default()).to_string()}),
                    ("input", title) if title.starts_with("lala:") => {
                        json!({"value": host.call(&title[5..], serde_json::from_str(s("placeholder")).unwrap_or_default())})
                    }
                    ("confirm" | "input" | "select" | "editor", _) => host.form(&v),
                    ("setStatus", _) if s("statusKey") == "lala:facts" => {
                        plans = told()["plans"].clone();
                        continue;
                    }
                    ("setStatus", _) if s("statusKey") == "lala:judged" => {
                        let mut t = Turn::default();
                        t.add(&told(), &plans);
                        out.judged.push(t);
                        continue;
                    }
                    ("setStatus", _) if s("statusKey") == "lala:limits" => {
                        out.limits = Some(told());
                        continue;
                    }
                    _ => {
                        host.show(&v);
                        continue;
                    }
                };
                waited += t.elapsed();
                // Its time ran on while the user was thinking.
                if let Some(h) = &mut handled {
                    *h = Instant::now();
                }
                let mut r = json!({"type": "extension_ui_response", "id": v["id"]});
                r.as_object_mut().expect("object").extend(reply.as_object().expect("object").clone());
                live.send(&r);
            }
            "agent_settled" => break failed.take().map_or(Ok(()), |e| Err(Fail::Broken(e))),
            _ => {}
        }
    };
    out.worked = start.elapsed().saturating_sub(waited);
    let broke = matches!(&end, Err(Fail::Broken(e)) if e.is_empty());
    let why = live.finish(if end.is_ok() { 50 } else { 5 }, broke);
    if broke { Err(Fail::Broken(why)) } else { end }
}
