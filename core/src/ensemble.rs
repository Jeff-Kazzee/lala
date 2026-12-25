//! An ensemble is a worker, a checker and their limits, written in a small file people can edit.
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
    /// provider/model. Leave it out to use Pi's own default.
    pub model: Option<String>,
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

pub fn load(dir: &Path, id: &str) -> Result<Ensemble, String> {
    let ok = !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    let text = ok.then(|| std::fs::read_to_string(dir.join(format!("{id}.toml"))).ok()).flatten();
    let text = text.ok_or_else(|| format!("There is no ensemble called {id}. Use one of: {}.", ids(dir).join(", ")))?;
    let e: Ensemble = toml::from_str(&text).map_err(|e| format!("ensembles/{id}.toml has a mistake: {}", e.message()))?;
    if e.limits.rounds == 0 || e.limits.minutes == 0 || e.limits.tokens == 0 {
        return Err(format!("ensembles/{id}.toml needs limits above zero."));
    }
    Ok(e)
}

pub fn ids(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .filter_map(|p| Some(p.file_stem()?.to_str()?.to_string())).collect();
    v.sort();
    v
}
