//! One turn of one Pi process, driven over its RPC mode: JSON records, one per line, split on LF only.
use crate::tools;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

pub struct Spec<'a> {
    pub role: &'a str,
    pub cwd: PathBuf,
    /// Pi keeps the conversation here, so a turn can pick up after Mazu itself was closed.
    pub memory: PathBuf,
    pub id: &'a str,
    pub system: String,
    pub tools: Vec<String>,
    pub extensions: Vec<PathBuf>,
    pub model: Option<String>,
    pub agent_dir: Option<PathBuf>,
    /// Working time left. Waiting for the user doesn't count.
    pub time: Duration,
    /// New tokens left (cached ones don't count).
    pub tokens: u64,
}

/// What Pi asks of Mazu while a turn runs.
pub trait Host {
    fn text(&self, delta: &str);
    fn said(&self, text: &str);
    fn doing(&self, tool: &str, detail: &str);
    fn gate(&self, why: &str, what: &str) -> bool;
    fn call(&self, name: &str, args: Value) -> String;
}

#[derive(Debug, Default, Clone)]
pub struct Turn {
    pub text: String,
    pub input: u64,
    pub cached: u64,
    pub output: u64,
    pub cost: f64,
    pub model: String,
    pub worked: Duration,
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

pub fn turn(spec: &Spec, prompt: &str, host: &dyn Host, stop: &AtomicBool) -> (Turn, Result<(), Fail>) {
    let mut out = Turn::default();
    let end = run(spec, prompt, host, stop, &mut out);
    (out, end)
}

fn run(spec: &Spec, prompt: &str, host: &dyn Host, stop: &AtomicBool, out: &mut Turn) -> Result<(), Fail> {
    let broken = |e: String| Fail::Broken(e);
    let exe = std::env::var_os("MAZU_PI").map(PathBuf::from).or_else(|| tools::find("pi")).ok_or_else(|| {
        broken("Pi is not installed, or Mazu can't find it. Get it at pi.dev, then sign in by running pi and typing /login.".into())
    })?;
    std::fs::create_dir_all(&spec.memory).map_err(|e| broken(e.to_string()))?;
    // A .js path runs with node. That is how the tests point at one exact Pi version.
    let mut c = if exe.extension().is_some_and(|e| e == "js") {
        let mut c = tools::command(tools::find("node").ok_or_else(|| broken("Node.js is not installed.".into()))?);
        c.arg(exe);
        c
    } else {
        tools::command(exe)
    };
    let system = spec.memory.join(format!("{}.md", spec.id));
    std::fs::write(&system, &spec.system).map_err(|e| broken(e.to_string()))?;
    c.args(["--mode", "rpc", "--offline", "--no-extensions", "--no-skills", "--no-approve"])
        .args(["--session-id", spec.id, "--tools", &spec.tools.join(",")])
        .arg("--session-dir").arg(&spec.memory)
        .arg("--append-system-prompt").arg(&system);
    for e in &spec.extensions {
        c.arg("-e").arg(e);
    }
    if let Some(m) = &spec.model {
        c.args(["--model", m]);
    }
    if let Some(d) = &spec.agent_dir {
        c.env("PI_CODING_AGENT_DIR", d);
    }
    c.current_dir(&spec.cwd)
        .env("MAZU_ROLE", spec.role)
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = c.spawn().map_err(|e| broken(format!("Couldn't start Pi: {e}")))?;

    let (tx, rx) = mpsc::channel();
    let stdout = child.stdout.take().expect("piped");
    std::thread::spawn(move || records(stdout, |v| tx.send(v).is_ok()));
    let mut stderr = child.stderr.take().expect("piped");
    let errors = std::thread::spawn(move || {
        let mut s = Vec::new();
        let _ = stderr.read_to_end(&mut s);
        String::from_utf8_lossy(&s).into_owned()
    });
    let mut stdin = child.stdin.take();
    let mut send = |v: Value| {
        stdin.as_mut().is_some_and(|w| w.write_all(format!("{v}\n").as_bytes()).and_then(|()| w.flush()).is_ok())
    };

    send(json!({"id": "go", "type": "prompt", "message": prompt}));
    let start = Instant::now();
    let mut waited = Duration::ZERO;
    let mut failed: Option<String> = None;
    let end = loop {
        if stop.load(Ordering::Relaxed) {
            break Err(Fail::Stopped);
        }
        if start.elapsed().saturating_sub(waited) > spec.time {
            break Err(Fail::OutOfTime);
        }
        if out.input + out.output > spec.tokens {
            break Err(Fail::OutOfTokens);
        }
        let v = match rx.recv_timeout(Duration::from_millis(150)) {
            Ok(v) => v,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break Err(broken(String::new())),
        };
        let s = |k: &str| v[k].as_str().unwrap_or_default();
        match s("type") {
            "response" if v["success"] == false => break Err(broken(s("error").to_string())),
            "response" if v["data"]["disposition"] == "handled" => break Ok(()),
            "message_update" if v["assistantMessageEvent"]["type"] == "text_delta" => {
                host.text(v["assistantMessageEvent"]["delta"].as_str().unwrap_or_default());
            }
            "message_end" if v["message"]["role"] == "assistant" => {
                let m = &v["message"];
                let n = |k: &str| m["usage"][k].as_u64().unwrap_or(0);
                out.input += n("input") + n("cacheWrite");
                out.cached += n("cacheRead");
                out.output += n("output");
                out.cost += m["usage"]["cost"]["total"].as_f64().unwrap_or(0.0);
                out.model = m["model"].as_str().unwrap_or_default().to_string();
                failed = (m["stopReason"] == "error").then(|| m["errorMessage"].as_str().unwrap_or("The model stopped with an error.").to_string());
                let t: String = m["content"].as_array().into_iter().flatten().filter_map(|p| p["text"].as_str()).collect();
                if !t.trim().is_empty() {
                    out.text = t.trim().to_string();
                    host.said(&out.text);
                }
            }
            "tool_execution_start" => {
                let a = &v["args"];
                let d = ["command", "path", "pattern"].iter().find_map(|k| a[*k].as_str()).unwrap_or_default();
                host.doing(s("toolName"), d);
            }
            "extension_ui_request" => {
                let t = Instant::now();
                let reply = match (s("method"), s("title")) {
                    ("confirm", "mazu:gate") => {
                        let g: Value = serde_json::from_str(s("message")).unwrap_or_default();
                        json!({"confirmed": host.gate(g["why"].as_str().unwrap_or_default(), g["what"].as_str().unwrap_or_default())})
                    }
                    ("input", title) if title.starts_with("mazu:") => {
                        json!({"value": host.call(&title[5..], serde_json::from_str(s("placeholder")).unwrap_or_default())})
                    }
                    // A plugin wants an answer Mazu has no screen for yet. No is the safe one.
                    ("confirm" | "input" | "select" | "editor", _) => json!({"cancelled": true}),
                    _ => continue,
                };
                waited += t.elapsed();
                let mut r = json!({"type": "extension_ui_response", "id": v["id"]});
                r.as_object_mut().expect("object").extend(reply.as_object().expect("object").clone());
                send(r);
            }
            "agent_settled" => break failed.take().map_or(Ok(()), |e| Err(broken(e))),
            _ => {}
        }
    };
    out.worked = start.elapsed().saturating_sub(waited);
    // Closing stdin asks Pi to finish saving and leave. Give it a moment before insisting.
    drop(stdin);
    let patience = if end.is_ok() { 50 } else { 5 };
    for _ in 0..patience {
        if matches!(child.try_wait(), Ok(Some(_))) {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    tools::kill_tree(&mut child);
    match end {
        Err(Fail::Broken(e)) if e.is_empty() => {
            let all = errors.join().unwrap_or_default();
            let last: Vec<_> = all.lines().filter(|l| !l.trim().is_empty()).collect();
            Err(broken(format!("Pi stopped early. {}", last.last().unwrap_or(&""))))
        }
        e => e,
    }
}
