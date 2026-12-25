//! An ensemble is a worker, a checker and their limits, written in a small file people can edit.
use crate::store::Choice;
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
    let e: Ensemble = toml::from_str(text).map_err(|e| format!("ensembles/{id}.toml has a mistake: {}", e.message()))?;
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
        return Err(format!("Mazu can't change ensembles/{id}.toml safely. Edit it by hand."));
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
