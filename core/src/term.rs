//! A terminal inside the window, one for each session or project. The shell runs here and its screen is kept here.
//! The window only gets rows of plain text with colours, so nothing a program prints can become part of the page.
use crate::{Event, Lala, files, hold, tools};
use portable_pty::{ChildKiller, CommandBuilder, MasterPty, PtySize, native_pty_system};
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::num::NonZeroU16;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};

const BACK: usize = 5000;

pub struct Term {
    screen: Mutex<vt100::Parser<Replies>>,
    keys: Mutex<Box<dyn Write + Send>>,
    pty: Mutex<Box<dyn MasterPty + Send>>,
    child: Mutex<Box<dyn ChildKiller + Send + Sync>>,
    /// The window has been told there is something new and hasn't looked yet.
    told: AtomicBool,
    over: AtomicBool,
}

/// What programs ask of a terminal. Windows waits for the first of these before it shows anything.
#[derive(Default)]
struct Replies {
    out: Vec<u8>,
    title: String,
}

impl vt100::Callbacks for Replies {
    fn set_window_title(&mut self, _: &mut vt100::Screen, title: &[u8]) {
        self.title = String::from_utf8_lossy(title).chars().take(80).collect();
    }

    fn unhandled_csi(&mut self, s: &mut vt100::Screen, i1: Option<u8>, _: Option<u8>, params: &[&[u16]], c: char) {
        let first = params.first().and_then(|p| p.first()).copied().unwrap_or(0);
        match (i1, first, c) {
            (None, 6, 'n') => {
                let (r, c) = s.cursor_position();
                self.out.extend(format!("\x1b[{};{}R", r + 1, c + 1).bytes());
            }
            (None, 5, 'n') => self.out.extend(b"\x1b[0n"),
            (None, 0, 'c') => self.out.extend(b"\x1b[?62;22c"),
            _ => {}
        }
    }
}

fn size(rows: u16, cols: u16) -> (NonZeroU16, NonZeroU16) {
    (NonZeroU16::new(rows.clamp(2, 300)).expect("at least 2"), NonZeroU16::new(cols.clamp(10, 500)).expect("at least 10"))
}

fn shell() -> CommandBuilder {
    if cfg!(windows) {
        let exe = tools::find("pwsh").or_else(|| tools::find("powershell"));
        return exe.map_or_else(CommandBuilder::new_default_prog, |e| {
            let mut c = CommandBuilder::new(e);
            c.arg("-NoLogo");
            c
        });
    }
    CommandBuilder::new_default_prog()
}

impl Term {
    fn open(cwd: &Path, rows: u16, cols: u16) -> Result<(Self, Box<dyn Read + Send>), String> {
        let bad = |e: &dyn std::fmt::Display| format!("Couldn't start a terminal: {e}");
        let (r, c) = size(rows, cols);
        let pair = native_pty_system().openpty(PtySize { rows: r.get(), cols: c.get(), pixel_width: 0, pixel_height: 0 }).map_err(|e| bad(&e))?;
        let mut cmd = shell();
        cmd.cwd(files::plain(cwd));
        cmd.env("PATH", tools::search_path());
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        let mut child = pair.slave.spawn_command(cmd).map_err(|e| bad(&e))?;
        drop(pair.slave);
        let read = pair.master.try_clone_reader().map_err(|e| bad(&e))?;
        let me = Self {
            screen: Mutex::new(vt100::Parser::new_with_callbacks(r, c, BACK, Replies::default())),
            keys: Mutex::new(pair.master.take_writer().map_err(|e| bad(&e))?),
            pty: Mutex::new(pair.master),
            child: Mutex::new(child.clone_killer()),
            told: AtomicBool::new(false),
            over: AtomicBool::new(false),
        };
        std::thread::spawn(move || child.wait());
        Ok((me, read))
    }

    pub fn write(&self, text: &str) -> Result<(), String> {
        let mut k = hold(&self.keys);
        k.write_all(text.as_bytes()).and_then(|()| k.flush()).map_err(|_| "This terminal has ended.".into())
    }

    pub fn resize(&self, rows: u16, cols: u16) {
        let (r, c) = size(rows, cols);
        let mut s = hold(&self.screen);
        if s.screen().size() != (r, c) {
            s.set_size(r, c);
            let _ = hold(&self.pty).resize(PtySize { rows: r.get(), cols: c.get(), pixel_width: 0, pixel_height: 0 });
        }
    }

    /// The screen as rows of runs: text, colour, background, and a letter for each style.
    pub fn view(&self, back: usize) -> Value {
        self.told.store(false, Ordering::Relaxed);
        let mut p = hold(&self.screen);
        p.screen_mut().set_scrollback(back);
        let s = p.screen();
        let (rows, cols) = s.size();
        let colour = |c: vt100::Color| match c {
            vt100::Color::Default => Value::Null,
            vt100::Color::Idx(i) => i.into(),
            vt100::Color::Rgb(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}").into(),
        };
        let lines: Vec<Vec<Value>> = (0..rows.get()).map(|r| {
            let mut runs: Vec<(String, Value, Value, String)> = vec![];
            for cell in (0..cols.get()).filter_map(|c| s.cell(r, c)).filter(|c| !c.is_wide_continuation()) {
                let style: String = [(cell.bold(), 'b'), (cell.dim(), 'd'), (cell.italic(), 'i'), (cell.underline(), 'u'), (cell.inverse(), 'v')].iter().filter(|x| x.0).map(|x| x.1).collect();
                let (f, b) = (colour(cell.fgcolor()), colour(cell.bgcolor()));
                let text = if cell.has_contents() { cell.contents() } else { " " };
                match runs.last_mut() {
                    Some(l) if l.1 == f && l.2 == b && l.3 == style => l.0.push_str(text),
                    _ => runs.push((text.into(), f, b, style)),
                }
            }
            if let Some(l) = runs.last_mut().filter(|l| l.2.is_null() && !l.3.contains(['u', 'v'])) {
                l.0.truncate(l.0.trim_end().len());
            }
            runs.into_iter().filter(|r| !r.0.is_empty()).map(|(t, f, b, st)| json!([t, f, b, st])).collect()
        }).collect();
        let at = s.scrollback();
        let cursor = (at == 0 && !s.hide_cursor()).then(|| s.cursor_position());
        json!({
            "lines": lines, "cursor": cursor, "back": at, "most": s.scrollback_len(), "cols": cols.get(), "app": s.application_cursor(), "paste": s.bracketed_paste(),
            "full": s.alternate_screen(), "title": p.callbacks().title, "over": self.over.load(Ordering::Relaxed),
        })
    }

    fn end(&self) {
        let _ = hold(&self.child).kill();
    }
}

impl Lala {
    /// `id` is a session or a project. A terminal that is already open is kept, with everything on its screen.
    pub fn term_open(self: &Arc<Self>, id: &str, rows: u16, cols: u16) -> Result<(), String> {
        if let Some(t) = hold(&self.terms).get(id).filter(|t| !t.over.load(Ordering::Relaxed)) {
            t.resize(rows, cols);
            return Ok(());
        }
        let cwd = match self.session(id) {
            Ok(s) => self.place(&s)?,
            Err(_) => PathBuf::from(self.project(id)?.path),
        };
        let (t, mut read) = Term::open(&cwd, rows, cols)?;
        let t = Arc::new(t);
        hold(&self.terms).insert(id.into(), t.clone());
        let (me, id): (Weak<Self>, String) = (Arc::downgrade(self), id.into());
        std::thread::spawn(move || {
            let mut buf = [0; 16_384];
            loop {
                let n = read.read(&mut buf).unwrap_or(0);
                if n == 0 {
                    t.over.store(true, Ordering::Relaxed);
                }
                let out = {
                    let mut s = hold(&t.screen);
                    s.process(&buf[..n]);
                    std::mem::take(&mut s.callbacks_mut().out)
                };
                if !out.is_empty() {
                    let mut k = hold(&t.keys);
                    let _ = k.write_all(&out).and_then(|()| k.flush());
                }
                let Some(m) = me.upgrade() else { break };
                if n == 0 || !t.told.swap(true, Ordering::Relaxed) {
                    m.tell(Event::Term { id: id.clone() });
                }
                if n == 0 {
                    break;
                }
            }
        });
        Ok(())
    }

    pub fn term(&self, id: &str) -> Result<Arc<Term>, String> {
        hold(&self.terms).get(id).cloned().ok_or_else(|| "This terminal has ended.".into())
    }

    pub fn term_close(&self, id: &str) {
        if let Some(t) = hold(&self.terms).remove(id) {
            t.end();
        }
    }

    pub(crate) fn close_terms(&self) {
        for t in std::mem::take(&mut *hold(&self.terms)).values() {
            t.end();
        }
    }
}
