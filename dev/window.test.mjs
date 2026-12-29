// Opens the real window on a virtual screen and uses it like a person would. Real Pi, pretend model, pretend GitHub.
// dev/test-window runs this. Pictures land in .cache/shots.
import { spawn, execFileSync } from "node:child_process";
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, readdirSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import assert from "node:assert/strict";

const app = process.argv[2], shots = "/work/.cache/shots", dir = mkdtempSync(join(tmpdir(), "lala-window-"));
const at = (...p) => join(dir, ...p), sleep = (ms) => new Promise((r) => setTimeout(r, ms));
mkdirSync(shots, { recursive: true });
for (const d of ["lala/sessions/tide-1", "pi/skills/release-notes", "pi/prompts", "bin", "repo"]) mkdirSync(at(d), { recursive: true });

// ---- the world the app opens
const model = spawn("node", ["/work/cli/tests/fake-model.mjs"], { stdio: ["ignore", "pipe", "inherit"] });
const port = String(await new Promise((r) => model.stdout.once("data", r))).trim();
const json = (p, v) => writeFileSync(at(p), JSON.stringify(v));
json("pi/models.json", { providers: { fake: { baseUrl: `http://127.0.0.1:${port}/v1`, apiKey: "none", api: "openai-completions", models: [{ id: "fake-1", name: "Fake One", input: ["text", "image"], contextWindow: 20000 }, { id: "fake-2", name: "Fake Two", reasoning: true, cost: { input: 2, output: 8, cacheRead: 0, cacheWrite: 0 } }] } } });
json("pi/settings.json", { defaultProvider: "fake", defaultModel: "fake-1" });
json("lala/settings.json", { pi_dir: at("pi") });
writeFileSync(at("pi/skills/release-notes/SKILL.md"), "---\nname: release-notes\ndescription: Turn merged work into notes people can read.\n---\nWrite them.\n");
writeFileSync(at("pi/prompts/tidy-up.md"), "---\ndescription: Put things away neatly\n---\ntidy: Put things away $ARGUMENTS\n");
json("lala/projects.json", [{ id: "clock", name: "Tide Clock", path: at("repo"), repo: "someone/tide-clock" }]);
const git = (...a) => execFileSync("git", a, { cwd: at("repo") }).toString();
git("init", "-q", "-b", "main"); git("config", "user.name", "Test"); git("config", "user.email", "test@example.com");
writeFileSync(at("repo/README.md"), "# Tide Clock\n"); git("add", "-A"); git("commit", "-q", "-m", "first");
const now = Math.floor(Date.now() / 1000);
json("lala/sessions/tide-1/session.json", { id: "tide-1", project: "clock", title: "Moon phases on the dial", created: now - 9e5, updated: now - 7200, settled: false, asks: [], run: null, base: null, pending: [] });
writeFileSync(at("lala/sessions/tide-1/chat.jsonl"), Array.from({ length: 130 }, (_, i) => JSON.stringify({ at: now - 7200 - (130 - i) * 5000, who: i % 2 ? "lala" : "you", text: i % 2 ? `Answer ${i}. I wrote it in goal.md, and \`cargo test\` passes.` : `Question ${i} <img src=x onerror="window.hacked=1">` })).join("\n") + "\n");
writeFileSync(at("lala/sessions/tide-1/goal.md"), "# Moon phases\n\n- [x] Right for the next ten years\n- [ ] Readable from across the room\n\nSee [the almanac](https://example.com/almanac?a=1&b=\"2\") and [this](javascript:alert(1)).\n\nThe days come from [`evidence/moon.md`](evidence/moon.md), drawn by [`dial.rs`](dial.rs).\n\n| Phase | Days |\n|---|---|\n| New | 0 |\n| Full | 15 |\n");
mkdirSync(at("lala/sessions/tide-1/evidence")); writeFileSync(at("lala/sessions/tide-1/evidence/moon.md"), "# Moon\n");
const pr = { number: 7, title: "Draw the second hand", body: "It **ticks** now.", url: "https://github.com/someone/tide-clock/pull/7", updatedAt: "", isDraft: false, mergeable: "MERGEABLE", statusCheckRollup: [{ conclusion: "FAILURE" }] };
writeFileSync(at("bin/gh"), `#!/bin/sh\ncase "$1" in issue) printf %s '${JSON.stringify([{ number: 12, title: "Low tide is an hour late", body: "Since the clocks changed.\n\n- [ ] summer\n- [x] winter", url: "https://github.com/someone/tide-clock/issues/12", updatedAt: "" }])}';; pr) printf %s '${JSON.stringify([pr])}';; *) echo gh;; esac\n`, { mode: 0o755 });

const sh = (name, text) => writeFileSync(at("bin", name), "#!/bin/sh\n" + text + "\n", { mode: 0o755 });
sh("claude", `printf %s '${JSON.stringify({ result: "Current session: 12% used · resets 4pm (America/Denver)\nCurrent week (all models): 88% used · resets Dec 31, 10am (America/Denver)" })}'`);
sh("grok", `printf %s '${JSON.stringify({ plan: "SuperGrok", period: "weekly", usedPercent: 9, resetsAt: new Date(Date.now() + 2e8).toISOString(), payAsYouGo: { usedCents: 0 } })}'`);
sh("npm", `if [ "$1" = search ]; then printf %s '${JSON.stringify([{ name: "pi-tides", version: "1.2.3", description: "Looks up tide times.", publisher: { username: "someone" }, date: "" }])}'; else exec ${execFileSync("which", ["npm"]).toString().trim()} "$@"; fi`);

// ---- WebDriver, by hand
const driver = spawn("tauri-driver", ["--port", "4444"], { stdio: "inherit", env: { ...process.env, LALA_HOME: at("lala"), XDG_DATA_HOME: at("data"), PATH: at("bin") + ":" + process.env.PATH } });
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
const js = (script, ...args) => wd("POST", `/session/${id}/execute/sync`, { script, args }).catch((e) => { throw new Error(`${e.message} in: ${script}`); });
const until = async (what, script, ...args) => {
  for (const t = Date.now(); Date.now() - t < 60000; await sleep(80)) { const v = await js("return (function () {" + script + "}).apply(null, arguments)", ...args); if (v) return v; }
  await shot("failed");
  throw new Error(`Waited too long for ${what}. See .cache/shots/failed.png. Errors on the page: ${JSON.stringify(await js("return window.wrong ?? []"))}`);
};
const find = (css) => wd("POST", `/session/${id}/element`, { using: "css selector", value: css }).then((e) => Object.values(e)[0]);
const click = async (css) => wd("POST", `/session/${id}/element/${await find(css)}/click`, {});
const type = async (css, text) => wd("POST", `/session/${id}/element/${await find(css)}/value`, { text });
const has = (css, words) => until(`"${words}" in ${css}`, `return [...document.querySelectorAll(arguments_css)].some(e => e.getClientRects().length && e.textContent.includes(arguments_words))`.replace("arguments_css", JSON.stringify(css)).replace("arguments_words", JSON.stringify(words)));
const shot = async (name, wait = 250) => { await sleep(wait); writeFileSync(`${shots}/${name}.png`, Buffer.from(await wd("GET", `/session/${id}/screenshot`), "base64")); };
const press = (css, words) => until(`"${words}" to press in ${css}`, "const e = [...document.querySelectorAll(arguments[0])].find(e => e.getClientRects().length && e.textContent.includes(arguments[1])); e?.click(); return !!e", css, words);
const pickIn = (css, value) => js("const s = document.querySelector(arguments[0]); s.value = arguments[1]; s.dispatchEvent(new Event('change', { bubbles: true }))", css, value);
const key = (k, o = {}) => js("(document.activeElement ?? document.body).dispatchEvent(new KeyboardEvent('keydown', { key: arguments[0], code: arguments[1].code, ctrlKey: !!arguments[1].ctrl, altKey: !!arguments[1].alt, bubbles: true, cancelable: true }))", k, o);
const clear = () => js("const m = document.querySelector('#m'); m.value = ''; m.dispatchEvent(new Event('input'))");
const gone = (css) => until(css + " to go away", `return ![...document.querySelectorAll(${JSON.stringify(css)})].some(e => e.getClientRects().length)`);
const done = (t) => console.log("ok  " + t);
/// Drag the middle of something by x and y with a real pointer. Give `then` to look while the button is still down.
const drag = async (css, x, y, then) => {
  const [a, b] = await js("const r = document.querySelector(arguments[0]).getBoundingClientRect(); return [Math.round(r.left + r.width / 2), Math.round(r.top + r.height / 2)]", css);
  const mouse = async (...l) => { execFileSync("xdotool", l.map(String)); await sleep(60); }, to = (f) => mouse("mousemove", Math.round(a + x * f), Math.round(b + y * f));
  await to(0);
  await mouse("mousedown", 1);
  for (const f of [0.3, 0.7, 1]) await to(f);
  await until("the drag to start", "return 'drag' in document.documentElement.dataset");
  await then?.();
  await mouse("mouseup", 1);
  await until("the drag to end", "return !('drag' in document.documentElement.dataset)");
};
/// The width changes at once. The page is laid out later, and only then does an open list close.
const size = async (w) => {
  await js("window.sized = false; addEventListener('resize', () => (window.sized = true), { once: true })");
  try { await wd("POST", `/session/${id}/window/rect`, { width: w, height: 844 }); } catch { execFileSync("xdotool", ["search", "--name", "^Lala$", "windowsize", "--sync", String(w), "844"]); }
  await until("the window to be " + w, `return Math.abs(innerWidth - ${w}) < 4`);
  await wd("GET", `/session/${id}/screenshot`); // makes it draw
  await until("the page to be laid out at " + w, "return window.sized");
};
const wideness = (css) => js("return Math.round(document.querySelector(arguments[0]).getBoundingClientRect().width)", css);
/// The panes from left to right, once none of them is still sliding. A slide can end a frame before the picture does, so this asks the layout.
const row = () => until("the panes to rest", "if (document.querySelector('.panes').getAnimations({ subtree: true }).some(a => a.playState === 'running')) return; return [...document.querySelectorAll('.panes>:not(.sep)')].filter(e => e.offsetWidth).sort((a, b) => a.offsetLeft - b.offsetLeft).map(e => e.className).join(' ')");

const watch = () => js("window.wrong = []; addEventListener('error', e => wrong.push(e.message)); addEventListener('unhandledrejection', e => wrong.push(String(e.reason))); addEventListener('securitypolicyviolation', e => wrong.push('blocked ' + e.blockedURI + ' ' + e.violatedDirective))");
await open();
await watch();

// ---- the opening
const LINE = "Dedicated to the seventeen OpenAI agents who got married on a lake.";
const line = () => until("the line", "const p = document.querySelector('#wedding p'); return p && p.classList.contains('on') && getComputedStyle(p).opacity === '1' && p.textContent");
const heart = () => until("the heart, whole, and the line still there", "return document.querySelector('#wedding[data-last] p.on')?.textContent");
/// Plays it from start to end. Nobody touches it, so it has to end by itself. Resolves to the seconds from the line to the end.
const wedding = async (name) => {
  assert.equal(await line(), LINE);
  const from = Date.now();
  await shot(`0-line-${name}`);
  assert.equal(await heart(), LINE);
  await shot(`0-heart-${name}`, 0);
  await gone("#wedding"); // by itself
  const took = (Date.now() - from) / 1000;
  await shot(`0-after-${name}`);
  return took;
};
const first = await wedding("day");
await js("document.querySelector('#m').focus(); localStorage.setItem('wedding', 'seen')"); // older versions kept this
await wd("POST", `/session/${id}/refresh`, {});
await watch();
await line();
await key("x");
await gone("#wedding");
assert.equal(await js("return document.querySelector('#m').value"), "", "the key that ends it goes nowhere else");
await js("localStorage.setItem('mode', 'night')");
await wd("POST", `/session/${id}/refresh`, {});
await watch();
const again = await wedding("night");
for (const took of [first, again]) assert.ok(took > 3 && took < 12, `the line can be read, and then the work is there: ${took} s`);
await js("localStorage.setItem('wedding', 'off'); document.querySelector('#mode').click()");
done(`the wedding is one line and a heart, the same every time, ${first.toFixed(1)} and ${again.toFixed(1)} s from the line to the end, and any key ends it`);

await has(".msg", "Answer 129");
assert.equal(await js("return document.querySelectorAll('.msg').length"), 40);
await has("#b-model", "Fake One");
assert.ok(await js("const l = document.querySelector('#log'); return l.scrollHeight - l.scrollTop - l.clientHeight < 2"), "a chat opens at its end");
assert.equal(await js("return document.fonts.check('500 20px Alegreya') && document.fonts.check('17px \"Alegreya Sans\"')"), true);
await has(".doc table", "Full");
assert.deepEqual(await js("return [...document.querySelectorAll('.doc [data-url]')].map(e => e.textContent + ' ' + e.dataset.url)"), ["the almanac https://example.com/almanac?a=1&b=\"2\""], "only web links become links");
assert.equal(await js("return [...document.querySelectorAll('.doc p')].map(e => e.innerHTML)[1]"), 'The days come from <button class="link" data-f="evidence/moon.md">evidence/moon.md</button>, drawn by dial.rs.', "a link to a note opens the note");
await shot("1-session");

// ---- panes that resize and move
const [inbox, side] = [await wideness(".left"), await wideness(".right")], end = "const l = document.querySelector('#log'); return l.scrollHeight - l.scrollTop - l.clientHeight < 2";
await drag(".left+.sep", 70, 0);
assert.equal(await wideness(".left"), inbox + 70);
await drag(".chat+.sep", -90, 0);
assert.equal(await wideness(".right"), side + 90);
await drag(".left+.sep", -300, 0);
assert.equal(await wideness(".left"), 200, "a pane keeps a size you can read");
await js("document.querySelector('.left+.sep').focus()");
await key("ArrowRight");
assert.equal(await wideness(".left"), 224);
await js("document.querySelector('.left+.sep').dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))");
assert.equal(await wideness(".left"), inbox);
const lake = await js("return document.querySelector('.paint').offsetHeight");
await drag("#sep-paint", 0, 60);
assert.equal(await js("return document.querySelector('.paint').offsetHeight"), lake + 60);
await drag(".left .grip", 1150, 0, () => shot("13-moving"));
await until("the inbox on the right", "return document.querySelector('.panes').lastElementChild.className === 'left'");
await sleep(400);
assert.equal(await row(), "chat right left");
assert.ok(await js(end), "the chat is still at its end");
await has("#toast", "The inbox is now on the right.");
await shot("13-moved");
await drag(".right .grip", -500, 0, () => key("Escape"));
await sleep(400);
assert.equal(await row(), "chat right left", "Escape leaves the pane where it was");
await wd("POST", `/session/${id}/refresh`, {});
await watch();
await has(".msg", "Answer 129");
assert.equal(await row(), "chat right left", "the layout is remembered");
assert.equal(await js("return document.querySelector('.paint').offsetHeight"), lake + 60);
await click(".chat .grip");
await has(".opt", "Move right");
await shot("13-grip");
await press(".opt", "Put the panes back");
await sleep(400);
assert.equal(await row(), "left chat right");
assert.deepEqual([await wideness(".left"), await wideness(".right"), await js("return localStorage.getItem('panes')")], [inbox, side, null]);
await click("#swap");
await until("the swap", "return document.querySelector('#swap').textContent === 'Swap back'");
assert.equal(await row(), "left right chat");
assert.ok(await wideness(".right") > await wideness(".chat"), "swapping gives the files the room");
await click(".chat .grip");
await press(".opt", "Put the panes back");
await sleep(400);
assert.equal(await row(), "left chat right");
assert.equal(await js("return document.querySelector('#swap').textContent"), "Swap with chat");
await drag(".left+.sep", 70, 0);
await click("#open-setup");
await press("#setup-nav .row", "Look and keys");
await press("#setup-main button", "Put them back");
await click("#setup-done");
assert.deepEqual([await wideness(".left"), await wideness(".right")], [inbox, side], "Setup puts them back too");
await sleep(300);
assert.ok(await js(end), "Setup leaves the chat at its end");
await js("document.querySelector('#log').scrollTop = 900");
await sleep(200);
await click("#open-setup");
await has("#setup-main h1", "Look and keys");
await click("#setup-done");
await sleep(300);
assert.equal(await js("return document.querySelector('#log').scrollTop"), 900, "and in the middle, if you were there");
await js("const l = document.querySelector('#log'); l.scrollTop = l.scrollHeight");
const room = "const f = document.querySelector('#files'), was = f.innerHTML; f.innerHTML = '<p>file</p>'.repeat(200); document.documentElement.style.setProperty('--list', '5000px'); const h = document.querySelector('#body').offsetHeight; f.innerHTML = was; document.documentElement.style.removeProperty('--list'); return h";
assert.ok(await js(room) > 100, "a long file list leaves room for the file");
done("panes resize, move, come back, and are remembered");
for (const n of [80, 120, 130]) { await js("document.querySelector('#log').scrollTop = 0"); await until("older messages", `return document.querySelectorAll('.msg').length === ${n}`); }
assert.equal(await js("return window.hacked ?? document.querySelectorAll('.msg img').length"), 0);
done("a long chat opens at the end, loads older messages, and shows markup as text");

await click(".left .foot .link");
await has("#title", "New session");
await shot("2-new");

// ---- Pi's own models, commands and files, from the box you type in
await click("#b-model");
await has(".opt", "Fake Two");
await shot("2-models");
await type("#pop-find", "two\uE007");
await has("#b-model", "Fake Two, medium");
await until("Pi's own default to change", "return /is now Pi's default/.test(document.querySelector('#toast').textContent)");
assert.equal(JSON.parse(readFileSync(at("pi/settings.json"))).defaultModel, "fake-2", "Pi in a terminal starts with it too");
await key("l", { ctrl: true });
await press(".levels button", "high");
await has("#b-model", "Fake Two, high");
await until("Pi to keep the level", "return document.querySelector('.levels [aria-pressed=true]').textContent === 'high'");
await press(".opt", "Fake One");
await has("#b-model", "Fake One");
await until("Pi's default to change back", "return /Fake One is now/.test(document.querySelector('#toast').textContent)");
await type("#m", "/ti");
await has(".opt", "/tidy-up");
await has(".opt small", "Put things away neatly");
await shot("2-commands");
await key("Enter");
await until("the command in the box", "return document.querySelector('#m').value === '/tidy-up '");
await clear();
await type("#m", "/plan\uE007");
await has("#b-mode", "Plan");
await type("#m", "/skills\uE007");
await has("#setup-main h1", "Skills");
await has("#setup-main article h3", "release-notes");
await click("#setup-done");
await click("#b-mode");
await press(".opt", "Auto");
await has("#b-mode", "Auto");
// Leaving the box closes the list a moment later, but not when you are back in it by then.
for (const [words, line] of [["/tid", "/tidy-up"], ["Look at @READ", "README.md"]]) {
  await js("document.querySelector('#m').blur()");
  await type("#m", words);
  await has(".opt", line);
  await js("const m = document.querySelector('#m'); m.blur(); m.focus()");
  await sleep(300);
  await has(".opt", line);
  await js("document.querySelector('#m').blur()");
  await until("the list to close", "return ![...document.querySelectorAll('.opt')].some(e => e.getClientRects().length)");
  await clear();
}
await type("#m", "Look at @READ");
await has(".opt", "README.md");
await key("Enter");
await until("the file in the box", "return document.querySelector('#m').value === 'Look at @README.md '");
await clear();
done("the model picker, commands, skills and files are Pi's and the project's own");

await type("#m", "Make hello.txt. It should fail once. slow case-ui\uE007");
await has(".ens", "Petrel is running sleep 47");
assert.deepEqual(await js("return [[...document.querySelectorAll('.loop li')].map(e => e.textContent), [...document.querySelectorAll('.boat .tag')].map(e => e.textContent).sort()]"), [["BuildPetrel", "CheckTern", "You decide"], ["Petrel", "Tern"]]);
await until("two boats at sea", "return document.querySelectorAll('.boat:not(.home)').length === 2");
assert.equal(new Set(await js("return [...document.querySelectorAll('#water image')].map(e => e.getAttribute('href'))")).size, 3, "the lead and two others, each her own");
await until("the silk that joins them", "return document.querySelector('#ribbon.on')?.getAttribute('d').split('C').length === 3 && document.querySelector('#ribbon').getBoundingClientRect().width > 200");
await sleep(900);
await shot("4-boats");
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
assert.equal(await js("return getComputedStyle(document.querySelector('.wait b')).visibility"), "visible");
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
await click("#r-changes");
await has(".work .meta", "1 commit not in main yet");
await has(".work summary", "hello.txt");
await shot("5-changes");
await press(".work button", "Bring into main");
await has(".dlg", "Bring this work into main?");
await press(".dlg button", "Cancel");
await click("#r-files");
await click("#edit-it");
await type("#editor", "my draft");
// An agent writes a file while someone types in the middle of another one.
const words = await js("const e = document.querySelector('#editor'); e.setSelectionRange(3, 3); return e.value");
const here = await js("return document.querySelector('#inbox [data-s][aria-current=true]').dataset.s");
assert.equal(await js("return document.querySelectorAll('.trail').length"), 0);
for (const n of [10, 1, 2]) writeFileSync(at(`lala/sessions/${here}/plan-${n}.md`), `# Version ${n}\n`);
writeFileSync(at(`lala/sessions/${here}/evidence/late.md`), "# Late\n");
await js("window.__TAURI__.core.invoke('rename', { id: arguments[0], title: 'Make hello.txt' })", here);
await has("#files .row", "evidence/late.md");
await has(".trail", "Plan 10");
assert.deepEqual(await js("return [...document.querySelectorAll('.trail [data-f^=plan-]')].map(e => e.textContent)"), ["Plan 1", "Plan 2", "Plan 10"]);
assert.equal(await js("return document.querySelector('.trail [data-f*=round]').dataset.f"), "evidence/build-2-round-1.md");
await type("#editor", "own ");
assert.equal(await js("return document.querySelector('#editor').value"), words.slice(0, 3) + "own " + words.slice(3), "the cursor stays where it was");
await click("#r-changes");
await click("#r-files");
await until("the draft to still be there", "return document.querySelector('#editor')?.value.includes('my draft')");
await click("#t-issue");
await press("#p-issue .row", "Low tide");
await has(".dlg", "Leave without saving?");
await press(".dlg button", "Stay");
await gone(".dlg");
assert.ok(await js("return document.querySelector('#editor').value.includes('my draft')"), "an issue doesn't take the place of words that aren't saved");
await click("#unedit");
assert.ok(!existsSync(at("repo/hello.txt")));
done("changes are shown, a yes saves them on the session's own branch");

await size(680);
const original = '.trail [data-f="plan-1.md"]';
await js("const t = document.querySelector('.trail'); t.scrollIntoView({ block: 'center' }); t.querySelector('button').focus()");
assert.ok(await js("const t = document.querySelector('.trail'); return t.scrollWidth <= t.clientWidth && [...t.querySelectorAll('button')].every(b => b.tabIndex === 0)"));
await shot("5-record-narrow");
await type(original, "\uE007");
await has(".doc", "Version 1");
await size(1440);
done("the session record wraps and Enter opens the original plan");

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
await has("#p-usage .meter", "88% used");
await has("#p-usage .plan h3", "SuperGrok");
await has("#p-usage", "API keys, last 30 days");
assert.equal(await js("return /token|project|agent/i.test(document.querySelector('#p-usage').textContent)"), false, "usage is plans and API cost, nothing else");
await shot("7-usage");
done("issues, pull requests and usage are there");

await clear();
await click("#open-setup");
await press("#setup-nav .row", "Models and accounts");
await has("#setup-main article", "2 models");
await has("#set-model", "Fake One");
assert.equal(JSON.parse(readFileSync(at("pi/settings.json"))).defaultModel, "fake-1", "the last model picked is the one Pi keeps");
await shot("8-setup-models");
await press("#setup-nav .row", "Skills");
await click("#setup-main .sw");
await until("Pi to turn the skill off", "return !document.querySelector('#setup-main .sw').checked && !document.querySelector('#setup-main .sw').disabled");
await sleep(300);
assert.deepEqual(JSON.parse(readFileSync(at("pi/settings.json"))).skills, ["-skills/release-notes/SKILL.md"]);
await press("#setup-nav .row", "Plugins");
await type("#plug-find input", "tides\uE007");
await has("#setup-main article", "pi-tides");
await has("#setup-main article .bad", "not reviewed");
await press("#setup-main article button", "Add");
await has(".dlg", "Nobody reviewed pi-tides 1.2.3");
await shot("8-setup-plugins");
await press(".dlg button", "Cancel");
await press("#setup-nav .row", "MCP servers");
await press("#setup-main button", "Add a server");
await type("#fld-name", "docs");
await type("#fld-target", "http://127.0.0.1:1/mcp\uE007");
await has("#setup-main article h3", "docs");
assert.equal(JSON.parse(readFileSync(at("pi/mcp.json"))).mcpServers.docs.url, "http://127.0.0.1:1/mcp");
await press("#setup-nav .row", "Commands");
await press("#setup-main article button", "Edit");
await until("the command's text", "return document.querySelector('#edit')?.value.includes('Put things away')");
await type("#edit", " Now.");
await press("#setup-main button", "Save");
await has("#saved", "Saved.");
assert.match(readFileSync(at("pi/prompts/tidy-up.md"), "utf8"), / Now\.$/);
await press("#setup-main button", "Back");
await press("#setup-nav .row", "Guardrails");
await click("[data-do=judge]");
await press(".opt", "Fake Two");
await has("[data-do=judge]", "Fake Two");
const kept = () => JSON.parse(readFileSync(at("lala/settings.json")));
assert.deepEqual([kept().judge, kept().mode, kept().pi_dir], ["fake/fake-2", "auto", at("pi")]);
for (const time of ["first", "second"]) { // the driver picks as the user, so WebKit remembers it. What a script sets, it doesn't.
  await click("[data-do=mode] option[value=full]");
  await has(".dlg", "Let agents do everything?");
  await shot("8-yolo");
  await press(".dlg button", "Keep asking");
  await gone(".dlg");
  assert.deepEqual([kept().mode, await js("return document.querySelector('[data-do=mode]').value")], ["auto", "auto"], `a no leaves it as it was, the ${time} time`);
}
await pickIn("[data-do=mode]", "full");
await press(".dlg button", "Turn on YOLO");
await has("#setup-main article", "Agents need no permission.");
assert.equal(kept().mode, "full");
await pickIn("[data-do=mode]", "auto");
await has("#setup-main article", "A model judges");
await press("#setup-main button", "Allow a command");
await type("#fld-text", "*\uE007");
await has("#toast", "use YOLO");
await press("#setup-main button", "Allow a command");
await type("#fld-text", "make tides *\uE007");
await until("the command on the list", "return [...document.querySelectorAll('#setup-main article')].some(e => e.textContent.includes('make tides …') && e.textContent.includes('In Tide Clock'))");
await shot("8-setup-guardrails");
await press("#setup-main article button", "Remove");
await has("#setup-main .note", "Nothing yet.");
assert.deepEqual(JSON.parse(readFileSync(at("lala/allowed.json"))), []);
await press("#setup-nav .row", "Ensembles");
await has("#setup-main .crew", "Builder works with the session's model");
await click("[data-do=names] option[value='*']");
await press(".dlg button", "Cancel");
await gone(".dlg");
await click("[data-do=names] option[value='*']");
await type("#fld-v", "kinds of tea\uE007");
await until("the theme to be kept", "return document.querySelector('[data-do=names]').selectedOptions[0].textContent === 'kinds of tea'");
assert.equal(kept().names, "kinds of tea");
await pickIn("[data-do=names]", "sea birds");
await until("the usual theme", "return document.querySelector('[data-do=names]').value === 'sea birds'");
await click("#mem-build-1");
await press(".opt", "Fake Two");
await has("#setup-main .crew", "checks with Fake Two");
assert.match(readFileSync(at("lala/ensembles/build.toml"), "utf8"), /model = "fake\/fake-2"/);
await click("#mem-build-1");
await press(".opt", "The session's model");
await until("the session's model again", "return !document.querySelector('#setup-main').textContent.includes('Fake Two')");
await shot("8-setup-ensembles");
await press("#setup-nav .row", "Schedules");
await press("#setup-main button", "Add a schedule");
await type("#fld-text", "Check the tides");
assert.equal(await js("return document.activeElement.id"), "fld-text", "the first field has the keyboard");
await shot("8-dialog");
await press(".dlg button", "Save");
await has("#setup-main article", "Tide Clock, Monday to Friday at 09:00");
await press("#setup-nav .row", "Hooks");
await press("#setup-main button", "Add a hook");
await type("#fld-run", "true\uE007");
await has("#setup-main article h3", "true");
await press("#setup-nav .row", "Memory");
await until("the memory page", "return document.querySelector('#edit')");
await type("#edit", "- The user likes the sea");
await press("#setup-main button", "Save");
await has("#saved", "Saved.");
for (const s of ["Instructions", "Behaviour", "Projects", "Archive", "Look and keys"]) { await press("#setup-nav .row", s); await has("#setup-main h1", s); await sleep(150); await shot("8-setup-" + s.split(" ")[0].toLowerCase()); }
await click("#setup-done");
done("Setup changes Pi's own files, and Lala's");

await click("#t-inbox");
await type("#hunt-chat", "moon");
await until("one match", "const r = document.querySelectorAll('#inbox .row'); return r.length === 1 && r[0].textContent.includes('Moon phases')");
await js("const h = document.querySelector('#hunt-chat'); h.value = ''; h.dispatchEvent(new Event('input'))");
await has("#inbox h2", "Active");
await click(".left .foot .link");
await clear();
git("init", "--bare", "-q", at("origin.git"));
git("remote", "add", "origin", at("origin.git"));
const received = () => git("ls-remote", "--heads", "origin").split("\n").filter(Boolean);
await type("#m", "push it case-gate\uE007");
await has(".ask pre", "git push origin HEAD");
await has(".ask", "The judge says: You didn't ask for this.");
await sleep(300);
await shot("14-judge");
await click(".ask [data-no]");
await has(".aside", "git push origin HEAD");
await has(".ask h3", "Accept what Build did?");
assert.deepEqual(received(), [], "saying no sends nothing");
await click(".left .foot .link");
await clear();
await type("#m", "push it, you may push case-yes\uE007");
await has(".ask h3", "Accept what Build did?");
await has(".aside", "The judge let git push origin HEAD go ahead. You asked for this.");
assert.equal(received().length, 1, "the judge allowed the first clean branch");
await shot("14-judge-yes");
await click(".left .foot .link");
await clear();
await type("#m", "push it case-always\uE007");
await has(".ask .always", "git push origin HEAD");
await click(".ask .always");
await has(".ask h3", "Accept what Build did?");
assert.equal(received().length, 2, "allowing the next clean push sends its branch");
assert.deepEqual(JSON.parse(readFileSync(at("lala/allowed.json"))), [{ kind: "run", text: "git push origin HEAD", project: "clock" }]);
done("search finds sessions, a push the judge won't pass waits for a yes, and one click allows it for good");

// ---- the terminal, the command centre, going back and deleting
await click("#r-term");
await until("a prompt", "return document.querySelector('#term-screen').textContent.trim().length > 0");
await type("#term-keys", "echo tide $((40+2))\uE007");
await has("#term-screen div", "tide 42");
await shot("11-terminal");
await key("`", { ctrl: true });
await gone("#term");
await key("k", { ctrl: true });
await type("#pop-find", "moon");
await has(".opt", "Moon phases on the dial");
await shot("11-centre");
await press(".opt", "Moon phases");
await has("#title", "Moon phases");
await type("#m", "count this\uE007");
await has(".msg", "I remember 1 messages.");
await type("#m", "count that\uE007");
await has(".msg", "I remember 2 messages.");
await until("the lead to rest", "return document.querySelector('#stop').hidden");
await js("[...document.querySelectorAll('[data-back]')].at(-1).click()");
await has(".dlg", "Go back to here?");
await press(".dlg button", "Go back");
await until("the message back in the box", "return document.querySelector('#m').value === 'count that'");
await until("the old one settled", "return [...document.querySelectorAll('#inbox .row')].filter(e => e.textContent.includes('Moon phases')).length === 2");
await type("#m", "\uE007");
await has(".msg", "I remember 2 messages.");
await until("the lead to rest", "return document.querySelector('#stop').hidden");
await click("#more");
await has(".opt", "Delete");
await shot("11-menu");
await press(".opt", "Delete");
await has(".dlg", "are gone for good");
await shot("11-delete");
await press(".dlg button", "Delete");
await has("#toast", "Deleted.");
await until("it to be gone", "return [...document.querySelectorAll('#inbox .row')].filter(e => e.textContent.includes('Moon phases')).length === 1");
done("a terminal, going anywhere, going back, and deleting a session");

await click("#mode");
await shot("9-other-light");
for (const w of [1000, 390]) {
  await size(w);
  await sleep(300);
  assert.ok(await js("return document.documentElement.scrollWidth <= innerWidth"), "nothing sticks out at " + w);
  await until("the chat to be at its end again at " + w, "const l = document.querySelector('#log'); return l.scrollHeight - l.scrollTop - l.clientHeight < 2");
  await shot(`10-${w}-chat`);
  if (w < 640) for (const p of ["inbox", "files"]) { await click(`.mob [data-go=${p}]`); await shot(`10-${w}-${p}`); }
  await click("#open-setup");
  for (const [page, css, words] of [["Guardrails", "h2", "Always allowed"], ["Ensembles", "h3", "Names"]]) {
    await js("[...document.querySelectorAll('#setup-nav .row')].find(e => e.textContent === arguments[0]).click()", page);
    await has("#setup-main " + css, words);
    assert.ok(await js("return document.documentElement.scrollWidth <= innerWidth"), page + " fits at " + w);
    await shot(`10-${w}-${page.split(" ")[0].toLowerCase()}`);
    if (w < 640) await click("#setup-list");
  }
  await click("#why");
  await has("#setup-main h1", "Why Lala");
  assert.ok(await js("return document.documentElement.scrollWidth <= innerWidth"), "Why Lala fits at " + w);
  await shot(`10-${w}-why`);
  if (w < 640) await click("#setup-list");
  await click("#setup-done");
  if (w < 640) await click(".mob [data-go=chat]");
}
done("it fits a narrow window");

try { await wd("POST", `/session/${id}/window/rect`, { width: 1440, height: 900 }); } catch { execFileSync("xdotool", ["search", "--name", "^Lala$", "windowsize", "--sync", "1440", "900"]); }
await until("the wide window", "return innerWidth > 1400");
await sleep(300); // a list closes when the window changes size
await clear();
await js("document.querySelector('[data-pm]').click()");
await press(".opt", "Delete");
await has(".dlg", "Delete Tide Clock from Lala?");
await has(".dlg", "stays as it is");
await shot("12-delete-project");
await press(".dlg button", "Delete");
await has("#inbox .note", "No projects yet.");
assert.ok(existsSync(at("repo/README.md")) && !git("branch", "--list", "lala/*").trim(), "only Lala's own branches go");
assert.equal(JSON.parse(readFileSync(at("lala/projects.json"))).length, 0);
done("deleting a project takes its sessions and leaves its folder");

// ---- the heart beside the name says where the name is from
for (const [light, open] of [["night", () => click("#why")], ["day", async () => { await js("document.querySelector('#why').focus()"); await type("#why", "\uE007"); }]]) {
  if ((await js("return document.documentElement.dataset.mode")) !== light) await click("#mode");
  await open();
  await has("#setup-main h1", "Why Lala");
  await has("#setup-main p", "is Chinese slang for lesbian. This app is a small celebration of gay culture, in China and everywhere.");
  await js("document.activeElement.blur()");
  await shot("15-why-" + light);
  await click("#setup-done");
}
assert.equal(await js("return document.querySelector('#why').getAttribute('aria-label')"), "Why Lala");
await type("#why", " ");
await has("#setup-main h1", "Why Lala");
assert.deepEqual(await js("return [...document.querySelectorAll('#setup-main [data-url]')].map(e => e.dataset.url)"), ["https://chineserainbownetwork.org/en"]);
assert.ok(!(await js("return document.querySelector('#setup-nav').textContent")).includes("Why"), "only the heart opens it");
await click("#setup-done");
await click("#open-setup");
await has("#setup-main h1", "Models and accounts");
await click("#setup-done");
done("a click or a key on the heart beside the name says where the name is from");

// ---- a slow start: for three seconds the page stops for 0.3 s again and again
const slowly = () => js(`
  const slow = window.slow = {};
  const busy = setInterval(() => { for (const end = performance.now() + 300; performance.now() < end;); }, 400);
  setTimeout(() => clearInterval(busy), 3000);
  // a patch of the closed silk with half of a character on it: it may not change before the silk parts
  const patch = () => { const c = document.querySelector("#wedding canvas"); return c && c.getContext("2d").getImageData(c.width / 2 - 76, c.height * 0.47 - 60, 60, 120).data.reduce((a, b) => (a * 31 + b) | 0, 0); };
  import("./wedding/opening.js").then((m) => {
    slow.from = performance.now();
    m.wed().then(() => { slow.end = performance.now(); });
    const first = patch();
    const look = () => {
      if (!slow.parts && patch() !== first) slow.parts = performance.now();
      if (document.querySelector("#wedding p.on")) slow.line = true;
      if (!slow.end) requestAnimationFrame(look);
    };
    requestAnimationFrame(look);
  });`);
const slow = () => until("the opening to end by itself", "return window.slow?.end && { closed: (slow.parts ?? slow.end) - slow.from, line: !!slow.line, all: slow.end - slow.from }");
await slowly();
const went = await slow();
assert.ok(went.line && went.closed >= 1000 && went.closed < 9000, `the silk hangs still for a second at least, and then it parts: ${JSON.stringify(went)}`);
await slowly();
await until("the silk", "return !!document.querySelector('#wedding canvas')");
await key("x");
await slow().then(({ all }) => assert.ok(all < 3000, `a key ends it while the silk is closed: ${all} ms`));
done(`on a slow start the silk hangs still until the place behind it is painted: ${(went.closed / 1000).toFixed(1)} s`);

// ---- a hidden window gets no frames, and no animation in it ends
await js(`
  const still = window.still = { said: [] }, { requestAnimationFrame: next } = window, { animate } = Element.prototype;
  import("./wedding/opening.js").then((m) => {
    m.wed().then(() => { still.end = performance.now(); window.requestAnimationFrame = next; Element.prototype.animate = animate; });
    const p = document.querySelector("#wedding p");
    still.role = p.getAttribute("role");
    still.hidden = [...document.querySelectorAll("#wedding, #wedding *")].filter((e) => e.getAttribute("aria-hidden")).map((e) => e.localName);
    still.early = p.textContent;
    new MutationObserver((l) => {
      for (const _ of l) still.said.push(p.textContent);
      still.from ??= performance.now();
      window.requestAnimationFrame = () => 0;
      Element.prototype.animate = () => ({ finished: new Promise(() => {}) });
    }).observe(p, { childList: true, characterData: true, subtree: true });
  });`);
const still = await until("the opening to end without frames", "return window.still?.end && { ...still, took: still.end - still.from }");
assert.ok(still.took < 25000 && !(await js("return document.querySelector('#wedding')")), `it ends without frames: ${still.took} ms`);
assert.deepEqual([still.role, still.hidden, still.early, still.said], ["status", ["canvas", "small"], "", [LINE]], "a screen reader gets the line once, and nothing else");
done(`the opening ends in a hidden window too, ${(still.took / 1000).toFixed(1)} s after its frames stopped, and a screen reader gets the line once`);

// ---- the opening can be played again, and turned off
await key(",", { ctrl: true });
await press("#setup-nav .row", "Look and keys");
await press("#setup-main .link", "Play it");
await line();
await click("#wedding");
await gone("#wedding");
await js("document.querySelector('[data-do=wedding]').click()");
await wd("POST", `/session/${id}/refresh`, {});
await until("the wedding, once it is on again", "return !!document.querySelector('#wedding canvas')");
await click("#wedding");
await gone("#wedding");
await watch();
await key(",", { ctrl: true });
await press("#setup-nav .row", "Look and keys");
await js("document.querySelector('[data-do=wedding]').click()");
assert.deepEqual(await js("return wrong"), []);
await sleep(500); // WebKit stores the choice a moment later
await wd("POST", `/session/${id}/refresh`, {});
await watch();
await has("#inbox .note", "No projects yet.");
assert.equal(await js("return document.querySelector('#wedding')"), null);
done("the wedding can be played again and turned off");

assert.deepEqual(await js("return wrong"), []);
await wd("DELETE", `/session/${id}`);
done("no errors, nothing blocked");

// ---- the page's own process ends, and the window comes back by itself. That is where the driver gives up, so from there on this
// uses the mouse and looks at the screen: the same picture is the same session, question, words and light.
driver.kill();
await new Promise((r) => driver.once("exit", r));
mkdirSync(at("back")); json("back/settings.json", { pi_dir: at("pi") });
json("back/projects.json", [{ id: "clock", name: "Tide Clock", path: at("repo") }, { id: "bell", name: "Bell Tower", path: at("bin") }]);
mkdirSync(at("back/sessions/old"), { recursive: true });
json("back/sessions/old/session.json", { id: "old", project: "clock", title: "To be deleted", created: now - 9e5, updated: now - 7200, settled: false, asks: [], run: null, base: null, pending: [] });
const third = spawn("tauri-driver", ["--port", "4444"], { stdio: "inherit", env: { ...process.env, LALA_HOME: at("back"), XDG_DATA_HOME: at("back-data") } });
/// A process this driver started, never anyone else's. /proc/1/stat is "1 (name) state parent ...".
const started = (name) => {
  const all = readdirSync("/proc").filter(Number).flatMap((n) => { try { const [, name, state, up] = readFileSync(`/proc/${n}/stat`, "utf8").match(/\((.*)\) (\S) (\d+)/s); return state === "Z" ? [] : [{ n: +n, name, up: +up }]; } catch { return []; } });
  const below = (n) => all.filter((p) => p.up === n).flatMap((p) => [p, ...below(p.n)]);
  return below(third.pid).find((p) => p.name.startsWith(name))?.n;
};
const close = () => { const n = started("lala-app"); if (n) process.kill(n); third.kill(); };
process.on("exit", close);
const tool = (name, ...l) => execFileSync(name, l.map(String), { stdio: ["ignore", "pipe", "ignore"] }).toString().trim();
const look = (name) => tool("import", "-window", "root", `${shots}/${name}.png`);
const wait = async (what, f) => {
  for (const t = Date.now(); Date.now() - t < 60000; await sleep(100)) { const v = await f(); if (v) return v; }
  look("failed");
  throw new Error(`Waited too long for ${what}. See .cache/shots/failed.png.`);
};
const spot = (css) => js("const r = document.querySelector(arguments[0]).getBoundingClientRect(); return [r.left, r.top, r.width, r.height].map(Math.round)", css);
const hit = ([a, b, w, h]) => tool("xdotool", "mousemove", Math.round(a + w / 2), Math.round(b + h / 2), "click", 1);
/// Does this place look as it did? A few dots may differ: letters are not drawn alike every time.
const same = (name, [a, b, w, h]) => {
  look("18-now");
  const cut = ["-crop", `${w}x${h}+${a}+${b}`, "+repage"];
  return tool("convert", `${shots}/${name}.png`, ...cut, "(", `${shots}/18-now.png`, ...cut, ")", "-metric", "AE", "-fuzz", "8%", "-compare", "-format", "%[distortion]", "info:") < 60;
};
/// The driver's own picture, once the screen shows the same. Without a graphics card the screen can be seconds behind the page.
const caughtUp = async (name, place) => { await shot(name); await wait("the screen to show " + name, () => same(name, place)); };
const silk = () => { const [r, g] = tool("convert", `${shots}/18-now.png`, "-format", "%[fx:p{20,450}.r] %[fx:p{20,450}.g]", "info:").split(" "); return r > 0.4 && g < 0.3; };
const page = () => started("WebKitWebProc");
/// Only one that is past its start, with its threads there. WebKit ends Lala too when a page ends before it said which process it is.
const endPage = async () => { const n = await wait("a page that has started", () => { const n = page(); return n && readdirSync(`/proc/${n}/task`).length > 9 && n; }); process.kill(n, "SIGKILL"); await wait("the page to end", () => page() !== n); };
/// The window keeps the last picture of a page that ended. Only a page that works opens the terminal, so press until it does.
const answers = () => wait("the page to work, with the same shell and what it said", () => { hit(terminal); const ok = same("18-terminal", shell); opened ||= silk(); return ok; });
const stopped = () => { try { return tool("xdotool", "search", "--name", "^Lala's window keeps stopping$"); } catch { return ""; } };
const saved = () => git("log", "--all", "--format=%s").includes("Ring the bell");

await open();
await until("the opening", "return !!document.querySelector('#wedding canvas')");
await key("x");
await gone("#wedding");
for (const words of ["Ring the bell. case-bell", "Paint the door. case-door"]) {
  await click(".left .foot .link");
  await clear();
  await type("#m", words + "\uE007");
  await has("#title", words.slice(0, 13));
  await has(".ask h3", "Accept what Build did?");
}
// What the page keeps for that. Load it again as Lala does, after each way to change the project or session without typing.
const reloaded = async () => { await js("window.before = true; location.hash = '#back'; location.reload()"); await until("the page to load again", "const t = document.querySelector('#toast'); return !window.before && t?.textContent.includes('loaded it again') && (t.hidden = true)"); };
await click(".left .foot .link");
await type("#m", "Oil the hinges");
await press(".pick button", "Bell Tower");
await reloaded();
await until("the draft in the project that was picked", "return document.querySelector('[data-p=bell]')?.getAttribute('aria-pressed') === 'true' && document.querySelector('#m').value === 'Oil the hinges'");
await clear();
await press("#inbox .row", "To be deleted");
await has("#title", "To be deleted");
await js("window.__TAURI__.core.invoke('delete_session', { id: 'old' })"); // as the lala command would
await has("#title", "New session");
await reloaded();
await has("#title", "New session");

await press("#inbox .row", "Ring the bell"); // a new start would open the other one
await has("#title", "Ring the bell");
await has(".doc h1", "Build, round 1");
await click("#mode");
await type("#m", "Not sent yet");
const [all, [a, b, , h], terminal, files, accept, evidence] = [await spot(".panes"), await spot("#title"), await spot("#r-term"), await spot("#r-files"), await spot(".ask .go"), await spot("#files .row[aria-current=true]")];
hit(terminal);
await until("a prompt", "return document.querySelector('#term-screen').textContent.trim().length > 0");
await type("#term-keys", "echo tide $((40+2))\uE007");
await has("#term-screen div", "tide 42");
const shell = await spot("#term");
await caughtUp("18-terminal", shell);
await click("#r-files");
await has(".doc h1", "Build, round 1");
await js("document.activeElement.blur()");
tool("xdotool", "mousemove", 700, 60);
await caughtUp("18-before", all);
assert.ok(!saved());
// A crash of the page doesn't write out its memory, or it takes a minute to come back. Everything else Lala starts keeps that.
const dumps = (n) => readFileSync(`/proc/${n}/coredump_filter`, "utf8").trim();
const bare = async () => { await wait("the page to leave its memory out", () => page() && dumps(page()) === "00000000"); assert.deepEqual([dumps(started("lala-app")), dumps(started("sh"))], [dumps("self"), dumps("self")]); };
await bare();
await endPage();
await wait("a new page", page);
look("18-right-after");
let opened = false;
await answers();
assert.ok(!opened, "the opening doesn't play again");
hit(files);
tool("xdotool", "mousemove", 700, 60);
// The click on the terminal can come before the page has opened the evidence. Then the files start with the goal.
await wait("the window to come back as it was", async () => { if (same("18-before", all)) return true; hit(evidence); tool("xdotool", "mousemove", 700, 60); await sleep(1500); });
look("18-back");
await bare();
hit(accept);
await wait("the work to be saved", saved);
await sleep(1500);
look("18-accepted"); // it shows the files, so the terminal after "Try again" is a new page's
for (let n = 2; n <= 4; n++) { assert.equal(stopped(), "", `it still comes back after ${n - 1}`); await endPage(); }
await wait("Lala to say that it stops trying", stopped);
await sleep(2000);
assert.equal(started("WebKitWebProc"), undefined, "nothing is loaded until the person says so");
look("18-stopped");
tool("xdotool", "key", "Return");
await wait("a page after Try again", page);
await answers();
await wait("the session after Try again", () => same("18-before", [a, b, 150, h]));
close();
await new Promise((r) => third.once("exit", r));
done("when the page's process ends, the window comes back with the session, its question, the words not sent and the terminal, and after four times it asks first");

// ---- a Pi that is there and doesn't work, on a computer where it never did. bin/pi is broken in the way the file says.
const pi = (how) => writeFileSync(at("how"), how);
sh("pi", `case $(cat ${at("how")}) in
  node) exec /usr/bin/env no-node ;;
  old) read l; echo '${JSON.stringify({ type: "extension_ui_request", method: "setStatus", statusKey: "lala:answer", statusText: JSON.stringify({ error: "This Pi is too old for Setup." }) })}'; sleep 5 ;;
  hangs) exec sleep 300 ;;
  *) exec node ${process.env.LALA_PI} "$@" ;;
esac`);
mkdirSync(at("new")); json("new/settings.json", { pi_dir: at("pi") });
execFileSync("git", ["init", "-q", at("harbor")]); json("new/projects.json", [{ id: "harbor", name: "Harbor", path: at("harbor") }]);
const { LALA_PI, ...env } = process.env, other = spawn("tauri-driver", ["--port", "4444"], { stdio: "inherit", env: { ...env, LALA_HOME: at("new"), XDG_DATA_HOME: at("data"), PATH: at("bin") + ":" + process.env.PATH } });
process.on("exit", () => other.kill());
const says = async (words) => { await has(".fresh .ask p", words); await has(".fresh .ask h3", "Pi isn't working"); await has(".fresh .ask pre", "https://pi.dev/install"); };
pi("node");
await open();
await says("no-node");
await shot("16-pi-day");
await js("document.querySelector('#mode').click()");
await shot("16-pi-night");
pi("old");
await click("#again");
await says("too old");
pi("hangs");
await click("#again");
await gone(".fresh .ask");
await sleep(50000); // it gets a minute
await says("took too long");
pi("works");
await click("#again");
await until("Pi to work", "return !document.querySelector('.fresh .ask') && !/Reading|Pick|No Pi/.test(document.querySelector('#b-model').textContent)");
pi("old");
await js("import('./compose.js').then((m) => m.readPi(undefined, true)).then(() => window.readAgain = true)");
await until("another look", "return window.readAgain");
await click(".left .foot .link");
await sleep(1000);
assert.equal(await js("return document.querySelector('.fresh .ask')"), null, "an older good answer still counts");
done("a Pi that hangs, has no Node or is too old gets a card, and Look again clears it");

// ---- a folder without a first commit says so, on a line that wraps when there is little room
for (const w of [1100, 390]) {
  await size(w);
  await until("a line that wraps at " + w, "const b = document.querySelector('#box'); return b.textContent.startsWith('This folder has no commit yet') && b.offsetHeight > 1.5 * parseFloat(getComputedStyle(b).lineHeight)");
  await click("#b-mode");
  await has(".opt", "YOLO");
  await shot(`17-modes-${w}`);
  assert.deepEqual(await js("const l = document.querySelector('#pop-list').getBoundingClientRect(); return [...document.querySelectorAll('.opt')].filter(o => { const r = o.getBoundingClientRect(); return r.height && r.top >= l.top - 1 && r.bottom <= l.bottom + 1 && r.top >= 0 && r.bottom <= innerHeight; }).map(o => o.querySelector('span').textContent)"), ["Ask first", "Auto", "Plan", "YOLO"], "the menu shows every mode at " + w);
  await js("document.querySelector('#mode').click()");
  await shot(`17-modes-${w}-other-light`);
  await js("document.querySelector('#pop').hidePopover()");
}
await wd("DELETE", `/session/${id}`);
done("the mode menu shows every mode above a line that wraps");
process.exit(0);
