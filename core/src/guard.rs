//! What agents may do without asking: the list behind "Always allow".
//! It is allowed.json in Lala's folder. The gate in lala.ts says what an agent wants, and this says what the user allowed.
use crate::store::{Message, Mode};
use crate::{Lala, hold, store};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum What {
    /// A command. A text that ends in " *" allows everything that starts with the words before it.
    Run,
    /// A tool by its name, such as a connected service's. A plugin's has the plugin behind it, so another plugin's never fits.
    Tool,
    /// Changing files under a folder. "." is the project itself.
    Folder,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Rule {
    pub kind: What,
    pub text: String,
    /// None is every project.
    #[serde(default)]
    pub project: Option<String>,
}

/// A command that is one command. Anything that chains, redirects or fills in needs a rule of its own.
fn alone(c: &str) -> bool {
    !c.contains(['|', ';', '&', '<', '>', '`', '$', '(', ')', '{', '}', '\r', '\n'])
}

impl Rule {
    pub fn fits(&self, kind: What, text: &str) -> bool {
        if kind != self.kind {
            return false;
        }
        match self.kind {
            What::Run => {
                let text = text.trim();
                match self.text.strip_suffix(" *") {
                    Some(start) => alone(text) && text.strip_prefix(start).is_some_and(|rest| rest.is_empty() || rest.starts_with(' ')),
                    None => text == self.text,
                }
            }
            What::Tool => text == self.text,
            What::Folder if self.text == "." || text == "." => text == self.text,
            What::Folder => Path::new(text).starts_with(&self.text),
        }
    }

    pub fn words(&self) -> String {
        match self.kind {
            What::Run => self.text.strip_suffix('*').map_or_else(|| self.text.clone(), |t| format!("{t}…")),
            What::Tool => self.text.clone(),
            What::Folder if self.text == "." => "changes to this project's files".into(),
            What::Folder => format!("changes in {}", self.text),
        }
    }
}

/// If the judge's yes is enough for this call. It only speaks for the user in Auto,
/// and never about a call without a kind, such as one that changes Lala's own settings.
pub(crate) fn judge_may(mode: Mode, g: &Value) -> bool {
    mode == Mode::Auto && serde_json::from_value::<What>(g["kind"].clone()).is_ok() && g["judged"]["safe"] == true
}

/// A call that may take commits out of the session's copy. Looking for the words finds too many, which only costs a look at the
/// history. Rebase isn't one of them: it is how something is taken out of there.
pub(crate) fn shares(call: &str) -> bool {
    let call = call.to_ascii_lowercase();
    ["push", "merge", "pull", "cherry-pick"].iter().any(|w| call.contains(w))
}

impl Lala {
    pub fn allowed(&self) -> Vec<Rule> {
        store::read_json(&self.home.join("allowed.json")).unwrap_or_default()
    }

    pub fn allow(&self, mut r: Rule) -> Result<(), String> {
        r.text = r.text.trim().into();
        if r.text.is_empty() || r.text == "*" {
            return Err("Say which command. To allow everything, use YOLO.".into());
        }
        if let Some(p) = &r.project {
            self.project(p)?;
        }
        let _one = hold(&self.guard);
        let mut all = self.allowed();
        if !all.contains(&r) {
            all.push(r);
        }
        store::write_json(&self.home.join("allowed.json"), &all)
    }

    /// Take rules off the list.
    pub fn forbid(&self, gone: impl Fn(&Rule) -> bool) -> Result<(), String> {
        let _one = hold(&self.guard);
        let mut all = self.allowed();
        let n = all.len();
        all.retain(|r| !gone(r));
        if all.len() == n { Ok(()) } else { store::write_json(&self.home.join("allowed.json"), &all) }
    }

    /// The user's own words in this session, for the judge. Buttons they pressed on tool calls are not a wish.
    fn words(&self, id: &str) -> Vec<String> {
        let all = store::read_lines::<Message>(&self.dir(id).join("chat.jsonl"));
        let button = |t: &str| matches!(t, "Allow once" | "Don't allow") || t.starts_with("Always allow ");
        let (mut out, mut room) = (Vec::new(), 6000);
        for m in all.iter().rev().filter(|m| m.who == "you" && !button(&m.text)).take(12) {
            let t: String = m.text.chars().take(room).collect();
            room -= t.chars().count();
            out.push(t);
            if room == 0 {
                break;
            }
        }
        out.reverse();
        out
    }

    /// Everything on the list that covers this call in this session, and what the user asked for.
    pub(crate) fn may(&self, id: &str, call: &Value) -> Value {
        let s = self.session(id).unwrap_or_default();
        let kind = serde_json::from_value::<What>(call["kind"].clone()).ok();
        let text = call["text"].as_str().unwrap_or_default();
        // What was always allowed is the command. That files git ignores would go out with it, nobody has said yes to.
        let hides = shares(text) && self.exposed(&s) != Ok(vec![]);
        let rules: Vec<String> = self.allowed().into_iter().filter(|r| !hides && r.project.as_ref().is_none_or(|p| *p == s.project) && kind.is_some_and(|k| r.fits(k, text))).map(|r| r.text).collect();
        json!({ "rules": rules, "asked": self.words(id) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_judge_only_speaks_in_auto_and_never_about_settings() {
        let yes = json!({ "kind": "run", "judged": { "safe": true, "why": "Fine." } });
        assert!(judge_may(Mode::Auto, &yes));
        for mode in [Mode::Ask, Mode::Plan] {
            assert!(!judge_may(mode, &yes));
        }
        for g in [json!({ "judged": { "safe": true } }), json!({ "kind": "settings", "judged": { "safe": true } }), json!({ "kind": "run", "judged": { "safe": false } }), json!({ "kind": "run", "judged": { "safe": "true" } }), json!({ "kind": "run" })] {
            assert!(!judge_may(Mode::Auto, &g), "{g}");
        }
    }

    #[test]
    fn a_rule_covers_what_it_says_and_no_more() {
        let run = |t: &str| Rule { kind: What::Run, text: t.into(), project: None };
        let starts = run("npm run *");
        for (c, ok) in [("npm run", true), ("npm run build", true), (" npm run build --watch ", true), ("npm runx", false), ("npm run build; rm x", false), ("npm run build && git push", false), ("npm run $(rm x)", false), ("npm run a\nrm x", false), ("sudo npm run build", false)] {
            assert_eq!(starts.fits(What::Run, c), ok, "{c}");
        }
        assert!(run("git push origin main && ls").fits(What::Run, "git push origin main && ls"));
        assert!(!run("git push origin main").fits(What::Run, "git push origin main --force"));
        assert!(!run("npm run *").fits(What::Tool, "npm run x"));
        let tool = Rule { kind: What::Tool, text: "send (npm:one)".into(), project: None };
        for (t, ok) in [("send (npm:one)", true), ("send (npm:two)", false), ("send", false), ("send (npm:one) x", false), ("resend (npm:one)", false)] {
            assert_eq!(tool.fits(What::Tool, t), ok, "{t}");
        }
        let dir = |t: &str| Rule { kind: What::Folder, text: t.into(), project: None };
        assert!(dir("/home/a/notes").fits(What::Folder, "/home/a/notes/deep"));
        assert!(!dir("/home/a/notes").fits(What::Folder, "/home/a/notes-old"));
        assert!(!dir("/").fits(What::Folder, ".") && !dir(".").fits(What::Folder, "/home"));
    }
}
