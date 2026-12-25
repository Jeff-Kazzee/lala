//! Schedules: a message that starts a session at set times. They run while Lala is open. One that came due while it
//! was closed runs once when it opens again.
use crate::store::{self, new_id, now};
use crate::{Lala, Start, hold};
use chrono::{DateTime, Datelike, Days, Local, NaiveTime, TimeZone, Weekday};
use serde::{Deserialize, Serialize};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Weak};
use std::time::Duration;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Schedule {
    #[serde(default)]
    pub id: String,
    pub project: String,
    pub text: String,
    /// "hour", "day", "weekday" or "week"
    pub every: String,
    /// Local time, like 09:30. Every hour uses only the minutes.
    pub at: String,
    /// For "week": 0 is Monday.
    #[serde(default)]
    pub day: u32,
    #[serde(default)]
    pub on: bool,
    #[serde(default)]
    pub next: i64,
    /// The last session it started, or why it couldn't.
    #[serde(default)]
    pub last: Option<String>,
}

/// The first time after `from` that fits. A time that a clock change skips moves to the next day that has it.
pub fn next(s: &Schedule, from: DateTime<Local>) -> Result<i64, String> {
    let t = NaiveTime::parse_from_str(&s.at, "%H:%M").map_err(|_| "Write the time like 09:30.")?;
    if s.every == "hour" {
        let mut at = from.timestamp() / 60 * 60 + 60;
        while Local.timestamp_opt(at, 0).single().is_none_or(|d| d.time().format("%M").to_string() != t.format("%M").to_string()) {
            at += 60;
        }
        return Ok(at);
    }
    for n in 0..15 {
        let Some(d) = from.date_naive().checked_add_days(Days::new(n)) else { break };
        let fits = match s.every.as_str() {
            "day" => true,
            "weekday" => !matches!(d.weekday(), Weekday::Sat | Weekday::Sun),
            "week" => d.weekday().num_days_from_monday() == s.day,
            _ => return Err("Lala doesn't know that rhythm.".into()),
        };
        if let Some(at) = Local.from_local_datetime(&d.and_time(t)).earliest().filter(|a| fits && *a > from) {
            return Ok(at.timestamp());
        }
    }
    Err("That time never comes.".into())
}

impl Lala {
    fn schedule_file(&self) -> std::path::PathBuf {
        self.home.join("schedules.json")
    }

    pub fn schedules(&self) -> Vec<Schedule> {
        store::read_json(&self.schedule_file()).unwrap_or_default()
    }

    fn with_schedules<T>(&self, f: impl FnOnce(&mut Vec<Schedule>) -> Result<T, String>) -> Result<T, String> {
        let _one = hold(&self.schedule_lock);
        let mut all = self.schedules();
        let out = f(&mut all)?;
        store::write_json(&self.schedule_file(), &all)?;
        Ok(out)
    }

    pub fn save_schedule(&self, mut s: Schedule) -> Result<(), String> {
        self.project(&s.project)?;
        if s.text.trim().is_empty() {
            return Err("Say what Lala should do.".into());
        }
        s.next = next(&s, Local::now())?;
        self.with_schedules(|all| {
            match all.iter().position(|x| x.id == s.id) {
                Some(i) => all[i] = s,
                None => all.push(Schedule { id: new_id(), ..s }),
            }
            Ok(())
        })
    }

    pub fn delete_schedule(&self, id: &str) -> Result<(), String> {
        self.with_schedules(|all| {
            all.retain(|s| s.id != id);
            Ok(())
        })
    }

    /// Start whatever is due. Its next time is saved first, so a crash can't start it twice.
    pub fn tick(self: &Arc<Self>) {
        let due = self.with_schedules(|all| {
            let mut due = vec![];
            for s in all.iter_mut().filter(|s| s.on && s.next <= now() as i64) {
                match next(s, Local::now()) {
                    Ok(n) => {
                        s.next = n;
                        due.push(s.clone());
                    }
                    Err(e) => (s.on, s.last) = (false, Some(e)),
                }
            }
            Ok(due)
        }).unwrap_or_default();
        for s in due {
            let got = self.new_with(&s.project, &s.text, &Start::default());
            let _ = self.with_schedules(|all| {
                if let Some(x) = all.iter_mut().find(|x| x.id == s.id) {
                    x.last = Some(got.unwrap_or_else(|e| e));
                }
                Ok(())
            });
        }
    }

    pub fn start_clock(self: &Arc<Self>) {
        let me: Weak<Self> = Arc::downgrade(self);
        std::thread::spawn(move || {
            while let Some(m) = me.upgrade().filter(|m| !m.closing.load(Ordering::Relaxed)) {
                if m.schedule_file().is_file() {
                    m.tick();
                }
                drop(m);
                std::thread::sleep(Duration::from_secs(15));
            }
        });
    }
}

#[test]
fn schedules_find_their_next_time() {
    let from = Local.with_ymd_and_hms(2026, 12, 25, 9, 30, 20).unwrap(); // a Friday
    let s = |every: &str, at: &str, day| Schedule { id: String::new(), project: String::new(), text: String::new(), every: every.into(), at: at.into(), day, on: true, next: 0, last: None };
    let show = |x: Schedule| Local.timestamp_opt(next(&x, from).unwrap(), 0).unwrap().format("%a %H:%M:%S").to_string();
    assert_eq!(show(s("day", "10:00", 0)), "Fri 10:00:00");
    assert_eq!(show(s("day", "09:30", 0)), "Sat 09:30:00");
    assert_eq!(show(s("weekday", "09:00", 0)), "Mon 09:00:00");
    assert_eq!(show(s("week", "09:30", 4)), "Fri 09:30:00");
    assert_eq!(show(s("hour", "00:15", 0)), "Fri 10:15:00");
    assert!(next(&s("day", "9am", 0), from).is_err() && next(&s("year", "09:00", 0), from).is_err());
}
