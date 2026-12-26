#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! The window. Everything it can do is one of the commands below.
use lala_core::clock::Schedule;
use lala_core::guard::Rule;
use lala_core::store::{Choice, Message, Mode, Project};
use lala_core::{Event, Lala, Settings, Start, View, default_home, files, tools, work};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, RunEvent, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

type Res<T> = Result<T, String>;

/// Opening can fail, for example when Lala is already open. The window then says so.
struct Core(Res<Arc<Lala>>);

impl Core {
    fn get(&self) -> Res<&Arc<Lala>> {
        self.0.as_ref().map_err(Clone::clone)
    }
}

type M<'a> = State<'a, Core>;

#[tauri::command(async)]
fn view(m: M) -> Res<View> {
    Ok(m.get()?.view())
}

#[tauri::command(async)]
fn ready(m: M, stopped: Option<String>) -> Vec<Value> {
    tools::ready(m.get().is_ok_and(|m| m.projects().iter().any(|p| p.repo.is_some())), stopped.as_deref())
}

#[derive(serde::Serialize)]
struct Page {
    from: usize,
    items: Vec<Message>,
    /// The user's messages this session can go back to.
    marks: Vec<usize>,
}

#[tauri::command(async)]
fn chat(m: M, id: String, before: Option<usize>) -> Res<Page> {
    let m = m.get()?;
    let (from, items) = m.chat(&id, before);
    Ok(Page { from, items, marks: m.marks(&id) })
}

#[tauri::command(async)]
fn add_project(app: AppHandle, m: M) -> Res<Option<Project>> {
    let Some(p) = app.dialog().file().blocking_pick_folder() else { return Ok(None) };
    let p: PathBuf = p.into_path().map_err(|e| e.to_string())?;
    m.get()?.add_project(&p).map(Some)
}

#[tauri::command(async)]
fn rename_project(m: M, id: String, name: String) -> Res<()> {
    m.get()?.rename_project(&id, &name)
}

#[tauri::command(async)]
fn delete_project(m: M, id: String) -> Res<()> {
    m.get()?.delete_project(&id)
}

#[tauri::command(async)]
fn new_session(m: M, project: String, text: String, start: Start) -> Res<String> {
    m.get()?.new_with(&project, &text, &start)
}

#[tauri::command(async)]
fn say(m: M, id: String, text: String, pictures: Vec<String>) -> Res<()> {
    m.get()?.say_with(&id, &text, &pictures)
}

/// A command of the user's own, typed after a "!".
#[tauri::command(async)]
fn run(m: M, id: String, line: String) -> Res<()> {
    m.get()?.run(&id, &line)
}

#[tauri::command(async)]
fn unqueue(m: M, id: String, n: usize, now: bool) -> Res<()> {
    m.get()?.unqueue(&id, n, now)
}

#[tauri::command(async)]
fn answer(m: M, id: String, ask: String, yes: bool, text: Option<String>) -> Res<()> {
    m.get()?.answer_with(&id, &ask, yes, text)
}

/// Yes, and don't ask about this again.
#[tauri::command(async)]
fn always(m: M, id: String, ask: String) -> Res<()> {
    m.get()?.always(&id, &ask)
}

#[tauri::command(async)]
fn allow(m: M, rule: Rule) -> Res<()> {
    m.get()?.allow(rule)
}

#[tauri::command(async)]
fn forbid(m: M, rule: Rule) -> Res<()> {
    m.get()?.forbid(|r| *r == rule)
}

#[tauri::command(async)]
fn choose(m: M, id: String, choice: Choice, mode: Mode) -> Res<()> {
    m.get()?.choose(&id, choice, mode)
}

#[tauri::command(async)]
fn set(m: M, settings: Settings) -> Res<()> {
    m.get()?.set(settings)
}

#[tauri::command(async)]
fn rename(m: M, id: String, title: String) -> Res<()> {
    m.get()?.rename(&id, &title)
}

#[tauri::command(async)]
fn pin(m: M, id: String, on: bool) -> Res<()> {
    m.get()?.pin(&id, on)
}

#[tauri::command(async)]
fn fork(m: M, id: String, at: Option<usize>) -> Res<String> {
    m.get()?.fork(&id, at)
}

/// Work that would be lost with these sessions: commits and files that exist nowhere else.
#[tauri::command(async)]
fn only_here(m: M, ids: Vec<String>) -> Res<(usize, usize)> {
    let m = m.get()?;
    ids.iter().try_fold((0, 0), |n, id| m.only_here(id).map(|x| (n.0 + x.0, n.1 + x.1)))
}

#[tauri::command(async)]
fn delete_session(m: M, id: String) -> Res<()> {
    m.get()?.delete(&id)
}

#[tauri::command(async)]
fn compact(m: M, id: String, words: String) -> Res<()> {
    m.get()?.compact(&id, &words)
}

/// Save the conversation as a web page, where the user says.
#[tauri::command(async)]
fn export(app: AppHandle, m: M, id: String) -> Res<bool> {
    let m = m.get()?;
    let name = format!("{}.html", m.session(&id)?.title.replace(|c: char| !c.is_alphanumeric() && c != ' ' && c != '-', ""));
    let Some(p) = app.dialog().file().set_file_name(name).add_filter("Web page", &["html"]).blocking_save_file() else { return Ok(false) };
    m.export(&id, &p.into_path().map_err(|e| e.to_string())?).map(|()| true)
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
fn save_file(m: M, id: String, note: bool, path: String, was: String, text: String) -> Res<()> {
    m.get()?.save(&id, note, &path, &was, &text)
}

#[tauri::command(async)]
fn changes(m: M, id: String) -> Res<Option<work::Changes>> {
    m.get()?.changes(&id)
}

/// The buttons under Changes. Each one is something the user clicked, never an agent.
#[tauri::command(async)]
fn prepare_share(m: M, id: String, pr: bool) -> Res<work::Share> {
    m.get()?.prepare_share(&id, pr)
}

#[tauri::command(async)]
fn git(m: M, id: String, what: String, text: String, ticket: Option<String>) -> Res<Option<String>> {
    let m = m.get()?;
    match what.as_str() {
        "commit" => m.commit(&id, &text).map(|()| None),
        "discard" => m.discard(&id, &text).map(|()| None),
        "cancel" => {
            if let Some(ticket) = ticket {
                m.cancel_share(&id, &ticket);
            }
            Ok(None)
        }
        "push" | "pr" => {
            let ticket = ticket.as_deref().ok_or("Check the branch before sharing it.")?;
            m.share(&id, (what == "pr").then_some(text.as_str()), Some(ticket))
        }
        "merge" => m.merge(&id).map(|()| None),
        _ => Err("Lala doesn't know that step.".into()),
    }
}

#[tauri::command(async)]
fn github(m: M, kind: String, force: bool) -> Res<Value> {
    Ok(m.get()?.github(&kind, force))
}

#[tauri::command(async)]
fn usage(m: M, fresh: bool) -> Res<Value> {
    Ok(m.get()?.usage(fresh))
}

// ---- Setup: Pi's own settings, and the files behind them

#[tauri::command(async)]
fn look(m: M, project: Option<String>, fresh: bool) -> Res<Value> {
    m.get()?.look(project.as_deref(), fresh)
}

#[tauri::command(async)]
fn change(m: M, project: Option<String>, step: Value) -> Res<Value> {
    m.get()?.change(project.as_deref(), &step)
}

#[tauri::command(async)]
fn desk_answer(m: M, id: String, yes: bool, text: Option<String>) -> Res<()> {
    m.get()?.desk_answer(&id, yes, text);
    Ok(())
}

#[tauri::command(async)]
fn desk_stop(m: M) -> Res<()> {
    m.get()?.desk_stop();
    Ok(())
}

#[tauri::command(async)]
fn add_mcp(m: M, name: String, target: String, extra: Vec<String>) -> Res<()> {
    m.get()?.add_mcp(&name, &target, &extra)
}

#[tauri::command(async)]
fn remove_mcp(m: M, name: String) -> Res<()> {
    m.get()?.remove_mcp(&name)
}

#[tauri::command(async)]
fn try_mcp(m: M) -> Res<Value> {
    m.get()?.try_mcp()
}

#[tauri::command(async)]
fn sign_in_mcp(m: M, name: String) -> Res<()> {
    m.get()?.sign_in_mcp(&name)
}

#[tauri::command(async)]
fn find_plugins(m: M, words: String) -> Res<Vec<Value>> {
    m.get()?.find_plugins(&words)
}

#[tauri::command(async)]
fn text(m: M, kind: String, name: String) -> Res<Value> {
    m.get()?.text(&kind, &name)
}

#[tauri::command(async)]
fn save_text(m: M, kind: String, name: String, was: String, text: String) -> Res<()> {
    m.get()?.save_text(&kind, &name, &was, &text)
}

#[tauri::command(async)]
fn delete_text(m: M, kind: String, name: String) -> Res<()> {
    m.get()?.delete_text(&kind, &name)
}

/// What Setup shows of Lala's own: ensembles, schedules, picked plugins and copies on disk.
#[tauri::command(async)]
fn own(m: M) -> Res<Value> {
    let m = m.get()?;
    Ok(json!({"ensembles": m.ensembles(), "schedules": m.schedules(), "picks": m.picks(), "copies": m.copies(), "allowed": m.allowed(), "home": files::plain(&m.home)}))
}

#[tauri::command(async)]
fn choose_member(m: M, id: String, checker: bool, choice: Choice) -> Res<()> {
    m.get()?.choose_member(&id, checker, &choice)
}

#[tauri::command(async)]
fn save_schedule(m: M, schedule: Schedule) -> Res<()> {
    m.get()?.save_schedule(schedule)
}

#[tauri::command(async)]
fn delete_schedule(m: M, id: String) -> Res<()> {
    m.get()?.delete_schedule(&id)
}

#[tauri::command(async)]
fn drop_copy(m: M, id: String) -> Res<()> {
    m.get()?.drop_copy(&id)
}

// ---- the terminal

#[tauri::command(async)]
fn term_open(m: M, id: String, rows: u16, cols: u16) -> Res<()> {
    m.get()?.term_open(&id, rows, cols)
}

#[tauri::command(async)]
fn term_view(m: M, id: String, back: usize) -> Res<Value> {
    Ok(m.get()?.term(&id)?.view(back))
}

/// In order, or fast typing would arrive shuffled. So this one is not async.
#[tauri::command]
fn term_write(m: M, id: String, text: String) -> Res<()> {
    m.get()?.term(&id)?.write(&text)
}

#[tauri::command(async)]
fn term_size(m: M, id: String, rows: u16, cols: u16) -> Res<()> {
    m.get()?.term(&id)?.resize(rows, cols);
    Ok(())
}

#[tauri::command(async)]
fn term_close(m: M, id: String) -> Res<()> {
    m.get()?.term_close(&id);
    Ok(())
}

/// Links open in the user's browser. Only web pages: nothing an agent writes can open a file or a program.
#[tauri::command(async)]
fn open_link(app: AppHandle, url: String) -> Res<()> {
    if !url.starts_with("https://") || url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("Only https links open from here.".into());
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

/// dev/measure.mjs sets LALA_TIMING to a file. Then the opening is skipped, and the time at which the window can be used
/// is written there.
#[tauri::command]
fn usable() {
    if let (Some(to), Ok(now)) = (std::env::var_os("LALA_TIMING"), std::time::UNIX_EPOCH.elapsed()) {
        let _ = std::fs::write(to, now.as_millis().to_string());
    }
}

/// When a process crashes, Linux first writes out its memory for a crash report, and until that is done nobody hears that it
/// ended. For the page that can take a minute. So leave its memory out. Only the page's: what agents and the terminal start
/// keeps its own.
#[cfg(target_os = "linux")]
fn end_at_once() {
    let me = std::process::id().to_string();
    for p in std::fs::read_dir("/proc").into_iter().flatten().flatten().map(|e| e.path()) {
        // "1 (name) state parent ...", and the name is cut after 15 letters
        let page = std::fs::read_to_string(p.join("stat")).is_ok_and(|s| s.split_once(" (WebKitWebProces) ").is_some_and(|(_, rest)| rest.split(' ').nth(1) == Some(&me)));
        if page {
            let _ = std::fs::write(p.join("coredump_filter"), "0");
        }
    }
}

/// WebKit draws the page in a process of its own. When that one ends, the window keeps its last picture and nothing in it
/// works any more. So the page is loaded again. The core and the agents never stopped.
#[cfg(target_os = "linux")]
fn come_back(app: &AppHandle) -> tauri::Result<()> {
    use std::time::{Duration, Instant};
    use tauri_plugin_dialog::MessageDialogButtons;
    use webkit2gtk::{LoadEvent, WebViewExt};
    let app = app.clone();
    let load = |app: &AppHandle| {
        if let (Some(w), Ok(url)) = (app.get_webview_window("main"), "tauri://localhost/#back".parse()) {
            let _ = w.navigate(url);
        }
    };
    let ends = std::cell::Cell::new(Vec::new());
    app.get_webview_window("main").ok_or(tauri::Error::WindowNotFound)?.with_webview(move |w| {
        w.inner().connect_load_changed(|_, now| {
            if now == LoadEvent::Committed {
                end_at_once();
            }
        });
        w.inner().connect_web_process_terminated(move |_, _| {
            // A sign-in in Setup may be waiting for an answer that only the lost page could give.
            if let Ok(m) = &app.state::<Core>().0 {
                m.desk_stop();
            }
            let mut lately: Vec<Instant> = ends.take();
            lately.retain(|t| t.elapsed() < Duration::from_secs(120));
            lately.push(Instant::now());
            if lately.len() < 4 {
                ends.set(lately);
                return load(&app);
            }
            let again = app.clone();
            app.dialog()
                .message("It stopped four times in two minutes. Your work is kept, and agents keep working. If trying again doesn't help, close Lala and open it again.")
                .title("Lala's window keeps stopping")
                .buttons(MessageDialogButtons::OkCustom("Try again".into()))
                .show(move |_| load(&again));
        });
    })
}

fn main() {
    // Links and file dialogs start programs by this process's own PATH.
    // SAFETY: nothing else runs yet that could read it at the same time.
    unsafe { std::env::set_var("PATH", tools::search_path()) };
    let core = Lala::open(&default_home());
    let mut app = tauri::Builder::default();
    if std::env::var_os("LALA_TIMING").is_some() {
        app = app.append_invoke_initialization_script("window.timing = true;");
    }
    let app = app
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .manage(Core(core))
        .invoke_handler(tauri::generate_handler![
            view, ready, chat, add_project, rename_project, delete_project, new_session, say, run, unqueue, answer, always, allow, forbid, choose, set,
            rename, pin, fork, only_here, delete_session, compact, export, settle, stop, search, list_files, find_files, read_file,
            save_file, changes, prepare_share, git, github, usage, look, change, desk_answer, desk_stop, add_mcp, remove_mcp, try_mcp, sign_in_mcp,
            find_plugins, text, save_text, delete_text, own, choose_member, save_schedule, delete_schedule, drop_copy, term_open,
            term_view, term_write, term_size, term_close, open_link, usable
        ])
        .setup(|app| {
            #[cfg(target_os = "linux")]
            come_back(app.handle())?;
            if let Ok(m) = &app.state::<Core>().0 {
                let h = app.handle().clone();
                m.listen(move |e: Event| {
                    if let Event::Notice { title, text, .. } = &e {
                        let seen = h.get_webview_window("main").is_some_and(|w| w.is_focused().unwrap_or(false));
                        let wanted = h.state::<Core>().0.as_ref().is_ok_and(|m| m.settings().notify);
                        if !seen && wanted {
                            let _ = h.notification().builder().title(title).body(text).show();
                        }
                    }
                    let _ = h.emit("lala", e);
                });
                m.resume();
                m.start_clock();
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Lala's window could not start");
    app.run(|app, e| {
        if let RunEvent::Exit = e
            && let Ok(m) = &app.state::<Core>().0
        {
            m.close();
        }
    });
}
