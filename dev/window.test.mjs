// Opens the real window on a virtual screen and uses it like a person would. Real Pi, pretend model, pretend GitHub.
// dev/test-window runs this. Pictures land in .cache/shots.
import { spawn, execFileSync } from "node:child_process";
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import assert from "node:assert/strict";

const app = process.argv[2], shots = "/work/.cache/shots", dir = mkdtempSync(join(tmpdir(), "mazu-window-"));
const at = (...p) => join(dir, ...p), sleep = (ms) => new Promise((r) => setTimeout(r, ms));
mkdirSync(shots, { recursive: true });
for (const d of ["mazu/sessions/tide-1", "mazu/plugins/tide-tables", "pi", "bin", "repo"]) mkdirSync(at(d), { recursive: true });

// ---- the world the app opens
const model = spawn("node", ["/work/cli/tests/fake-model.mjs"], { stdio: ["ignore", "pipe", "inherit"] });
const port = String(await new Promise((r) => model.stdout.once("data", r))).trim();
const json = (p, v) => writeFileSync(at(p), JSON.stringify(v));
json("pi/models.json", { providers: { fake: { baseUrl: `http://127.0.0.1:${port}/v1`, apiKey: "none", api: "openai-completions", models: [{ id: "fake-1", name: "Fake" }] } } });
json("mazu/settings.json", { model: "fake/fake-1", pi_dir: at("pi") });
json("mazu/projects.json", [{ id: "clock", name: "Tide Clock", path: at("repo"), repo: "someone/tide-clock" }]);
const git = (...a) => execFileSync("git", a, { cwd: at("repo") }).toString();
git("init", "-q", "-b", "main"); git("config", "user.name", "Test"); git("config", "user.email", "test@example.com");
writeFileSync(at("repo/README.md"), "# Tide Clock\n"); git("add", "-A"); git("commit", "-q", "-m", "first");
const now = Math.floor(Date.now() / 1000);
json("mazu/sessions/tide-1/session.json", { id: "tide-1", project: "clock", title: "Moon phases on the dial", created: now - 9e5, updated: now - 7200, settled: false, asks: [], run: null, base: null, pending: [] });
writeFileSync(at("mazu/sessions/tide-1/chat.jsonl"), Array.from({ length: 130 }, (_, i) => JSON.stringify({ at: now - 7200 - (130 - i) * 5000, who: i % 2 ? "mazu" : "you", text: i % 2 ? `Answer ${i}. I wrote it in goal.md, and \`cargo test\` passes.` : `Question ${i} <img src=x onerror="window.hacked=1">` })).join("\n") + "\n");
writeFileSync(at("mazu/sessions/tide-1/goal.md"), "# Moon phases\n\n- [x] Right for the next ten years\n- [ ] Readable from across the room\n\nSee [the almanac](https://example.com/almanac?a=1&b=\"2\") and [this](javascript:alert(1)).\n\n| Phase | Days |\n|---|---|\n| New | 0 |\n| Full | 15 |\n");
writeFileSync(at("mazu/plugins/tide-tables/index.ts"), "export default function () {}\n");
json("mazu/plugins/tide-tables/package.json", { description: "Looks up tide times." });
const pr = { number: 7, title: "Draw the second hand", body: "It **ticks** now.", url: "https://github.com/someone/tide-clock/pull/7", updatedAt: "", isDraft: false, mergeable: "MERGEABLE", statusCheckRollup: [{ conclusion: "FAILURE" }] };
writeFileSync(at("bin/gh"), `#!/bin/sh\ncase "$1" in issue) printf %s '${JSON.stringify([{ number: 12, title: "Low tide is an hour late", body: "Since the clocks changed.\n\n- [ ] summer\n- [x] winter", url: "https://github.com/someone/tide-clock/issues/12", updatedAt: "" }])}';; pr) printf %s '${JSON.stringify([pr])}';; *) echo gh;; esac\n`, { mode: 0o755 });

// ---- WebDriver, by hand
const driver = spawn("tauri-driver", ["--port", "4444"], { stdio: "inherit", env: { ...process.env, MAZU_HOME: at("mazu"), PATH: at("bin") + ":" + process.env.PATH } });
const stop = () => { driver.kill(); model.kill(); };
process.on("exit", stop);
const wd = async (method, path, body) => {
  const r = await fetch("http://127.0.0.1:4444" + path, { method, body: body && JSON.stringify(body) }), v = (await r.json()).value;
  if (!r.ok) throw new Error(`${path}: ${v?.message ?? r.status}`);
  return v;
};
let id;
const open = async () => {
  for (let i = 0; ; i++) {
    try { id = (await wd("POST", "/session", { capabilities: { alwaysMatch: { "tauri:options": { application: app } } } })).sessionId; break; } catch (e) { if (i > 40) throw e; await sleep(250); }
  }
};
const js = (script, ...args) => wd("POST", `/session/${id}/execute/sync`, { script, args });
const until = async (what, script, ...args) => {
  for (const t = Date.now(); Date.now() - t < 60000; await sleep(80)) { const v = await js("return (() => {" + script + "})()", ...args); if (v) return v; }
  await shot("failed");
  throw new Error("Waited too long for " + what + ". See .cache/shots/failed.png");
};
const find = (css) => wd("POST", `/session/${id}/element`, { using: "css selector", value: css }).then((e) => Object.values(e)[0]);
const click = async (css) => wd("POST", `/session/${id}/element/${await find(css)}/click`, {});
const type = async (css, text) => wd("POST", `/session/${id}/element/${await find(css)}/value`, { text });
const has = (css, words) => until(`"${words}" in ${css}`, `return [...document.querySelectorAll(arguments_css)].some(e => e.getClientRects().length && e.textContent.includes(arguments_words))`.replace("arguments_css", JSON.stringify(css)).replace("arguments_words", JSON.stringify(words)));
const shot = async (name) => writeFileSync(`${shots}/${name}.png`, Buffer.from(await wd("GET", `/session/${id}/screenshot`), "base64"));
const press = (css, words) => js("[...document.querySelectorAll(arguments[0])].find(e => e.textContent.includes(arguments[1])).click()", css, words);
const done = (t) => console.log("ok  " + t);

await open();
await js("window.wrong = []; addEventListener('error', e => wrong.push(e.message)); addEventListener('unhandledrejection', e => wrong.push(String(e.reason))); addEventListener('securitypolicyviolation', e => wrong.push('blocked ' + e.blockedURI + ' ' + e.violatedDirective))");

await has(".msg", "Answer 129");
assert.equal(await js("return document.querySelectorAll('.msg').length"), 40);
assert.ok(await js("const l = document.querySelector('#log'); return l.scrollHeight - l.scrollTop - l.clientHeight < 2"), "a chat opens at its end");
assert.equal(await js("return document.fonts.check('500 20px Alegreya') && document.fonts.check('17px \"Alegreya Sans\"')"), true);
await has(".doc table", "Full");
assert.deepEqual(await js("return [...document.querySelectorAll('.doc [data-url]')].map(e => e.textContent + ' ' + e.dataset.url)"), ["the almanac https://example.com/almanac?a=1&b=\"2\""], "only web links become links");
await shot("1-session");
for (const n of [80, 120, 130]) { await js("document.querySelector('#log').scrollTop = 0"); await until("older messages", `return document.querySelectorAll('.msg').length === ${n}`); }
assert.equal(await js("return window.hacked ?? document.querySelectorAll('.msg img').length"), 0);
done("a long chat opens at the end, loads older messages, and shows markup as text");

await click(".foot .link");
await has("#title", "New session");
await shot("2-new");
await type("#m", "Make hello.txt. It should fail once. slow case-ui\uE007");
await has(".ens", "Builder is running sleep 47");
await until("two boats at sea", "return document.querySelectorAll('.boat:not(.home)').length === 2");
await sleep(3400);
await shot("3-working");
assert.ok(await js("return document.querySelector('#settle').hidden && !document.querySelector('#stop').hidden"));
await click("#stop");
await has(".aside", "Build stopped.");
await until("the boats to go home", "return document.querySelectorAll('.boat').length === 0");
done("a message starts a session, agents sail out, and Stop brings them home");

await type("#m", "Change it, please\uE007");
await has(".ask h3", "Accept what Build did?");
await has("#files .row", "evidence/build-2-round-1.md");
await has(".wait", "Accept what Build did?");
await sleep(3400);
await shot("4-needs-you");
await press("#files .row", "hello.txt");
await has(".doc pre", "hello 1");
await click(".ask .go");
await has(".aside", "Build finished in");
await has(".msg", "All done.");
assert.match(git("log", "--all", "--format=%s"), /Make hello\.txt/);
await press(".sheet button", "Changes");
await has(".diff .add", "+hello");
await shot("5-changes");
assert.ok(!existsSync(at("repo/hello.txt")));
done("changes are shown, a yes saves them on the session's own branch");

await click("#settle");
await has("#toast", "Settled.");
await click("#undo");
await has("#title", "Make hello.txt");
await until("Settle to come back", "return !document.querySelector('#settle').hidden");
done("settling can be undone");

await click("#t-issue");
await has("#p-issue .row", "Low tide is an hour late");
await click("#p-issue .row");
await has(".doc h1", "Low tide");
await shot("6-issue");
await click("#give");
await until("the issue in the box", "return document.querySelector('#m').value.includes('#12') && document.querySelector('#title').textContent === 'New session'");
await click("#t-pr");
await has("#p-pr .n", "failed");
await click("#t-usage");
await has("#p-usage", "Builder");
await shot("7-usage");
done("issues, pull requests and usage are there");

await click("#plug");
await has(".plug article", "It can't load.");
await click("[data-approve]");
await has(".plug article", "Approved today");
await click("[data-turn]");
await has(".plug article", "turned off");
writeFileSync(at("mazu/plugins/tide-tables/index.ts"), "export default function () { /* new */ }\n");
await click("#plug");
await has(".plug article", "changed since you approved it");
await shot("8-plugins");
done("plugins load only while they are what you approved");

await click("#t-inbox");
await type("#hunt-chat", "moon");
await until("one match", "const r = document.querySelectorAll('#inbox .row'); return r.length === 1 && r[0].textContent.includes('Moon phases')");
await js("const h = document.querySelector('#hunt-chat'); h.value = ''; h.dispatchEvent(new Event('input'))");
await has("#inbox h2", "Active");
await click(".foot .link");
await js("document.querySelector('#m').value = ''");
await type("#m", "push it case-gate\uE007");
await has(".ask pre", "git push origin HEAD");
await click(".ask .quiet");
await has(".aside", "git push origin HEAD");
await has(".ask h3", "Accept what Build did?");
done("search finds sessions, and a push waits for a yes");

await click("#mode");
await shot("9-other-light");
for (const w of [1000, 390]) {
  try { await wd("POST", `/session/${id}/window/rect`, { width: w, height: 844 }); } catch { execFileSync("xdotool", ["search", "--name", "^Mazu$", "windowsize", "--sync", String(w), "844"]); }
  await until("the window to be " + w, `return Math.abs(innerWidth - ${w}) < 4`);
  await sleep(300);
  assert.ok(await js("return document.documentElement.scrollWidth <= innerWidth"), "nothing sticks out at " + w);
  assert.ok(await js("const l = document.querySelector('#log'); return l.scrollHeight - l.scrollTop - l.clientHeight < 2"), "the chat stays at its end at " + w);
  await shot(`10-${w}-chat`);
  if (w < 640) for (const p of ["inbox", "files"]) { await click(`.mob [data-go=${p}]`); await shot(`10-${w}-${p}`); }
}
done("it fits a narrow window");

assert.deepEqual(await js("return wrong"), []);
await wd("DELETE", `/session/${id}`);
await sleep(800);
assert.equal(JSON.parse(readFileSync(at("mazu/sessions/tide-1/session.json"))).title, "Moon phases on the dial");
done("no errors, nothing blocked");
process.exit(0);
