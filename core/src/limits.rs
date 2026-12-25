//! What agents cost: how much of each subscription is used, and what API keys were charged. The meters come from the
//! programs the user is already signed in to. Lala never touches a sign-in, and asking costs no tokens.
use crate::store::now;
use crate::{Lala, hold, tools};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::Stdio;
use std::time::Duration;

const FRESH: u64 = 300;

/// One meter: its name, how much is used in percent, and when it starts again.
fn meter(name: &str, used: Option<f64>, resets: Option<i64>) -> Option<Value> {
    Some(json!({"name": name, "used": used?, "resets": resets}))
}

fn iso(s: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(s).ok().map(|d| d.timestamp())
}

fn span(minutes: u64) -> String {
    match minutes {
        0 => "Now".into(),
        10_080 => "This week".into(),
        m if m >= 40_000 => "This month".into(),
        m if m >= 1440 => format!("{} days", m / 1440),
        m if m >= 60 => format!("{} hours", m / 60),
        m => format!("{m} minutes"),
    }
}

/// `claude -p /usage` prints lines like "Current week (all models): 3% used · day 1 of 7 · resets Dec 31, 10am (...)".
pub fn read_claude(text: &str) -> Vec<Value> {
    text.lines().filter_map(|l| {
        let (name, rest) = l.split_once(':')?;
        let used = rest.split_once("% used")?.0.trim().parse::<f64>().ok()?;
        let when = rest.split_once("resets ").map(|(_, r)| r.split(" (").next().unwrap_or(r).trim().to_string());
        let name = name.trim().trim_start_matches("Current ").to_string();
        let name = name.chars().next().map(|c| c.to_uppercase().collect::<String>() + &name[c.len_utf8()..])?;
        Some(json!({"name": name, "used": used, "when": when}))
    }).collect()
}

fn claude() -> Result<Value, String> {
    let t = tools::output_within("claude", &["-p", "/usage", "--output-format", "json", "--setting-sources", "", "--strict-mcp-config", "--no-session-persistence"], None, 25)?;
    let v: Value = serde_json::from_str(&t).map_err(|_| "Claude Code sent something Lala can't read.")?;
    let meters = read_claude(v["result"].as_str().unwrap_or_default());
    if meters.is_empty() { Err("Claude Code shows no plan limits. It may be using an API key.".into()) } else { Ok(json!({"meters": meters})) }
}

/// The ChatGPT limits, as `codex app-server` or Pi's own answers report them.
pub fn read_chatgpt(v: &Value) -> Value {
    let one = |w: &Value| meter(&span(w["windowDurationMins"].as_u64().or(w["window_minutes"].as_u64()).unwrap_or(0)), w["usedPercent"].as_f64().or(w["used_percent"].as_f64()), w["resetsAt"].as_i64().or(w["reset_at"].as_i64()));
    let l = if v["rateLimits"].is_object() { &v["rateLimits"] } else { &v["rate_limits"] };
    let tier = l["planType"].as_str().or(v["plan_type"].as_str()).unwrap_or_default();
    let meters: Vec<Value> = [one(&l["primary"]), one(&l["secondary"])].into_iter().flatten().collect();
    json!({"tier": tier, "meters": meters})
}

fn chatgpt() -> Result<Value, String> {
    let mut c = tools::command(tools::find("codex").ok_or("codex is not installed")?);
    let mut child = c.arg("app-server").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| e.to_string())?;
    let (mut w, r) = (child.stdin.take().expect("piped"), child.stdout.take().expect("piped"));
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for l in BufReader::new(r).lines().map_while(Result::ok) {
            if let Some(v) = serde_json::from_str::<Value>(&l).ok().filter(|v| v["id"] == 2) {
                let _ = tx.send(v);
                break;
            }
        }
    });
    let lines = [
        json!({"id": 1, "method": "initialize", "params": {"clientInfo": {"name": "lala", "version": env!("CARGO_PKG_VERSION")}}}),
        json!({"method": "initialized"}),
        json!({"id": 2, "method": "account/rateLimits/read"}),
    ];
    let sent = lines.iter().try_for_each(|l| writeln!(w, "{l}")).and_then(|()| w.flush());
    let got = rx.recv_timeout(Duration::from_secs(20));
    tools::kill_tree(&mut child);
    sent.map_err(|e| e.to_string())?;
    let v = got.map_err(|_| "Codex took too long to answer.")?;
    if let Some(e) = v["error"]["message"].as_str() {
        return Err(e.into());
    }
    Ok(read_chatgpt(&v["result"]))
}

pub fn read_grok(v: &Value) -> Value {
    let name = match v["period"].as_str() { Some("weekly") => "This week", Some("monthly") => "This month", _ => "Now" };
    let meters: Vec<Value> = meter(name, v["usedPercent"].as_f64(), v["resetsAt"].as_str().and_then(iso)).into_iter().collect();
    json!({"tier": v["plan"], "meters": meters, "extra": v["payAsYouGo"]["usedCents"].as_f64().filter(|c| *c > 0.0).map(|c| c / 100.0)})
}

fn grok() -> Result<Value, String> {
    serde_json::from_str(&tools::output_within("grok", &["usage", "--json"], None, 25)?).map(|v| read_grok(&v)).map_err(|_| "Grok sent something Lala can't read.".into())
}

pub fn read_opencode(v: &Value) -> Value {
    let go = &v["data"]["go"];
    let one = |k: &str, name: &str| meter(name, go[k]["percent"].as_f64(), go[k]["resetsAt"].as_i64().map(|t| t / 1000));
    let meters: Vec<Value> = [one("rolling", "5 hours"), one("weekly", "This week"), one("monthly", "This month")].into_iter().flatten().collect();
    json!({"tier": "Go", "meters": meters})
}

fn opencode() -> Result<Value, String> {
    let v = serde_json::from_str(&tools::output_within("opencode", &["api", "GET", "/api/experimental/usage/limits"], None, 40)?).map_err(|_| "OpenCode sent something Lala can't read.")?;
    let v = read_opencode(&v);
    if v["meters"].as_array().is_some_and(Vec::is_empty) { Err("OpenCode shows no plan.".into()) } else { Ok(v) }
}

type Reader = fn() -> Result<Value, String>;
/// Its key, its name, the program that knows, how to ask it, and which of Pi's providers draw on it.
const PLANS: [(&str, &str, &str, Reader, &[&str]); 4] = [
    ("claude", "Claude", "claude", claude, &["anthropic"]),
    ("chatgpt", "ChatGPT", "codex", chatgpt, &["openai", "openai-codex"]),
    ("grok", "Grok", "grok", grok, &["xai"]),
    ("opencode", "OpenCode", "opencode", opencode, &["opencode-go", "opencode"]),
];

impl Lala {
    pub fn usage(&self, fresh: bool) -> Value {
        // What Lala's own agents used in the last 30 days, by who was paid for it.
        let since = now().saturating_sub(30 * 86_400) as i64;
        let rows: Vec<(String, bool, f64, i64)> = {
            let db = hold(&self.db);
            db.prepare("SELECT provider, plan, sum(cost), sum(input + output) FROM usage WHERE at >= ?1 GROUP BY 1, 2 ORDER BY 3 DESC")
                .and_then(|mut st| st.query_map([since], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).map(|x| x.flatten().collect())).unwrap_or_default()
        };
        let mut plans: Vec<Value> = std::thread::scope(|s| {
            let all: Vec<_> = PLANS.iter().filter(|p| tools::find(p.2).is_some()).map(|p| s.spawn(move || {
                let key = format!("plan:{}", p.0);
                let old = self.cached(&key).and_then(|(at, b)| Some((at, serde_json::from_str::<Value>(&b).ok()?)));
                if let Some((at, v)) = &old && !fresh && now().saturating_sub(*at) < FRESH {
                    let mut v = v.clone();
                    v["at"] = (*at).into();
                    return v;
                }
                match (p.3)() {
                    Ok(mut v) => {
                        (v["name"], v["key"]) = (p.1.into(), p.0.into());
                        self.cache(&key, &v.to_string());
                        v["at"] = now().into();
                        v
                    }
                    // An older reading is better than none, as long as its age is on it.
                    Err(e) => {
                        let mut v = old.map_or_else(|| json!({"name": p.1, "key": p.0, "meters": []}), |(at, mut v)| { v["at"] = at.into(); v });
                        v["problem"] = e.into();
                        v
                    }
                }
            })).collect();
            all.into_iter().filter_map(|h| h.join().ok()).collect()
        });
        // Pi reports the ChatGPT limits with every answer, so codex isn't needed to know them.
        if !plans.iter().any(|p| p["key"] == "chatgpt" && p["problem"].is_null())
            && let Some((at, b)) = self.cached("limits:chatgpt")
        {
            let mut v = read_chatgpt(&serde_json::from_str(&b).unwrap_or_default());
            (v["name"], v["key"], v["at"]) = ("ChatGPT".into(), "chatgpt".into(), at.into());
            plans.retain(|p| p["key"] != "chatgpt");
            plans.insert(plans.len().min(1), v);
        }
        // A plan Lala used that has no meter anywhere still belongs on the list.
        for (p, _, _, tokens) in rows.iter().filter(|r| r.1) {
            if !PLANS.iter().any(|x| x.4.contains(&p.as_str()) && plans.iter().any(|y| y["key"] == x.0)) {
                plans.push(json!({"name": p, "key": p, "meters": [], "tokens": tokens}));
            }
        }
        let keys: Vec<Value> = rows.iter().filter(|r| !r.1).map(|(p, _, cost, tokens)| json!({"provider": p, "cost": cost, "tokens": tokens})).collect();
        json!({"plans": plans, "keys": keys, "total": rows.iter().filter(|r| !r.1).map(|r| r.2).fold(0.0, |a, b| a + b)})
    }
}
