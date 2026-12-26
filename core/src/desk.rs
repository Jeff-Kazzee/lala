//! Setup: models, thinking, skills, plugins, MCP servers, commands and sign-ins. All of it is Pi's. Lala reads it
//! and changes it through Pi's own code (assets/setup.ts), so Pi in a terminal and Lala always agree.
use crate::ensemble;
use crate::store::{self, Choice, new_id, now};
use crate::{Event, Lala, files, hold, pi, tools};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// Packages picked for Lala, each pinned to the exact files that were looked at.
const PICKS: &str = include_str!("../assets/picks.json");

/// A name that is safe as a file name and as an argument.
fn name_ok(n: &str) -> bool {
    !n.is_empty() && n.len() < 60 && n.starts_with(|c: char| c.is_ascii_alphanumeric()) && n.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)) && !n.contains("..")
}

/// The part of Pi's answer that Lala keeps: what the window needs to draw at once. The rest stays in Pi's own files, and
/// `saved` tells the window to ask for it.
fn kept(v: &Value) -> Value {
    let mut v = v.clone();
    for s in v["mcp"].as_array_mut().into_iter().flatten() {
        *s = json!({"name": s["name"], "web": s["web"], "on": s["on"]});
    }
    for r in v["resources"].as_array_mut().into_iter().flatten().filter(|r| !matches!(r["from"].as_str(), Some("" | "builtin"))) {
        r["from"] = "a plugin".into();
    }
    if let Some(o) = v.as_object_mut() {
        o.retain(|k, _| k != "packages" && k != "problem");
    }
    v["saved"] = true.into();
    v
}

impl Lala {
    /// Pi's own folder: settings, sign-ins, skills and prompts.
    pub fn pi_dir(&self) -> PathBuf {
        self.settings().pi_dir.or_else(|| std::env::var_os("PI_CODING_AGENT_DIR").map(PathBuf::from)).unwrap_or_else(|| tools::user_home().join(".pi/agent"))
    }

    fn desk(&self, project: Option<&str>, steps: &[Value], minutes: u64) -> Result<Value, String> {
        let p = project.map(|p| self.project(p)).transpose()?;
        let stop = Arc::new(AtomicBool::new(false));
        if minutes > 2 {
            *hold(&self.desk) = Some(stop.clone());
        }
        let cwd = p.as_ref().map_or_else(|| self.home.clone(), |p| PathBuf::from(&p.path));
        let spec = pi::Spec {
            role: "ask", id: "setup", cwd: cwd.clone(), extension: self.home.join("setup.ts"), trusted: p.is_some_and(|p| p.trusted), mode: "auto",
            agent_dir: self.settings().pi_dir, time: Duration::from_secs(minutes * 60), ..Default::default()
        };
        let commands: Vec<Value> = steps.iter().map(|s| {
            let mut s = s.clone();
            s["cwd"] = files::plain(&cwd).into();
            json!({"type": "prompt", "message": format!("/lala {s}")})
        }).collect();
        let quick = minutes <= 2;
        let mut on = |r: &Value| -> Option<Value> {
            let told = || serde_json::from_str::<Value>(r["statusText"].as_str().unwrap_or_default()).unwrap_or_default();
            match (r["method"].as_str()?, r["statusKey"].as_str()) {
                ("setStatus", Some("lala:open")) => self.tell(Event::Desk { what: "open", id: String::new(), body: told() }),
                ("setStatus", Some("lala:progress")) => self.tell(Event::Desk { what: "progress", id: String::new(), body: told() }),
                // Other plugins may ask something as they start. Nobody opened Setup for that.
                ("select" | "input" | "confirm" | "editor", _) if !quick => {
                    let id = new_id();
                    let title = r["title"].as_str().unwrap_or_default();
                    let body = json!({"method": r["method"], "secret": title.starts_with("secret:"), "title": title.trim_start_matches("secret:"), "text": r["message"], "hint": r["placeholder"], "options": r["options"]});
                    self.tell(Event::Desk { what: "form", id: id.clone(), body });
                    let got = self.wait_for(&id, &stop);
                    self.tell(Event::Desk { what: "done", id, body: Value::Null });
                    return Some(match got {
                        Some((true, Some(t))) => json!({"value": t}),
                        Some((yes, None)) if r["method"] == "confirm" => json!({"confirmed": yes}),
                        _ => json!({"cancelled": true}),
                    });
                }
                _ => {}
            }
            None
        };
        let got = pi::ask(&spec, &commands, &mut on, &stop);
        *hold(&self.desk) = None;
        got.map(|mut v| v.pop().unwrap_or_default())
    }

    /// Everything Setup and the model picker show, as Pi has it. Reading Pi takes a few seconds, so the last answer
    /// is kept, with its age and without what `kept` leaves out.
    pub fn look(&self, project: Option<&str>, fresh: bool) -> Result<Value, String> {
        let saved = || self.cached(&format!("pi:{}", project.unwrap_or_default())).filter(|_| !fresh).map(|(at, body)| {
            let mut v: Value = serde_json::from_str(&body).unwrap_or_default();
            v["at"] = at.into();
            v
        });
        if let Some(v) = saved() {
            return Ok(v);
        }
        let _one = hold(&self.pi_lock);
        // Someone else may have read it while this waited.
        saved().map_or_else(|| self.look_now(project), Ok)
    }

    fn look_now(&self, project: Option<&str>) -> Result<Value, String> {
        let mut v = self.desk(project, &[json!({"do": "look"})], 1)?;
        self.cache(&format!("pi:{}", project.unwrap_or_default()), &kept(&v).to_string());
        if let Some(id) = project {
            let mut b = hold(&self.book);
            let on = v["trusted"] == true;
            if let Some(p) = b.projects.iter_mut().find(|p| p.id == id).filter(|p| p.trusted != on) {
                p.trusted = on;
                store::write_json(&self.home.join("projects.json"), &b.projects)?;
            }
        }
        v["at"] = now().into();
        Ok(v)
    }

    /// Change something in Pi, then read Pi again.
    pub fn change(&self, project: Option<&str>, step: &Value) -> Result<Value, String> {
        let what = step["do"].as_str().unwrap_or_default();
        if what == "install" {
            check_pick(step["source"].as_str().unwrap_or_default())?;
        }
        let long = matches!(what, "install" | "remove" | "update" | "login");
        let _one = hold(&self.pi_lock);
        self.desk(project, std::slice::from_ref(step), if long { 15 } else { 1 })?;
        self.forget_pi();
        self.look_now(project)
    }

    /// Every project's saved answer may be out of date now.
    fn forget_pi(&self) {
        let _ = hold(&self.db).execute("DELETE FROM cache WHERE key LIKE 'pi:%'", []);
    }

    pub fn desk_answer(&self, id: &str, yes: bool, text: Option<String>) {
        hold(&self.answers).insert(id.into(), (yes, text));
        self.answered.notify_all();
    }

    pub fn desk_stop(&self) {
        if let Some(s) = &*hold(&self.desk) {
            s.store(true, Ordering::Relaxed);
        }
        self.answered.notify_all();
    }

    // ---- MCP servers: Pi's own command writes them

    fn pi_mcp(&self, args: &[&str], seconds: u64) -> Result<String, String> {
        let dir = files::plain(&self.pi_dir());
        let exe = std::env::var("LALA_PI").ok();
        let mut all: Vec<&str> = exe.iter().map(String::as_str).collect();
        all.push("mcp");
        all.extend(args);
        // Tests point LALA_PI at Pi's script, which node runs.
        tools::output_with(if exe.is_some() { "node" } else { "pi" }, &all, Some(&self.home), seconds, &[("PI_CODING_AGENT_DIR", &dir)])
    }

    /// `target` is a web address or a command line. `extra` holds KEY=VALUE lines: headers for one, environment for the other.
    pub fn add_mcp(&self, name: &str, target: &str, extra: &[String]) -> Result<(), String> {
        if !name_ok(name) {
            return Err("Use a short name made of letters, numbers and dashes.".into());
        }
        let web = target.starts_with("https://") || target.starts_with("http://");
        let words = split(target)?;
        let mut args = vec!["add", name];
        for e in extra.iter().filter(|e| !e.trim().is_empty()) {
            if !e.contains('=') {
                return Err(format!("Write it as NAME=value: {e}"));
            }
            args.extend([if web { "--header" } else { "--env" }, e.trim()]);
        }
        if web {
            args.extend(["--url", target.trim()]);
        } else {
            if words.is_empty() {
                return Err("Give a web address or a command.".into());
            }
            args.push("--");
            args.extend(words.iter().map(String::as_str));
        }
        self.pi_mcp(&args, 60)?;
        self.forget_pi();
        Ok(())
    }

    pub fn remove_mcp(&self, name: &str) -> Result<(), String> {
        if !name_ok(name) {
            return Err("There is no such server.".into());
        }
        self.pi_mcp(&["remove", name], 60)?;
        self.forget_pi();
        Ok(())
    }

    /// Connect to every server and say how it went. Pi exits with an error when one of them fails, and still prints the list.
    pub fn try_mcp(&self) -> Result<Value, String> {
        let t = self.pi_mcp(&["list", "--json"], 90)?;
        serde_json::from_str(&t).map_err(|_| "Pi sent something Lala can't read.".into())
    }

    pub fn sign_in_mcp(&self, name: &str) -> Result<(), String> {
        if !name_ok(name) {
            return Err("There is no such server.".into());
        }
        self.pi_mcp(&["login", name], 300).map(drop)
    }

    // ---- finding plugins

    pub fn picks(&self) -> Value {
        serde_json::from_str(PICKS).expect("picks.json is checked by a test")
    }

    /// Search npm for Pi packages. Nobody has checked these, and the window says so.
    pub fn find_plugins(&self, words: &str) -> Result<Vec<Value>, String> {
        let words: String = words.chars().filter(|c| c.is_alphanumeric() || " -_@/.".contains(*c)).collect();
        let t = tools::output_within("npm", &["search", "--json", "--searchlimit=30", &format!("keywords:pi-package {}", words.trim())], None, 30)?;
        let all: Vec<Value> = serde_json::from_str(&t).map_err(|_| "npm sent something Lala can't read.")?;
        Ok(all.iter().map(|p| json!({"name": p["name"], "version": p["version"], "about": p["description"], "by": p["publisher"]["username"], "date": p["date"]})).collect())
    }

    // ---- the files behind Setup, all plain text

    /// Where a piece of Setup's text lives. The names are a fixed list, so nothing else can be reached.
    fn text_file(&self, kind: &str, name: &str) -> Result<PathBuf, String> {
        let pi = self.pi_dir();
        if !name.is_empty() && kind != "project" && !(name_ok(name) && (kind != "ensemble" || ensemble::id_ok(name))) {
            return Err("Use a short name made of letters, numbers and dashes.".into());
        }
        Ok(match kind {
            "rules" => pi.join("AGENTS.md"),
            "project" => PathBuf::from(self.project(name)?.path).join("AGENTS.md"),
            "memory" => self.home.join("memory.md"),
            "hooks" => self.home.join("hooks.json"),
            "models" => pi.join("models.json"),
            "mcp" => pi.join("mcp.json"),
            "prompt" if !name.is_empty() => pi.join("prompts").join(format!("{name}.md")),
            "skill" if !name.is_empty() => pi.join("skills").join(name).join("SKILL.md"),
            "ensemble" if !name.is_empty() => self.home.join("ensembles").join(format!("{name}.toml")),
            _ => return Err("Setup doesn't have that file.".into()),
        })
    }

    pub fn text(&self, kind: &str, name: &str) -> Result<Value, String> {
        let f = self.text_file(kind, name)?;
        Ok(json!({"path": files::plain(&f), "text": std::fs::read_to_string(&f).unwrap_or_default()}))
    }

    pub fn save_text(&self, kind: &str, name: &str, was: &str, text: &str) -> Result<(), String> {
        let f = self.text_file(kind, name)?;
        if std::fs::read_to_string(&f).unwrap_or_default() != was {
            return Err("The file changed while you were editing. Copy your text, open it again and put it in.".into());
        }
        match kind {
            "hooks" | "models" | "mcp" => drop(serde_json::from_str::<Value>(text).map_err(|e| format!("That isn't valid JSON: {e}"))?),
            "ensemble" => ensemble::parse(name, text).map(drop)?,
            "skill" if !text.starts_with("---") || !text.contains("description:") => return Err("A skill starts with --- and needs a name and a description, or agents can't tell when to use it.".into()),
            _ => {}
        }
        // Follow a link instead of replacing it: people keep these files in their own repos.
        let f = f.canonicalize().unwrap_or(f);
        store::write(&f, text)?;
        self.forget_pi();
        Ok(())
    }

    /// Delete a command, a skill or an ensemble the user wrote.
    pub fn delete_text(&self, kind: &str, name: &str) -> Result<(), String> {
        if !matches!(kind, "prompt" | "skill" | "ensemble") {
            return Err("That one can't be deleted here.".into());
        }
        let f = self.text_file(kind, name)?;
        let gone = |p: &Path| std::fs::remove_file(p).map_err(|e| format!("Couldn't delete it: {e}"));
        gone(&f)?;
        if kind == "skill" {
            // The folder goes only when nothing else is in it.
            let _ = f.parent().map(std::fs::remove_dir);
        }
        self.forget_pi();
        Ok(())
    }

    pub fn ensembles(&self) -> Vec<Value> {
        let dir = self.home.join("ensembles");
        ensemble::ids(&dir).into_iter().map(|id| match ensemble::load(&dir, &id) {
            Ok(e) => {
                let m = |m: &ensemble::Member| json!({"name": m.name, "tools": m.tools, "model": m.model, "thinking": m.thinking});
                json!({"id": id, "name": e.name, "about": e.about, "rounds": e.limits.rounds, "minutes": e.limits.minutes, "tokens": e.limits.tokens, "asks": e.ask_at_end, "worker": m(&e.worker), "checker": m(&e.checker)})
            }
            Err(x) => json!({"id": id, "name": id, "problem": x}),
        }).collect()
    }

    pub fn choose_member(&self, id: &str, checker: bool, choice: &Choice) -> Result<(), String> {
        ensemble::choose(&self.home.join("ensembles"), id, checker, choice)
    }
}

/// A package from Lala's own list must still be the exact files that were picked. npm says so without installing it.
fn check_pick(source: &str) -> Result<(), String> {
    let picks: Vec<BTreeMap<String, String>> = serde_json::from_str(PICKS).unwrap_or_default();
    let Some(p) = picks.iter().find(|p| source == format!("npm:{}@{}", p["name"], p["version"])) else { return Ok(()) };
    let got = tools::output_within("npm", &["view", &format!("{}@{}", p["name"], p["version"]), "dist.integrity"], None, 30)?;
    if got.trim() == p["integrity"] { Ok(()) } else { Err("npm now has different files under this version than the ones that were picked, so Lala won't install it.".into()) }
}

/// Split a command line into words. Quotes keep words together. There is no shell, so nothing else is special.
fn split(line: &str) -> Result<Vec<String>, String> {
    let (mut out, mut word, mut quote, mut any) = (Vec::new(), String::new(), None, false);
    for c in line.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => word.push(c),
            None if c == '"' || c == '\'' => (quote, any) = (Some(c), true),
            None if c.is_whitespace() => {
                if any || !word.is_empty() {
                    out.push(std::mem::take(&mut word));
                }
                any = false;
            }
            None => word.push(c),
        }
    }
    if quote.is_some() {
        return Err("A quote in that command never closes.".into());
    }
    if any || !word.is_empty() {
        out.push(word);
    }
    Ok(out)
}

#[test]
fn command_lines_split_like_people_expect() {
    assert_eq!(split(r#"npx -y "my server" 'a b'  C:\tools\x.exe "" "#).unwrap(), ["npx", "-y", "my server", "a b", r"C:\tools\x.exe", ""]);
    assert!(split("a \"b").is_err());
    assert!(name_ok("docs-2.x") && !name_ok("../x") && !name_ok("--help") && !name_ok("a/b") && !name_ok("a..b"));
}
