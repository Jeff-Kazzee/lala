// The next version of Lala, installed over the published 0.1.0 the way a person does it. The try-update workflow runs
// this on a fresh machine from GitHub, and only there: it installs Lala and uses the real home folder.
// node dev/try-update.mjs <folder with the new installer> <folder for pictures> <closed|closed-keep|open>
// closed: Lala is closed first, and every question of the installer gets its own suggestion. closed-keep: the same, but
// "Do not uninstall" is picked. open: Lala 0.1.0 is still open. The last two are for Windows.
import { spawn, execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { DatabaseSync } from "node:sqlite";
import { mkdirSync, writeFileSync, writeSync, readFileSync, readdirSync, existsSync, statSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join, resolve, basename } from "node:path";
import assert from "node:assert/strict";

if (!process.env.GITHUB_ACTIONS) throw new Error("This installs Lala and writes to the home folder. It only runs on GitHub's machines.");
const [fresh, shots] = process.argv.slice(2, 4).map((p) => resolve(p)), way = process.argv[4];
const WIN = process.platform === "win32", OLD = "0.1.0", NEW = "0.1.1", RELEASE = `https://github.com/Jeff-Kazzee/lala/releases/download/v${OLD}/`;
const home = homedir(), lala = join(home, "Lala"), pi = join(home, ".pi/agent"), project = join(home, "Tide Clock"), marker = ["qz7tidemark", "k9lanternx"];
const { LOCALAPPDATA: local, APPDATA: roaming, ProgramData: everyone, PUBLIC: open4all } = process.env;
const exe = WIN ? join(local, "Lala/lala-app.exe") : "/usr/bin/lala-app", app = "lala-app.exe";
const sleep = (s) => new Promise((r) => setTimeout(r, s * 1000)), log = (t) => writeSync(1, t + "\n");
const run = (program, args, o) => execFileSync(program, args, { timeout: 300_000, maxBuffer: 1e9, ...o })?.toString() ?? "";
const shell = (line) => run("powershell.exe", ["-NoProfile", "-Command", line]);
const json = (p, v) => { mkdirSync(join(p, ".."), { recursive: true }); writeFileSync(p, JSON.stringify(v)); };
const read = (p) => JSON.parse(readFileSync(p, "utf8"));
const wait = async (what, f, seconds = 60) => { for (const t = Date.now(); Date.now() - t < seconds * 1000; await sleep(0.4)) { const v = await f(); if (v) return v; } throw new Error("Waited too long for " + what); };
mkdirSync(shots, { recursive: true });
let nth = 0;
const picture = (name) => join(shots, `${String(++nth).padStart(2, "0")}-${name}.png`);

// ---- the screen, and other programs' windows

const hand = (...a) => run("powershell.exe", ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", resolve("dev/try-update.ps1"), ...a.map(String)]);
const windows = (programs) => JSON.parse(hand("list", programs) || "[]");
/// The whole screen, as a person sees it.
function screen(name) {
  const to = picture(name);
  if (WIN) shell(`Add-Type -AssemblyName System.Windows.Forms, System.Drawing; $b = [Windows.Forms.SystemInformation]::VirtualScreen; $i = New-Object Drawing.Bitmap $b.Width, $b.Height; [Drawing.Graphics]::FromImage($i).CopyFromScreen($b.Location, [Drawing.Point]::Empty, $b.Size); $i.Save('${to}')`);
  else run("import", ["-window", "root", to]);
  log("     picture " + basename(to));
}
/// Lala's processes and windows, for the log.
const look = () => { if (WIN) log("     running: " + (shell("Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'lala|WerFault' -or $_.CommandLine -match 'dev.jeffkazzee.lala' } | ForEach-Object { \"$($_.ProcessId) from $($_.ParentProcessId), $($_.CreationDate.ToString('HH:mm:ss')): $($_.CommandLine)\".Substring(0, [Math]::Min(260, \"$($_.ProcessId) from $($_.ParentProcessId), $($_.CreationDate.ToString('HH:mm:ss')): $($_.CommandLine)\".Length)) }").trim().replaceAll("\n", "\n       ") || "nothing of Lala's") + `\n     windows: ${windows("lala-app").map((w) => `"${w.title}" ${w.kind}`).join(", ") || "none"}`); };
const running = () => (WIN ? /lala-app/i.test(run("tasklist", ["/FI", `IMAGENAME eq ${app}`, "/FO", "CSV", "/NH"])) : (() => { try { return !!run("pgrep", ["-x", "lala-app"]).trim(); } catch { return false; } })());

// ---- Lala's own window: over WebView2's debugging port on Windows, over WebDriver on Linux

let page, driver, id, n = 0;
const wd = async (method, path, body) => {
  const r = await fetch("http://127.0.0.1:4444" + path, { method, body: body && JSON.stringify(body) }), v = (await r.json()).value;
  if (!r.ok) throw new Error(`${path}: ${v?.message || v?.error || r.status}`);
  return v;
};
const cdp = (method, params = {}) => new Promise((r, no) => {
  if (page?.readyState !== WebSocket.OPEN) return no(new Error("Lala's window is gone"));
  const me = ++n, to = page, end = (f, v) => { clearTimeout(late); to.removeEventListener("message", on); to.removeEventListener("close", gone); f(v); };
  const on = ({ data }) => { const v = JSON.parse(data); if (v.id === me) v.error ? end(no, new Error(v.error.message)) : end(r, v.result); };
  const gone = () => end(no, new Error("Lala's window is gone")), late = setTimeout(() => end(no, new Error("Lala's window doesn't answer")), 60_000);
  to.addEventListener("message", on);
  to.addEventListener("close", gone);
  to.send(JSON.stringify({ id: me, method, params }));
});
const js = async (expression) => {
  if (!WIN) return wd("POST", `/session/${id}/execute/sync`, { script: `return (${expression})`, args: [] });
  const r = await cdp("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
  if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description);
  return r.result.value;
};
const q = JSON.stringify, $ = (css) => `document.querySelector(${q(css)})`;
const until = (what, expression, seconds) => wait(what, () => js(expression), seconds).catch(async (e) => { throw new Error(`${e.message}. The page says: ${await js("document.body.innerText").catch((x) => x.message)}`); });
const press = (css) => until("something to press: " + css, `(() => { const e = ${$(css)}; e?.click(); return !!e; })()`, 20);
const type = async (css, text, enter = true) => {
  assert.ok(await js(`(() => { const e = ${$(css)}; e?.focus(); return !!e && document.activeElement === e; })()`), `nobody can type in ${css} now`);
  if (!WIN) return wd("POST", `/session/${id}/element/${Object.values(await wd("POST", `/session/${id}/element`, { using: "css selector", value: css }))[0]}/value`, { text: text + (enter ? "\uE007" : "") });
  await cdp("Input.insertText", { text });
  if (enter) for (const type of ["keyDown", "keyUp"]) await cdp("Input.dispatchKeyEvent", { type, key: "Enter", code: "Enter", windowsVirtualKeyCode: 13, text: type === "keyDown" ? "\r" : undefined });
};
const shot = async (name) => {
  await sleep(1);
  const to = picture(name);
  writeFileSync(to, Buffer.from(WIN ? (await cdp("Page.captureScreenshot")).data : await wd("GET", `/session/${id}/screenshot`), "base64"));
  log("     picture " + basename(to));
};
/// Opens Lala from where it was installed, or takes the window that the installer opened.
async function open() {
  if (WIN) {
    run("reg", ["add", "HKLM\\Software\\Policies\\Microsoft\\Edge\\WebView2\\AdditionalBrowserArguments", "/v", app, "/d", "--remote-debugging-port=9222", "/f"]);
    if (!running()) spawn(exe, { stdio: "ignore", detached: true }).unref();
    page = await wait("Lala's window", async () => {
      try {
        const all = await (await fetch("http://127.0.0.1:9222/json", { signal: AbortSignal.timeout(5000) })).json(), to = new WebSocket(all.find((t) => t.type === "page").webSocketDebuggerUrl);
        return await new Promise((r) => { to.onopen = () => r(to); to.onerror = () => r(null); setTimeout(() => r(null), 5000); });
      } catch { return null; }
    }, 90);
  } else {
    driver = spawn("WebKitWebDriver", ["--port=4444"], { stdio: "inherit", env: { ...process.env, TAURI_AUTOMATION: "true", TAURI_WEBVIEW_AUTOMATION: "true" } });
    let why;
    await wait("Lala's window", async () => { try { return id = (await wd("POST", "/session", { capabilities: { alwaysMatch: { "webkitgtk:browserOptions": { binary: exe, args: [] } } } })).sessionId; } catch (e) { why = e; await sleep(1); } }, 60).catch((e) => { throw new Error(e.message, { cause: why }); });
  }
  await until("the page", `document.readyState === "complete" && !document.body.classList.contains("wait")`);
  await sleep(3); // any key ends the opening
  await js("dispatchEvent(new KeyboardEvent('keydown', { key: 'x', bubbles: true }))");
  await until("the opening to end", "!document.querySelector('#wedding')");
  await sleep(1);
}
/// Closes the window with its cross and waits for the program to end by itself.
async function close() {
  if (WIN) hand("close", "^lala-app$"); else run("wmctrl", ["-c", "Lala"]);
  try { await wait("Lala to end by itself", () => !running(), 60); } catch (e) { look(); throw e; } finally { page?.close(); driver?.kill(); page = driver = id = null; }
  await sleep(2);
}

// ---- what a person has in Lala

const sessions = `[...document.querySelectorAll("#inbox .row[data-s]")].map((e) => ({ id: e.dataset.s, title: e.querySelector("span").textContent }))`;
const chat = `[...document.querySelectorAll("#old .msg")].map((e) => { const c = e.cloneNode(true); c.querySelectorAll("button").forEach((b) => b.remove()); return c.textContent.trim(); })`;
const said = (words) => until(`"${words}"`, `${$("#old")}.innerText.includes(${q(words)})`, 120);
const model = () => until("the model", `${$("#b-model")}.textContent.includes("Fake One")`, 120);
const setup = async (part) => {
  if (!(await js(`${$("#setup")}.offsetWidth > 0`))) await press("#open-setup");
  await until(`${part} in Setup`, `(() => { const b = [...document.querySelectorAll("#setup-nav button")].find((b) => b.textContent.trim() === ${q(part)}); b?.click(); return !!b && ${$("#setup-main h1")}?.textContent === ${q(part)}; })()`);
};
/// The system's own window for picking a folder.
async function pickFolder(path) {
  if (WIN) {
    const w = await wait("the folder window", () => windows("^lala-app$").find((w) => w.kind === "#32770"), 30);
    log(`     the folder window "${w.title}"`);
    const field = w.in.find((c) => c.kind === "Edit" && c.id === 1152) ?? w.in.filter((c) => c.kind === "Edit").at(-1), ok = w.in.find((c) => c.kind === "Button" && c.id === 1);
    hand("fill", field.h, path);
    await sleep(1);
    screen("the-folder-window");
    log("     " + hand("press", ok.h, "mouse").trim());
    return wait("the folder window to go", () => !windows("^lala-app$").some((w) => w.kind === "#32770"), 20);
  }
  const x = (...a) => { try { return run("xdotool", a).trim(); } catch { return ""; } }, find = () => x("search", "--onlyvisible", "--name", "Folder|Open|Select").split("\n").at(-1);
  const w = await wait("the folder window", find, 30);
  x("windowactivate", "--sync", w);
  await sleep(0.5);
  x("key", "slash");
  await sleep(0.8);
  x("type", "--delay", "20", path.slice(1));
  await sleep(0.8);
  screen("the-folder-window");
  x("key", "Delete");
  x("key", "Return");
  await wait("the folder window to go", () => !find(), 20);
}
const files = () => readdirSync(lala).filter((f) => /^(lala|mazu)\.(db|damaged)/.test(f));
/// Which database files have a marker in them. Looks at the bytes, and at every row a database gives back.
function marked() {
  const found = [], skipped = [];
  for (const f of files()) {
    try { const b = readFileSync(join(lala, f)); if (marker.some((m) => b.includes(m))) found.push(f); } catch (e) { skipped.push(`${f}: ${e.code}`); }
    if (!f.endsWith(".db")) continue;
    const db = new DatabaseSync(join(lala, f), { readOnly: true });
    try {
      for (const { name } of db.prepare("SELECT name FROM sqlite_master WHERE type = 'table'").all()) {
        const rows = db.prepare(`SELECT * FROM "${name}"`).all();
        if (marker.some((m) => rows.some((r) => Object.values(r).some((v) => String(v).includes(m))))) found.push(`${f}, table ${name}`);
      }
    } finally { db.close(); }
  }
  log(`     looked at ${files().map((f) => `${f} (${statSync(join(lala, f)).size})`).join(", ")}${skipped.length ? `, but not at ${skipped}` : ""}. A marker is in: ${found.join(", ") || "none"}`);
  return { found, skipped };
}
/// What Lala keeps in files, to compare.
const kept = () => ({ projects: read(join(lala, "projects.json")), mode: read(join(lala, "settings.json")).mode, server: read(join(pi, "mcp.json")), chats: Object.fromEntries(readdirSync(join(lala, "sessions")).map((s) => [s, readFileSync(join(lala, "sessions", s, "chat.jsonl"), "utf8")])) });

// ---- installing

/// The setup program, page by page, with a picture and all the words of each. `pick` is what to choose where it asks.
async function wizard(file, name, pick) {
  const words = (w) => [w.title, ...w.in.filter((c) => c.text.trim()).map((c) => `${c.text.replace(/\s+/g, " ").trim()}${c.kind === "Button" ? ` [button ${c.id}${c.on ? "" : ", off"}${c.checked ? ", checked" : ""}]` : ""}`)].join(" | ");
  let ended = null, last = "", still = 0, pages = 0;
  const seen = [], setup = spawn(file, { stdio: "ignore" });
  setup.on("error", (e) => (ended = e.message));
  setup.on("exit", (code) => (ended ??= code));
  for (const t = Date.now(); ended === null; await sleep(0.7)) {
    if (Date.now() - t > 180_000) { screen(name + "-stuck"); setup.kill(); throw new Error("The setup program never ended. It says: " + last); }
    const all = windows("setup|uninst|^Un").filter((w) => w.in.length);
    // A question on top of the page comes first, then the old version's own uninstaller, then the setup program.
    const w = all.filter((w) => w.on).sort((a, b) => a.in.length - b.in.length || /setup/i.test(a.by) - /setup/i.test(b.by))[0];
    if (!w) continue;
    const now = words(w);
    still = now === last ? still + 1 : 0;
    if (now !== last) { last = now; continue; }
    if (still !== 1 && still % 15) continue; // it stood still once, or nothing came of pressing it
    if (still === 1 && !seen.includes(now)) { seen.push(now); log(`     ${w.by} says: ${now}`); screen(`${name}-${++pages}`); }
    const radio = pick && w.in.find((c) => c.text.replace("&", "") === pick && !c.checked);
    if (radio) { log(`     picks "${pick}": ${hand("press", radio.h, "mouse").trim()}`); continue; }
    const go = w.in.find((c) => c.kind === "Button" && c.id === 1 && c.on);
    // The mouse first. If the page stays, the other two ways, one after the other.
    if (go) log(`     presses "${go.text}": ${hand("press", go.h, ["mouse", "message", "enter"][Math.floor(still / 15) % 3]).trim()}`);
    if (still === 45) log("     what runs now:\n" + shell("Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'lala|setup|webview|consent|WerFault' } | ForEach-Object { \"$($_.ProcessId) from $($_.ParentProcessId): $($_.CommandLine)\" }"));
  }
  log(`     the setup program ended with ${ended}`);
  assert.equal(ended, 0);
  return seen;
}
const find = (dir, end) => { const f = readdirSync(dir, { recursive: true }).find((f) => f.endsWith(end)); return f && join(dir, f); };
const versions = () => (WIN ? shell(`(Get-Item '${exe}').VersionInfo | ForEach-Object { "$($_.ProductVersion) $($_.FileVersion)" }`).trim() : run("dpkg-query", ["-W", "-f", "${Version} ${Status}", "lala"]).trim());

const steps = [];
/// `must`: nothing after it makes sense without it.
const step = (what, f, must) => steps.push({ what, f, must, how: "did not run" });

let before, mine, talk, titles, old, next;

step("the published 0.1.0 is what its list of checksums says", async () => {
  const get = async (name) => { const r = await fetch(RELEASE + name); if (!r.ok) throw new Error(`${name}: ${r.status}`); return Buffer.from(await r.arrayBuffer()); };
  const name = WIN ? `Lala_${OLD}_x64-setup.exe` : `Lala_${OLD}_amd64.deb`, body = await get(name), sum = createHash("sha256").update(body).digest("hex");
  const line = (await get("SHA256SUMS.txt")).toString().split("\n").find((l) => l.trim().endsWith(name));
  assert.equal(sum, line?.trim().split(/\s+/)[0]);
  old = join(tmpdir(), name);
  writeFileSync(old, body);
  next = find(fresh, WIN ? "-setup.exe" : ".deb");
  assert.ok(next && basename(next).includes(`_${NEW}_`), `the new one is ${next}`);
  log(`     ${name} ${sum}\n     ${basename(next)} ${createHash("sha256").update(readFileSync(next)).digest("hex")}`);
}, true);

step("0.1.0 installs", async () => {
  for (const p of [lala, exe, pi]) assert.ok(!existsSync(p), `${p} is here already, so this machine is not fresh`);
  if (WIN) { await wizard(old, "install-old"); await sleep(20); screen("after-install-old"); look(); } else log(run("sudo", ["apt-get", "install", "-y", old]).split("\n").slice(-6).join("\n"));
  assert.ok(existsSync(exe));
  log("     installed: " + versions());
  assert.ok(versions().startsWith(OLD));
}, true);

step("Pi and the pretend model are ready", async () => {
  const [[name, v]] = Object.entries(read("dev/pi/package.json").dependencies), to = WIN ? join(roaming, "npm") : join(home, ".npm-global");
  mkdirSync(to, { recursive: true });
  const args = ["install", "-g", "--ignore-scripts", "--no-audit", "--no-fund", "--prefix", to, `${name}@${v}`];
  log("     " + (WIN ? shell(`npm.cmd ${args.map((a) => `'${a}'`).join(" ")}; exit $LASTEXITCODE`) : run("npm", args)).trim());
  const m = spawn(process.execPath, ["cli/tests/fake-model.mjs"], { stdio: ["ignore", "pipe", "inherit"] });
  process.on("exit", () => m.kill());
  const port = String(await new Promise((r, no) => { m.stdout.once("data", r); m.once("exit", () => no(new Error("the pretend model didn't start"))); })).trim();
  json(join(pi, "settings.json"), { defaultProvider: "fake", defaultModel: "fake-1" });
  json(join(pi, "models.json"), { providers: { fake: { baseUrl: `http://127.0.0.1:${port}/v1`, apiKey: "none", api: "openai-completions", models: [{ id: "fake-1", name: "Fake One" }] } } });
  mkdirSync(project, { recursive: true });
  writeFileSync(join(project, "README.md"), "# Tide Clock\n");
}, true);

step("in 0.1.0: a project, two sessions, a setting and a server", async () => {
  if (WIN && running()) { log("     the installer opened Lala itself. It is closed once, so that it finds Pi and the window can be read"); await close(); }
  await open();
  await press("#add");
  await pickFolder(project);
  await until("the project", `${$("#inbox")}.innerText.includes("Tide Clock")`);
  await model();
  await type("#m", "count this");
  await said("I remember 1 messages.");
  await type("#m", "count the pagoda clocks");
  await said("I remember 2 messages.");
  mine = await js(`${$('#inbox .row[aria-current="true"]')}.dataset.s`);
  await press(".left .foot .link");
  await model();
  await type("#m", "count the boats");
  await said("count the boats");
  await said("I remember 1 messages.");
  await setup("Guardrails");
  await js(`(() => { const s = ${$('[data-do="mode"]')}; s.value = "ask"; s.dispatchEvent(new Event("change", { bubbles: true })); })()`);
  await wait("the setting", () => existsSync(join(lala, "settings.json")) && read(join(lala, "settings.json")).mode === "ask", 20);
  await setup("MCP servers");
  await press('[data-do="mcp-add"]');
  await until("the question", `!!${$("#fld-target")}`);
  await type("#fld-name", "docs", false);
  await type("#fld-target", `http://127.0.0.1:1/mcp?marker=${marker.join("-")}`);
  await until("the server", `[...document.querySelectorAll("#setup-main article h3")].some((e) => e.textContent.trim() === "docs")`, 120);
  await press("#setup-done");
  await setup("MCP servers");
  await shot("old-setup");
  await setup("Guardrails");
  await shot("old-setting");
  await press("#setup-done");
  await press(`#inbox .row[data-s="${mine}"]`);
  await said("I remember 2 messages.");
  [talk, titles] = [await js(chat), await js(sessions)];
  log(`     the chat: ${q(talk)}\n     the sessions: ${q(titles)}`);
  assert.equal(titles.length, 2);
  await shot("old-session");
  screen("old-whole-screen");
}, true);

step("0.1.0 keeps a marker in its database, so looking for it later means something", async () => {
  await wait("a marker in the database", () => marked().found.length, 30);
});

step(way === "open" ? "0.1.0 stays open" : "0.1.0 closes with its cross", async () => {
  if (way !== "open") await close(); else assert.ok(running());
  before = kept();
}, true);

step("0.1.1 installs over it, and this test removed nothing first", async () => {
  if (WIN) {
    const seen = await wizard(next, "install-new", way === "closed-keep" ? "Do not uninstall" : undefined);
    if (way === "open") assert.ok(seen.some((s) => /is running/i.test(s)), "it says that Lala is running");
    await sleep(20);
    screen("after-install-new");
    look();
  } else log(run("sudo", ["apt-get", "install", "-y", next]).split("\n").slice(-8).join("\n"));
  page = null;
  log("     installed: " + versions());
  assert.ok(versions().startsWith(NEW), versions());
}, true);

step("every file of a person's work is still the same", async () => assert.deepEqual(kept(), before));

step("0.1.1 opens", async () => {
  if (WIN) log(`     the installer ${running() ? "opened Lala itself" : "did not open Lala"}`);
  await open();
  screen("new-whole-screen");
  if (WIN) {
    const at = shell(`(Get-Process lala-app).Path`).trim();
    log("     running from " + at);
    assert.equal(at.toLowerCase(), exe.toLowerCase());
  }
}, true);

step("the project, both sessions and the whole chat are there", async () => {
  await until("the project", `${$("#inbox")}.innerText.includes("Tide Clock")`);
  const now = await js(sessions), order = (l) => l.toSorted((a, b) => a.id.localeCompare(b.id));
  assert.deepEqual(order(now), order(titles));
  await press(`#inbox .row[data-s="${mine}"]`);
  await said("I remember 2 messages.");
  assert.deepEqual(await js(chat), talk);
  await shot("new-session");
});

step("the search finds the old chat, and only that one", async () => {
  const hunt = (words) => js(`(() => { const e = ${$("#hunt-chat")}; e.value = ${q(words)}; e.dispatchEvent(new Event("input", { bubbles: true })); })()`);
  try {
    await hunt("pagoda");
    await until("what it found", `/^Found/i.test(${$("#inbox")}.innerText.trim())`, 30);
    assert.deepEqual((await js(sessions)).map((s) => s.id), [mine]);
    await shot("new-search");
  } finally { await hunt(""); }
  await until("the whole list again", `${sessions}.length === 2`);
});

step("a new message in the old session works, and it remembers the chat", async () => {
  await press(`#inbox .row[data-s="${mine}"]`);
  await model();
  await type("#m", "count once more");
  await said("I remember 3 messages.");
  await shot("new-message");
  const now = kept().chats[mine];
  assert.ok(now.startsWith(before.chats[mine]) && now.length > before.chats[mine].length, "the chat's file only grew");
});

step("the setting and the server are there", async () => {
  await setup("Guardrails");
  assert.equal(await js(`${$('[data-do="mode"]')}.value`), "ask");
  await shot("new-setting");
  await setup("MCP servers");
  await until("the server with its address", `[...document.querySelectorAll("#setup-main article")].some((e) => e.querySelector("h3")?.textContent.trim() === "docs" && e.textContent.includes("127.0.0.1:1/mcp"))`, 120);
  await shot("new-setup");
  await press("#setup-done");
});

step("only one Lala is installed", async () => {
  if (WIN) {
    const list = (line) => JSON.parse(shell(`ConvertTo-Json -Compress @(${line})`) || "[]");
    const apps = list(`Get-ItemProperty HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*, HKLM:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\*, HKLM:\\Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\* -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -match 'lala' } | ForEach-Object { "$($_.DisplayName) $($_.DisplayVersion) in $($_.InstallLocation)" }`);
    const folders = [local, join(local, "Programs"), process.env.ProgramFiles, process.env["ProgramFiles(x86)"]].filter((d) => existsSync(d)).flatMap((d) => readdirSync(d).filter((f) => /^lala/i.test(f)).map((f) => join(d, f)));
    const links = (dirs) => dirs.filter((d) => existsSync(d)).flatMap((d) => readdirSync(d, { recursive: true }).filter((f) => /lala[^\\]*\.lnk$/i.test(f)).map((f) => join(d, f)));
    const menu = links([join(roaming, "Microsoft/Windows/Start Menu"), join(everyone, "Microsoft/Windows/Start Menu")]), desk = links([join(home, "Desktop"), join(open4all, "Desktop")]);
    log(`     apps: ${q(apps)}\n     program folders: ${q(folders)}, with ${readdirSync(folders[0]).join(", ")}\n     start menu: ${q(menu)}\n     desktop: ${q(desk)}`);
    assert.equal(apps.length, 1);
    assert.ok(apps[0].includes(NEW));
    assert.equal(folders.length, 1);
    assert.equal(menu.length, 1);
    assert.ok(desk.length <= 1);
    return;
  }
  const packages = run("dpkg", ["-l"]).split("\n").filter((l) => /lala/i.test(l)), dirs = ["/usr/share/applications", "/usr/local/share/applications", join(home, ".local/share/applications")];
  const entries = dirs.filter((d) => existsSync(d)).flatMap((d) => readdirSync(d, { recursive: true }).filter((f) => /lala.*\.desktop$/i.test(f)).map((f) => join(d, f)));
  log(`     packages: ${q(packages)}\n     desktop entries: ${q(entries)}`);
  assert.equal(packages.length, 1);
  assert.match(packages[0], /^ii\s+lala\s+0\.1\.1\s/);
  assert.equal(entries.length, 1);
});

step("a marker is in no database file, while Lala is open", async () => assert.deepEqual(marked().found, []));
step("0.1.1 closes with its cross, and opens once more with everything there", async () => {
  await close();
  await open();
  await press(`#inbox .row[data-s="${mine}"]`);
  await said("I remember 3 messages.");
  await close();
});
step("a marker is in no database file, after Lala was closed", async () => {
  assert.ok(!running());
  const { found, skipped } = marked();
  assert.deepEqual(skipped, []);
  assert.deepEqual(found, []);
});

// ---- run them all

setTimeout(() => { log("FAIL this takes too long, so it ends here"); process.exit(1); }, 38 * 60_000).unref();
process.on("exit", () => {
  driver?.kill();
  const how = `How it went on ${WIN ? "Windows" : "Linux"}, ${way}:\n` + steps.map((s) => `${s.how.padEnd(12)} ${s.what}`).join("\n");
  log("\n" + how);
  writeFileSync(join(shots, "how-it-went.txt"), how + "\n");
  if (process.env.GITHUB_STEP_SUMMARY) writeFileSync(process.env.GITHUB_STEP_SUMMARY, "```\n" + how + "\n```\n", { flag: "a" });
  process.exitCode = steps.every((s) => s.how === "ok") ? 0 : 1;
});
if (!WIN) { spawn("openbox", { stdio: "ignore" }).on("error", (e) => log(e.message)); await sleep(2); }
for (const s of steps) {
  s.how = "did not end";
  try { await s.f(); s.how = "ok"; log("ok   " + s.what); } catch (e) {
    s.how = "FAIL";
    log(`FAIL ${s.what}\n${e.stack}${e.cause ? `\ncaused by ${e.cause}` : ""}`);
    try { screen("failed"); } catch (x) { log(`     no picture: ${x.message}`); }
    if (s.must) break;
  }
}
process.exit();
