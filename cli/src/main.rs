//! Mazu in a terminal. It uses the same folder and the same rules as the window.
use mazu_core::{Mazu, default_home, tools};
use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

const HELP: &str = "\
mazu check                              see whether Pi, git and gh are ready
mazu new <folder> \"<what you want>\"     talk to the lead about a project
mazu run <folder> <ensemble> \"<task>\"   send one ensemble, for example build
mazu say <session> \"<message>\"          carry on with a session
mazu open <session>                     come back to a session and answer what it asked
mazu list                               show sessions
mazu usage                              show how much of your plans is used, and what API keys cost

Mazu keeps everything in ~/Mazu. Set MAZU_HOME to use another folder.";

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
    let m = Mazu::open(&default_home())?;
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
    follow(&m, &id)
}

/// Print what happens and ask what needs asking, until nothing is running.
fn follow(m: &Arc<Mazu>, id: &str) -> Result<(), String> {
    let (mut seen, mut last) = (0, String::new());
    let stdin = std::io::stdin();
    loop {
        let quiet = !m.busy();
        let (from, all) = m.chat(id, None);
        for (i, t) in all.iter().enumerate() {
            if from + i >= seen && t.who != "you" {
                println!("{}{}\n", if t.who == "mazu" { "Mazu: " } else { "" }, t.text);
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
            // No terminal to answer from: leave the question open instead of guessing.
            if stdin.lock().read_line(&mut l).unwrap_or(0) == 0 {
                println!("\nNo answer. The question is saved in the session.");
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
