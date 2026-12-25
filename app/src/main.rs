#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! The window. Everything it can do is one of the commands below.
use mazu_core::store::{Message, Project};
use mazu_core::{Event, Mazu, View, default_home, files, plugins, tools};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, RunEvent, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

type Res<T> = Result<T, String>;

/// Opening can fail, for example when Mazu is already open. The window then says so.
struct Core(Res<Arc<Mazu>>);

impl Core {
    fn get(&self) -> Res<&Arc<Mazu>> {
        self.0.as_ref().map_err(Clone::clone)
    }
}

type M<'a> = State<'a, Core>;

#[tauri::command(async)]
fn view(m: M) -> Res<View> {
    Ok(m.get()?.view())
}

#[tauri::command(async)]
fn ready() -> Vec<Value> {
    [("pi", "Pi runs the agents. Get it at pi.dev, then run pi and type /login."), ("git", "Git gives each session its own copy of the project."), ("gh", "GitHub CLI shows issues and pull requests.")]
        .into_iter().filter(|(n, _)| tools::find(n).is_none() && !(*n == "pi" && std::env::var_os("MAZU_PI").is_some())).map(|(name, why)| json!({"name": name, "why": why})).collect()
}

#[tauri::command(async)]
fn chat(m: M, id: String, before: Option<usize>) -> Res<(usize, Vec<Message>)> {
    Ok(m.get()?.chat(&id, before))
}

#[tauri::command(async)]
fn add_project(app: AppHandle, m: M) -> Res<Option<Project>> {
    let Some(p) = app.dialog().file().blocking_pick_folder() else { return Ok(None) };
    let p: PathBuf = p.into_path().map_err(|e| e.to_string())?;
    m.get()?.add_project(&p).map(Some)
}

#[tauri::command(async)]
fn new_session(m: M, project: String, text: String) -> Res<String> {
    m.get()?.new_session(&project, &text)
}

#[tauri::command(async)]
fn say(m: M, id: String, text: String) -> Res<()> {
    m.get()?.say(&id, &text)
}

#[tauri::command(async)]
fn answer(m: M, id: String, ask: String, yes: bool) -> Res<()> {
    m.get()?.answer(&id, &ask, yes)
}

#[tauri::command(async)]
fn settle(m: M, id: String, on: bool) -> Res<()> {
    m.get()?.settle(&id, on)
}

#[tauri::command(async)]
fn stop(m: M, id: String) -> Res<()> {
    m.get()?.stop(&id);
    Ok(())
}

#[tauri::command(async)]
fn search(m: M, words: String) -> Res<Vec<String>> {
    Ok(m.get()?.search(&words))
}

#[tauri::command(async)]
fn list_files(m: M, id: String) -> Res<files::Listing> {
    m.get()?.files(&id)
}

#[tauri::command(async)]
fn find_files(m: M, id: String, words: String) -> Res<Vec<String>> {
    m.get()?.find_files(&id, &words)
}

#[tauri::command(async)]
fn read_file(m: M, id: String, note: bool, path: String) -> Res<files::Shown> {
    m.get()?.read(&id, note, &path)
}

#[tauri::command(async)]
fn github(m: M, kind: String, force: bool) -> Res<Value> {
    Ok(m.get()?.github(&kind, force))
}

#[tauri::command(async)]
fn usage(m: M, days: u64) -> Res<Value> {
    Ok(m.get()?.usage(days))
}

#[tauri::command(async)]
fn list_plugins(m: M) -> Res<Value> {
    let d = m.get()?.home.join("plugins");
    Ok(json!({"folder": files::plain(&d), "plugins": plugins::list(&d)}))
}

#[tauri::command(async)]
fn approve_plugin(m: M, name: String) -> Res<()> {
    plugins::approve(&m.get()?.home.join("plugins"), &name)
}

#[tauri::command(async)]
fn turn_plugin(m: M, name: String, on: bool) -> Res<()> {
    plugins::turn(&m.get()?.home.join("plugins"), &name, on)
}

/// Links open in the user's browser. Only web pages: nothing an agent writes can open a file or a program.
#[tauri::command(async)]
fn open_link(app: AppHandle, url: String) -> Res<()> {
    if !url.starts_with("https://") || url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("Only https links open from here.".into());
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

fn main() {
    let core = Mazu::open(&default_home());
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(Core(core))
        .invoke_handler(tauri::generate_handler![
            view, ready, chat, add_project, new_session, say, answer, settle, stop, search, list_files, find_files,
            read_file, github, usage, list_plugins, approve_plugin, turn_plugin, open_link
        ])
        .setup(|app| {
            if let Ok(m) = &app.state::<Core>().0 {
                let h = app.handle().clone();
                m.listen(move |e: Event| {
                    let _ = h.emit("mazu", e);
                });
                m.resume();
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Mazu's window could not start");
    app.run(|app, e| {
        if let RunEvent::Exit = e
            && let Ok(m) = &app.state::<Core>().0
        {
            m.close();
        }
    });
}
