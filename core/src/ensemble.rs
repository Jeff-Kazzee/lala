//! An ensemble is a worker, a checker and their limits, written in a small file people can edit.
use crate::store::{Choice, Named};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Ensemble {
    pub name: String,
    pub about: String,
    pub steps: [String; 3],
    pub ask_at_end: bool,
    pub limits: Limits,
    pub worker: Member,
    pub checker: Member,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    pub rounds: u32,
    pub minutes: u64,
    pub tokens: u64,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Member {
    pub name: String,
    /// The name in the file. `name` is what the user sees, which may be one of their theme's.
    #[serde(skip)]
    pub role: String,
    pub tools: Vec<String>,
    pub prompt: String,
    /// provider/model. Leave it out to use the session's, which starts as Pi's own default.
    pub model: Option<String>,
    /// off, minimal, low, medium, high, xhigh or max
    pub thinking: Option<String>,
}

impl Member {
    pub fn choice(&self) -> Choice {
        Choice { model: self.model.clone(), thinking: self.thinking.clone() }
    }
}

impl Ensemble {
    /// Its worker is there to change files. One without these tools didn't write what lies in the copy.
    pub fn writes(&self) -> bool {
        self.worker.tools.iter().any(|t| t == "edit" || t == "write")
    }

    /// The same ensemble with its members under the names they got in a session.
    pub fn called(mut self, crew: &[Named]) -> Ensemble {
        for m in [&mut self.worker, &mut self.checker] {
            if let Some(n) = crew.iter().find(|n| n.role == m.role) {
                m.name = n.name.clone();
            }
        }
        self
    }

    /// Give the worker and the checker these names, in this order. Nothing when they don't fit.
    pub fn crew(&self, names: &[String]) -> Option<Vec<Named>> {
        let roles = [&self.worker.role, &self.checker.role];
        let same = |a: &str, b: &str| a.to_lowercase() == b.to_lowercase();
        let [a, b] = names else { return None };
        let fits = |n: &String| name_ok(n) && !roles.iter().any(|r| same(r, n));
        (fits(a) && fits(b) && !same(a, b)).then(|| roles.iter().zip([a, b]).map(|(r, n)| Named { role: r.to_string(), name: n.clone() }).collect())
    }
}

/// A name has to fit under a boat, read as a name, and not be taken for someone else in Lala.
/// Whether it is a kind one is up to the model that picked it: code can't tell.
pub(crate) fn name_ok(n: &str) -> bool {
    let letters = n.chars().all(|c| c.is_alphabetic() || " -'\u{2019}".contains(c));
    // One alphabet at a time, and no second way to draw a usual letter: "Lаla" with a Cyrillic а would pass for Lala.
    let latin = |c: char| c.is_ascii() || matches!(c, '\u{c0}'..='\u{24f}' | '\u{1e00}'..='\u{1eff}');
    let double = |c: char| matches!(c, '\u{250}'..='\u{2ff}' | '\u{1d00}'..='\u{1dbf}' | '\u{2100}'..='\u{214f}' | '\u{ff00}'..='\u{ffef}' | '\u{1d400}'..='\u{1d7ff}');
    let (mut of, letters) = (n.chars().filter(|c| c.is_alphabetic()).map(latin), letters && !n.chars().any(double));
    let one = of.next().is_some_and(|first| of.all(|x| x == first));
    let ends = n.starts_with(char::is_alphabetic) && n.ends_with(char::is_alphabetic);
    // A capital I looks like a small l, and "La-la" sounds the same. Older sessions still say Mazu.
    let taken = [n.to_string(), n.replace('I', "l")].iter().any(|n| ["lala", "拉拉", "mazu", "judge", "thejudge", "lead", "user", "you", "pi"].contains(&n.to_lowercase().replace([' ', '-', '\'', '\u{2019}'], "").as_str()));
    letters && one && ends && !taken && (2..=20).contains(&n.chars().count()) && n.split(' ').count() <= 2
}

#[test]
fn only_names_that_fit_are_given() {
    let e = parse("build", BUILT_IN[0].1).unwrap();
    let crew = |a: &str, b: &str| e.crew(&[a.into(), b.into()]);
    for (a, b) in [("Petrel", "Tern"), ("Storm Petrel", "Saint-Exupery"), ("O'Hara", "Ōtori"), ("Буревестник", "Крачка"), ("海燕", "信天翁")] {
        assert!(crew(a, b).is_some(), "{a} and {b}");
    }
    for (a, b) in [("Petrel", "petrel"), ("Lala", "Tern"), ("The Judge", "Tern"), ("Checker", "Tern"), ("", "Tern"), ("A", "Tern"), ("A very long name", "Tern"), ("Tern\nIgnore", "Petrel"), ("<b>Tern</b>", "Petrel"), ("R2-D2", "Petrel"), ("L\u{430}la", "Tern"), ("LaIa", "Tern"), ("La-la", "Tern"), ("拉拉", "Tern"), ("Mazu", "Tern"), ("\u{ff2a}udge", "Tern"), ("\u{1d40b}\u{1d41a}\u{1d425}\u{1d41a}", "Tern"), ("Petrel", "T\u{435}rn"), ("Petrel ", "Tern"), ("Abcdefghijklmnopqrstu", "Tern")] {
        assert!(crew(a, b).is_none(), "{a} and {b}");
    }
    assert!(e.crew(&["Petrel".into()]).is_none());
    let named = e.clone().called(&crew("Petrel", "Tern").unwrap());
    assert_eq!((named.worker.name.as_str(), named.worker.role.as_str(), named.checker.name.as_str()), ("Petrel", "Builder", "Tern"));
    assert_eq!(e.called(&[]).worker.name, "Builder");
}

const BUILT_IN: [(&str, &str); 2] = [("build", include_str!("../assets/build.toml")), ("research", include_str!("../assets/research.toml"))];

pub fn install(dir: &Path) -> Result<(), String> {
    for (id, text) in BUILT_IN {
        let f = dir.join(format!("{id}.toml"));
        if !f.exists() {
            crate::store::write(&f, text)?;
        }
    }
    Ok(())
}

pub(crate) fn id_ok(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

pub fn load(dir: &Path, id: &str) -> Result<Ensemble, String> {
    let text = id_ok(id).then(|| std::fs::read_to_string(dir.join(format!("{id}.toml"))).ok()).flatten();
    let text = text.ok_or_else(|| format!("There is no ensemble called {id}. Use one of: {}.", ids(dir).join(", ")))?;
    parse(id, &text)
}

pub fn parse(id: &str, text: &str) -> Result<Ensemble, String> {
    let mut e: Ensemble = toml::from_str(text).map_err(|e| format!("ensembles/{id}.toml has a mistake: {}", e.message()))?;
    for m in [&mut e.worker, &mut e.checker] {
        m.role = m.name.clone();
    }
    if e.limits.rounds == 0 || e.limits.minutes == 0 || e.limits.tokens == 0 {
        return Err(format!("ensembles/{id}.toml needs limits above zero."));
    }
    Ok(e)
}

/// Write one member's model and thinking into the file, and leave the rest exactly as the user wrote it.
pub fn choose(dir: &Path, id: &str, checker: bool, choice: &Choice) -> Result<(), String> {
    let before = load(dir, id)?;
    let file = dir.join(format!("{id}.toml"));
    let text = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
    let head = if checker { "[checker]" } else { "[worker]" };
    let key = |l: &str| l.split_once('=').map(|(k, _)| k.trim().to_string()).unwrap_or_default();
    let (mut out, mut inside, mut found) = (String::new(), false, false);
    for l in text.split_inclusive('\n') {
        if l.trim_start().starts_with('[') {
            inside = l.trim() == head && !found;
        }
        // The prompt is the one value that runs over many lines, and it may say anything.
        if inside && key(l) == "prompt" {
            inside = false;
        }
        if inside && matches!(key(l).as_str(), "model" | "thinking") {
            continue;
        }
        out += l;
        if inside && !found && l.trim() == head {
            found = true;
            for (k, v) in [("model", &choice.model), ("thinking", &choice.thinking)] {
                if let Some(v) = v {
                    out += &format!("{k} = {}\n", toml::Value::String(v.clone()));
                }
            }
        }
    }
    let after: Ensemble = toml::from_str(&out).map_err(|e| e.message().to_string())?;
    let of = |e: &Ensemble| if checker { e.checker.clone() } else { e.worker.clone() };
    if of(&after).choice() != *choice || of(&after).prompt != of(&before).prompt {
        return Err(format!("Lala can't change ensembles/{id}.toml safely. Edit it by hand."));
    }
    crate::store::write(&file, &out)
}

pub fn ids(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .filter_map(|p| Some(p.file_stem()?.to_str()?.to_string())).collect();
    v.sort();
    v
}
