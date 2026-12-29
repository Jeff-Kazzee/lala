//! Lala in a terminal. It uses the same folder and the same rules as the window.
use lala_core::store::Kind;
use lala_core::{Lala, default_home, tools};
use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

const HELP: &str = "\
lala check                              see whether Pi, git and gh are ready
lala new <folder> \"<what you want>\"     talk to the lead about a project
lala run <folder> <ensemble> \"<task>\"   send one ensemble, for example build
lala say <session> \"<message>\"          carry on with a session
lala open <session>                     come back to a session and answer what it asked
lala list                               show sessions
lala usage                              show how much of your plans is used, and what API keys cost

Lala keeps everything in ~/Lala. Set LALA_HOME to use another folder.";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    if let Err(e) = go(&a) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn go(a: &[&str]) -> Result<(), String> {
    if a == ["check"] {
        for (name, why) in [("pi", "runs the agents"), ("git", "gives each session its own copy"), ("gh", "shows issues and pull requests")] {
            match tools::output(name, &["--version"], None) {
                Ok(v) => println!("ok       {name}  {}", v.lines().next().unwrap_or_default()),
                Err(e) => println!("missing  {name}  {e} It {why}."),
            }
        }
        return Ok(());
    }
    if !matches!(a, ["new", _, _] | ["run", _, _, _] | ["say", _, _] | ["open", _] | ["list"] | ["usage"]) {
        println!("{HELP}");
        return if a.is_empty() || a == ["help"] || a == ["--help"] { Ok(()) } else { Err("\nI didn't understand that.".into()) };
    }
    let m = Lala::open(&default_home())?;
    let id = match a {
        ["new", dir, text] => m.new_session(&m.add_project(Path::new(dir))?.id, text)?,
        ["run", dir, kind, task] => m.new_run(&m.add_project(Path::new(dir))?.id, kind, task)?,
        ["say", id, text] => {
            m.say(id, text)?;
            id.to_string()
        }
        ["open", id] => {
            m.session(id)?;
            m.resume();
            id.to_string()
        }
        ["list"] => {
            for s in m.view().sessions {
                println!("{:<44} {:<8} {}", s.session.id, if s.session.settled { "settled" } else { s.state }, s.session.title);
            }
            return Ok(());
        }
        _ => {
            let u = m.usage(false);
            for p in u["plans"].as_array().into_iter().flatten() {
                println!("{}", p["name"].as_str().unwrap_or_default());
                for x in p["meters"].as_array().into_iter().flatten() {
                    println!("  {:<24} {:>3.0}% used", x["name"].as_str().unwrap_or_default(), x["used"].as_f64().unwrap_or(0.0));
                }
                if let Some(e) = p["problem"].as_str() {
                    println!("  {e}");
                }
            }
            println!("API keys, last 30 days    ${:.2}", u["total"].as_f64().unwrap_or(0.0));
            for p in u["keys"].as_array().into_iter().flatten() {
                println!("  {:<24} ${:.2}", p["provider"].as_str().unwrap_or_default(), p["cost"].as_f64().unwrap_or(0.0));
            }
            return Ok(());
        }
    };
    println!("Session {id}\n{}\n", m.dir(&id).display());
    follow(&m, &id, &mut std::io::stdin().lock())
}

fn unanswered(kind: Kind) -> &'static str {
    if kind.survives_restart() {
        "No answer. The question is saved in the session."
    } else {
        "No answer. This question was for one step and wasn't saved. If the agent tries that step again, you may be asked again."
    }
}

/// Print what happens and ask what needs asking, until nothing is running.
fn follow(m: &Arc<Lala>, id: &str, input: &mut impl BufRead) -> Result<(), String> {
    let (mut seen, mut last) = (0, String::new());
    loop {
        let quiet = !m.busy();
        let (from, all) = m.chat(id, None);
        for (i, t) in all.iter().enumerate() {
            if from + i >= seen && t.who != "you" {
                println!("{}{}\n", if t.who == "lala" { "Lala: " } else { "" }, t.text);
            }
        }
        seen = from + all.len();
        let v = m.view();
        let line = v.agents.iter().filter(|a| a.session == id && a.state == "working").map(|a| format!("{}: {}", a.name, a.doing.lines().next().unwrap_or_default())).collect::<Vec<_>>().join("   ");
        if !line.is_empty() && line != last {
            println!("  {}", line.chars().take(150).collect::<String>());
            last = line;
        }
        let s = m.session(id)?;
        if let Some(q) = s.asks.first() {
            let more = q.always.as_ref().map(|r| format!("   [a] Always allow {}", r.words())).unwrap_or_default();
            let note = if q.note.is_empty() { String::new() } else { format!("\n{}", q.note) };
            println!("\nNeeds you: {}\n{}{note}", q.q, q.why);
            // A plugin may want one of a few things, or words of the user's own.
            let own = q.field.is_some() || !q.options.is_empty();
            q.options.iter().enumerate().for_each(|(i, o)| println!("  {}  {o}", i + 1));
            match &q.field {
                Some(now) if !now.is_empty() => print!("It says now: {now}\nYour answer, or Enter to cancel: "),
                Some(_) => print!("Your answer, or Enter to cancel: "),
                None if own => print!("A number, or Enter to cancel: "),
                None => print!("[y] {}{more}   [n] {}: ", q.yes, q.no),
            }
            let _ = std::io::stdout().flush();
            let mut l = String::new();
            // No terminal to answer from: stop without guessing an answer.
            if input.read_line(&mut l).unwrap_or(0) == 0 {
                println!("\n{}", unanswered(q.kind));
                m.stop_all();
                while m.busy() {
                    std::thread::sleep(Duration::from_millis(100));
                }
                return Ok(());
            }
            println!();
            // Spaces can be part of the user's own words.
            let l = if q.field.is_some() { l.trim_end_matches(['\r', '\n']) } else { l.trim() };
            if own {
                let said = if q.field.is_some() { Some(l.to_string()) } else { l.parse::<usize>().ok().and_then(|n| q.options.get(n.checked_sub(1)?).cloned()) };
                if said.is_none() && !l.is_empty() {
                    println!("There is no {l} on the list.");
                    continue;
                }
                m.answer_with(id, &q.id, !l.is_empty(), said)?;
                continue;
            }
            match l.to_lowercase() {
                a if a.starts_with('a') && q.always.is_some() => m.always(id, &q.id)?,
                a => m.answer(id, &q.id, a.starts_with('y'))?,
            }
            continue;
        }
        if quiet {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

#[cfg(test)]
#[path = "../tests/world/mod.rs"]
mod world;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{self, asked, phase, until, world};
    use lala_core::store::Phase;

    /// The same session after Lala closed and opened again.
    fn again(w: &world::World, m: Arc<Lala>) -> Arc<Lala> {
        drop(m);
        w.open()
    }

    fn kinds(m: &Lala, id: &str) -> Vec<Kind> {
        m.session(id).unwrap().asks.iter().map(|a| a.kind).collect()
    }

    #[test]
    fn only_a_question_that_is_kept_is_called_saved() {
        let w = world();
        let m = w.open();
        let id = m.new_session(&m.add_project(&w.repo).unwrap().id, "count").unwrap();
        until(&m, &id, "the lead to rest", |m| !m.busy());
        // One of each on disk. What the next start keeps is what may be called saved.
        let all = [Kind::Gate, Kind::End, Kind::More, Kind::Lead, Kind::Plugin, Kind::Plan, Kind::Memory, Kind::Ignored];
        let file = m.dir(&id).join("session.json");
        let mut s: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        s["asks"] = all.iter().map(|k| serde_json::json!({"id": format!("{k:?}"), "kind": k, "who": "Lala", "q": "", "why": "", "yes": "", "no": "", "file": null})).collect();
        std::fs::write(&file, s.to_string()).unwrap();
        let kept = kinds(&again(&w, m), &id);
        assert_eq!(kept, [Kind::End, Kind::More, Kind::Lead, Kind::Plan, Kind::Memory, Kind::Ignored]);
        for k in all {
            assert_eq!(unanswered(k).contains("is saved"), kept.contains(&k), "{k:?}");
            assert_eq!(unanswered(k).contains("wasn't saved"), !kept.contains(&k), "{k:?}");
        }
    }

    #[test]
    fn a_decision_nobody_made_is_there_after_a_restart() {
        let w = world();
        let m = w.open();
        let id = w.run(&m, "case-cli-end");
        follow(&m, &id, &mut std::io::empty()).unwrap();
        let q = asked(&m, &id, Kind::End);
        let m = again(&w, m);
        assert_eq!(m.session(&id).unwrap().asks.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(), [q.id.as_str()]);
    }

    #[test]
    fn a_step_nobody_allowed_holds_up_no_other_session() {
        let w = world();
        let m = w.open();
        let decide = w.run(&m, "case-cli-decide");
        asked(&m, &decide, Kind::End);
        until(&m, &decide, "the crew to rest", |m| !m.busy());
        let step = w.run(&m, "push case-cli-step");
        follow(&m, &step, &mut std::io::empty()).unwrap();
        assert_eq!((phase(&m, &step), kinds(&m, &step)), (Phase::Stopped, vec![]));
        // This is `lala open decide`: nothing of the other session starts behind it, so it ends at its own question.
        let m = again(&w, m);
        m.resume();
        assert!(!m.busy(), "a session nobody opened went on");
        follow(&m, &decide, &mut std::io::empty()).unwrap();
        assert_eq!((kinds(&m, &decide), phase(&m, &step)), (vec![Kind::End], Phase::Stopped));
    }

    #[test]
    fn a_decision_nobody_made_stops_the_other_session_too() {
        let w = world();
        let m = w.open();
        let decide = w.run(&m, "case-cli-decide");
        asked(&m, &decide, Kind::End);
        until(&m, &decide, "the crew to rest", |m| !m.busy());
        let step = w.run(&m, "push case-cli-step");
        asked(&m, &step, Kind::Gate);
        m.close(); // the way the window does, so this one goes on at the next start
        let m = again(&w, m);
        m.resume();
        asked(&m, &step, Kind::Gate);
        follow(&m, &decide, &mut std::io::empty()).unwrap();
        assert_eq!((phase(&m, &step), kinds(&m, &step)), (Phase::Stopped, vec![]));
        let said = m.chat(&step, None).1.len();
        let m = again(&w, m);
        m.resume();
        until(&m, &step, "nothing to go on", |m| !m.busy());
        assert_eq!((kinds(&m, &decide), kinds(&m, &step)), (vec![Kind::End], vec![]));
        assert_eq!((phase(&m, &step), m.chat(&step, None).1.len()), (Phase::Stopped, said));
    }

    #[test]
    fn a_plugin_nobody_answered_is_not_kept() {
        let w = world();
        let plugins = w.home.with_file_name("pi").join("extensions");
        std::fs::create_dir_all(&plugins).unwrap();
        std::fs::write(plugins.join("tea.ts"), r#"export default (pi) => pi.registerCommand("tea", { description: "Tea", handler: async (_a, ctx) => { await ctx.ui.input("How many cups?"); } })"#).unwrap();
        let m = w.open();
        let id = m.new_session(&m.add_project(&w.repo).unwrap().id, "/tea").unwrap();
        asked(&m, &id, Kind::Plugin);
        follow(&m, &id, &mut std::io::empty()).unwrap();
        let m = again(&w, m);
        m.resume();
        assert!(!m.busy() && kinds(&m, &id).is_empty());
    }
}
