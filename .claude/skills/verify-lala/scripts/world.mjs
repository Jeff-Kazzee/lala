// What a run starts with: a throwaway project, Pi with a pretend model, and pretend programs. Nothing in it is real, and nothing leaves the container.
import { execFileSync, spawn } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

export const root = "/tmp/run";
export const at = (...p) => join(root, ...p);
const json = (p, v) => writeFileSync(at(p), JSON.stringify(v, null, 2));
const program = (name, text) => writeFileSync(at("bin", name), `#!/bin/sh\n${text}\n`, { mode: 0o755 });
const says = (v) => `printf %s '${typeof v === "string" ? v : JSON.stringify(v)}'`;

/// seeded: one project and one older session. new: Pi works and Lala has never been opened. no-pi: the same, without Pi.
export async function make(kind) {
  for (const d of ["home", "bin", "lala", "pi", "project", "cli"]) mkdirSync(at(d), { recursive: true });
  const model = spawn("node", ["/work/cli/tests/fake-model.mjs"], { stdio: ["ignore", "pipe", "inherit"] });
  const port = String(await new Promise((r) => model.stdout.once("data", r))).trim();
  json("pi/models.json", { providers: { fake: { baseUrl: `http://127.0.0.1:${port}/v1`, apiKey: "none", api: "openai-completions", models: [
    { id: "fake-1", name: "Fake One", input: ["text", "image"], contextWindow: 20000 },
    { id: "fake-2", name: "Fake Two", reasoning: true, cost: { input: 2, output: 8, cacheRead: 0, cacheWrite: 0 } }] } } });
  json("pi/settings.json", { defaultProvider: "fake", defaultModel: "fake-1" });
  for (const home of ["lala", "cli"]) json(`${home}/settings.json`, { pi_dir: at("pi") });

  const git = (...a) => execFileSync("git", a, { cwd: at("project") });
  execFileSync("git", ["init", "-q", "--bare", at("remote")]);
  git("init", "-q", "-b", "main");
  git("config", "user.name", "Test");
  git("config", "user.email", "test@example.com");
  git("remote", "add", "origin", at("remote"));
  writeFileSync(at("project/README.md"), "# Tide Clock\n");
  git("add", "-A");
  git("commit", "-q", "-m", "first");
  git("push", "-q", "-u", "origin", "main");

  program("gh", `if [ "$1 $2" = "pr create" ]; then
  [ "$3" = "--head" ] && git --git-dir="${at("remote")}" rev-parse --verify "refs/heads/$4" >/dev/null || exit 1
  echo "$4" >> "${at("pr-heads")}"
  echo https://example.invalid/pull/8
  exit 0
fi
case "$1" in
  issue) ${says([{ number: 12, title: "Low tide is an hour late", body: "Since the clocks changed.", url: "https://github.com/someone/tide-clock/issues/12", updatedAt: "" }])} ;;
  pr) ${says([{ number: 7, title: "Draw the second hand", body: "It **ticks** now.", url: "https://github.com/someone/tide-clock/pull/7", updatedAt: "", isDraft: false, mergeable: "MERGEABLE", statusCheckRollup: [{ conclusion: "FAILURE" }] }])} ;;
  *) echo gh ;;
esac`);
  program("claude", says({ result: "Current session: 12% used · resets 4pm (America/Denver)\nCurrent week (all models): 88% used · resets Dec 31, 10am (America/Denver)" }));
  if (kind !== "no-pi") program("pi", `exec node /work/.cache/pi/node_modules/@earendil-works/pi-coding-agent/dist/cli.js "$@"`);
  if (kind !== "seeded") return model;

  mkdirSync(at("pi/skills/release-notes"), { recursive: true });
  mkdirSync(at("pi/prompts"));
  writeFileSync(at("pi/skills/release-notes/SKILL.md"), "---\nname: release-notes\ndescription: Turn merged work into notes people can read.\n---\nWrite them.\n");
  writeFileSync(at("pi/prompts/tidy-up.md"), "---\ndescription: Put things away neatly\n---\ntidy: Put things away $ARGUMENTS\n");
  json("lala/projects.json", [{ id: "clock", name: "Tide Clock", path: at("project"), repo: "someone/tide-clock" }]);
  const now = Math.floor(Date.now() / 1000), old = "lala/sessions/tide-1";
  mkdirSync(at(old, "evidence"), { recursive: true });
  json(`${old}/session.json`, { id: "tide-1", project: "clock", title: "Moon phases on the dial", created: now - 9e5, updated: now - 7200, settled: false, asks: [], run: null, base: null, pending: [] });
  writeFileSync(at(old, "chat.jsonl"), [["you", "Can the dial show the moon?"], ["lala", "Yes. I wrote the goal in goal.md."]].map(([who, text], i) => JSON.stringify({ at: now - 9000 + i, who, text })).join("\n") + "\n");
  writeFileSync(at(old, "goal.md"), "# Moon phases\n\n- [x] Right for the next ten years\n- [ ] Readable from across the room\n");
  writeFileSync(at(old, "evidence/moon.md"), "# Moon\n");
  return model;
}
