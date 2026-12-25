//! Open issues and pull requests for every project on GitHub, read through the gh program the user is signed in to.
use crate::{Mazu, store, tools};
use serde_json::{Value, json};
use std::path::PathBuf;

const FRESH: u64 = 120;

fn checks(p: &Value) -> &'static str {
    let all = p["statusCheckRollup"].as_array().cloned().unwrap_or_default();
    let is = |c: &Value, set: &[&str]| ["conclusion", "state", "status"].iter().any(|k| c[*k].as_str().is_some_and(|v| set.contains(&v)));
    if all.is_empty() {
        "no checks"
    } else if all.iter().any(|c| is(c, &["FAILURE", "ERROR", "TIMED_OUT", "CANCELLED", "ACTION_REQUIRED", "STARTUP_FAILURE"])) {
        "checks failed"
    } else if all.iter().any(|c| is(c, &["PENDING", "EXPECTED", "QUEUED", "IN_PROGRESS", "WAITING", "REQUESTED"])) {
        "checks running"
    } else {
        "checks passed"
    }
}

impl Mazu {
    /// `kind` is "issue" or "pr". A repo that can't be read says why instead of disappearing.
    pub fn github(&self, kind: &str, force: bool) -> Value {
        let fields = if kind == "pr" { "number,title,body,url,updatedAt,isDraft,mergeable,statusCheckRollup" } else { "number,title,body,url,updatedAt" };
        let kind = if kind == "pr" { "pr" } else { "issue" };
        let jobs: Vec<_> = self.projects().into_iter().filter_map(|p| Some((p.repo?, PathBuf::from(p.path)))).collect();
        let read = |repo: &str, path: &PathBuf| -> Value {
            let key = format!("{kind}:{repo}");
            let old = self.cached(&key);
            if let Some((at, body)) = &old
                && !force && store::now().saturating_sub(*at) < FRESH
            {
                return serde_json::from_str(body).unwrap_or_default();
            }
            let list = tools::output("gh", &[kind, "list", "-R", repo, "--state", "open", "--limit", "100", "--json", fields], Some(path))
                .and_then(|t| serde_json::from_str::<Value>(&t).map_err(|_| "GitHub sent something Mazu can't read.".into()));
            match list {
                Ok(mut items) => {
                    for i in items.as_array_mut().into_iter().flatten() {
                        if kind == "pr" {
                            i["checks"] = checks(i).into();
                            i["conflict"] = (i["mergeable"] == "CONFLICTING").into();
                            i.as_object_mut().expect("object").remove("statusCheckRollup");
                        }
                    }
                    let v = json!({"repo": repo, "items": items});
                    self.cache(&key, &v.to_string());
                    v
                }
                Err(e) => {
                    let mut v: Value = old.and_then(|(_, b)| serde_json::from_str(&b).ok()).unwrap_or_else(|| json!({"repo": repo, "items": []}));
                    v["error"] = e.into();
                    v
                }
            }
        };
        std::thread::scope(|s| {
            let all: Vec<_> = jobs.iter().map(|(r, p)| s.spawn(|| read(r, p))).collect();
            all.into_iter().filter_map(|h| h.join().ok()).collect::<Vec<_>>().into()
        })
    }
}
