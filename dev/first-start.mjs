// A stranger's first minute on Windows, and what the app connects to there. The first-start workflow runs this on a
// machine it may take apart: it hides Git and Node, installs Lala and Pi like a person would, and removes Lala again.
// Every step stands on its own: it gets the window, the project and Pi by itself, whatever happened before it.
// node dev/first-start.mjs <installer> <folder for pictures>
import { spawn, execFileSync } from "node:child_process";
import { mkdirSync, writeFileSync, writeSync, readFileSync, existsSync, renameSync, rmSync, cpSync } from "node:fs";
import { join, resolve } from "node:path";
import assert from "node:assert/strict";

const [setup, shots] = process.argv.slice(2).map((p) => resolve(p)), sleep = (s) => new Promise((r) => setTimeout(r, s * 1000));
const { USERPROFILE: home, LOCALAPPDATA: local, APPDATA: roaming, ProgramFiles: programs, SystemRoot: win } = process.env;
const exe = join(local, "Lala", "lala-app.exe"), app = "lala-app.exe", ps = join(win, "System32/WindowsPowerShell/v1.0/powershell.exe");
const run = (program, args, o) => execFileSync(program, args, { timeout: 300_000, maxBuffer: 1e9, ...o });
const shell = (line) => run(ps, ["-NoProfile", "-Command", line]).toString();
const json = (p, v) => { mkdirSync(join(p, ".."), { recursive: true }); writeFileSync(p, JSON.stringify(v)); };
mkdirSync(shots, { recursive: true });
/// Written at once, so nothing is lost when the test ends.
const log = (text) => writeSync(1, text + "\n");

// What Windows itself has, and nothing a developer added.
const bare = Object.fromEntries(Object.entries(process.env).filter(([k]) => !/^(path$|lala_|pi_|node|npm)/i.test(k)));
bare.Path = [join(win, "System32"), win, join(win, "System32/Wbem"), join(win, "System32/WindowsPowerShell/v1.0")].join(";");

// ---- the window, over the debugging port of WebView2. It is opened by a policy, because WebView2 doesn't listen to
// environment variables in a program that runs as administrator, as everything does on GitHub's machines.
let lala, page, worn, over = "it was never started", heard = [], n = 0; // over: how Lala ended
async function open(env) {
  if (lala) await close();
  if (env === bare) place();
  run("reg", ["add", "HKLM\\Software\\Policies\\Microsoft\\Edge\\WebView2\\AdditionalBrowserArguments", "/v", app, "/d", "--remote-debugging-port=9222", "/f"]);
  // Without the installer the rest can still be seen with the program it was made from.
  lala = spawn(existsSync(exe) ? exe : resolve("target/release", app), { env, stdio: "ignore" });
  over = "";
  lala.on("error", (e) => { over = e.message; });
  lala.on("exit", (code) => { over = `it ended with ${code}`; });
  pids.push(lala.pid);
  for (const t = Date.now(); ; await sleep(1)) {
    try {
      const all = await (await fetch("http://127.0.0.1:9222/json", { signal: AbortSignal.timeout(5000) })).json();
      page = new WebSocket(all.find((t) => t.type === "page").webSocketDebuggerUrl);
      await new Promise((r, no) => { page.onopen = r; page.onerror = no; setTimeout(no, 5000); });
      break;
    } catch (e) { if (over) throw new Error(`Lala didn't start: ${over}`); if (Date.now() - t > 90_000) throw new Error("Lala's window never opened", { cause: e }); }
  }
  worn = env;
  // What goes wrong inside the page, for when a step fails.
  heard = [];
  page.addEventListener("message", ({ data }) => { const v = JSON.parse(data); if (/exceptionThrown|entryAdded/.test(v.method)) heard.push(JSON.stringify(v.params).slice(0, 600)); });
  for (const what of ["Runtime.enable", "Log.enable"]) await cdp(what);
}
/// The window that is open, if it was started this way, or a new one.
const same = async (env) => { if (page?.readyState !== WebSocket.OPEN || worn !== env) { await open(env); await skip(); } };
/// The whole screen, for when there is no page to ask.
const desktop = (name) => shell(`Add-Type -AssemblyName System.Windows.Forms, System.Drawing; $b = [Windows.Forms.SystemInformation]::VirtualScreen; $i = New-Object Drawing.Bitmap $b.Width, $b.Height; [Drawing.Graphics]::FromImage($i).CopyFromScreen($b.Location, [Drawing.Point]::Empty, $b.Size); $i.Save('${join(shots, name + ".png")}'); Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'lala|webview' } | ForEach-Object { $_.CommandLine }`);
const close = async () => { page?.close(); try { run("taskkill", ["/IM", app], { stdio: "ignore" }); } catch { /* gone already */ } await sleep(4); try { run("taskkill", ["/T", "/F", "/PID", String(lala?.pid)], { stdio: "ignore" }); } catch { /* it closed by itself */ } await sleep(2); lala = null; };
/// Ask the page. A window that is gone, or closes meanwhile, says nothing at all, so that is an error here.
const cdp = (method, params = {}) => new Promise((r, no) => {
  const id = ++n, to = page, end = (f, v) => { clearTimeout(late); to.removeEventListener("message", on); to.removeEventListener("close", gone); f(v); };
  const on = ({ data }) => { const v = JSON.parse(data); if (v.id === id) v.error ? end(no, new Error(v.error.message)) : end(r, v.result); };
  if (page?.readyState !== WebSocket.OPEN) return no(new Error("Lala's window is gone"));
  const gone = () => end(no, new Error("Lala's window is gone")), late = setTimeout(() => end(no, new Error("Lala's window doesn't answer")), 60_000);
  to.addEventListener("message", on);
  to.addEventListener("close", gone);
  to.send(JSON.stringify({ id, method, params }));
});
const js = async (expression) => { const r = await cdp("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }); if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description); return r.result.value; };
const shot = async (name) => { await sleep(1); writeFileSync(join(shots, name + ".png"), Buffer.from((await cdp("Page.captureScreenshot")).data, "base64")); log("     picture " + name); };
const until = async (what, expression, seconds = 60) => {
  for (const t = Date.now(); Date.now() - t < seconds * 1000; await sleep(0.3)) {
    const v = await js(expression).catch((e) => { throw new Error(`${e.message}. This was waiting for ${what}`); });
    if (v) return v;
  }
  throw new Error(`Waited too long for ${what}. The page says: ${await js("document.body.innerText")}`);
};
const press = (css) => until(`something to press: ${css}`, `(() => { const e = document.querySelector(${JSON.stringify(css)}); e?.click(); return !!e; })()`, 20);
const type = async (css, text) => {
  assert.ok(await js(`(() => { const e = document.querySelector(${JSON.stringify(css)}); e.focus(); return document.activeElement === e; })()`), `nobody can type in ${css} now`);
  await cdp("Input.insertText", { text });
  for (const type of ["keyDown", "keyUp"]) await cdp("Input.dispatchKeyEvent", { type, key: "Enter", code: "Enter", windowsVirtualKeyCode: 13, text: type === "keyDown" ? "\r" : undefined });
};
const say = (text) => type("#m", text);
const skip = async () => { await sleep(3); await js("dispatchEvent(new KeyboardEvent('keydown', { key: 'x', bubbles: true }))"); await until("the opening to end", "!document.querySelector('#wedding')"); };
/// The text of every terminal that is open.
const terminals = () => js(`(async (ask) => { let all = ""; for (const id of ["clock", ...(await ask("view")).sessions.map((s) => s.id)]) await ask("term_view", { id, back: 0 }).then((t) => { all += "terminal of " + id + ":\\n" + t.lines.map((l) => l.map((r) => r[0]).join("")).join("\\n").trimEnd() + "\\n"; }, () => {}); return all; })(window.__TAURI__.core.invoke)`);

const steps = [];
/// One thing to try. They run in order at the end of this file. One that fails tells all it can see and closes the window.
const step = (what, f) => steps.push({ what, f, how: "did not run" });
async function runAll() {
  for (const s of steps) {
    s.how = "did not end";
    try { await s.f(); s.how = "ok"; log("ok   " + s.what); continue; } catch (e) { s.how = "FAIL"; log(`FAIL ${s.what}\n${e.stack}${e.cause ? `\ncaused by ${e.cause}` : ""}`); }
    const name = "failed-" + (steps.indexOf(s) + 1);
    for (const [what, f] of [["Lala", () => over || "is still running"], ["the page says", () => js("document.body.innerText")], ["errors in the page", () => heard.join("\n")], ["terminals", terminals], ["picture", () => shot(name)], ["the whole screen, and Lala's processes", () => desktop(name + "-screen")]]) {
      try { log(`---- ${what}:\n${(await f()) ?? ""}`); } catch (e) { log(`---- ${what}: ${e.message}`); }
    }
    await close();
  }
}
/// However the test ends, what was hidden comes back, and the last thing it prints is how every step went.
const hidden = [], back = () => { for (const d of hidden.splice(0)) try { renameSync(d + ".hidden", d); } catch (e) { log(`     ${d} is still hidden: ${e.message}`); } };
let loose = 0;
process.on("exit", () => {
  back();
  log("\nHow it went:\n" + steps.map((s) => `${s.how.padEnd(12)} ${s.what}`).join("\n"));
  process.exitCode = loose || steps.some((s) => s.how !== "ok") ? 1 : 0;
});
process.on("uncaughtException", (e) => { loose++; log(`FAIL outside of the steps\n${e?.stack ?? e}`); });
setTimeout(() => { log("FAIL this takes too long, so it ends here"); process.exit(1); }, 40 * 60_000).unref();
/// A link has to reach Windows, which starts the user's browser with the address. A browser that is open already takes the
/// address from a new process that is gone at once, so it is closed again after each link. Windows is also asked to write
/// down every program it starts, which misses none.
const opens = async (css, url) => {
  try {
    run("auditpol", ["/set", "/subcategory:{0CCE922B-69AE-11D9-BED3-505054503030}", "/success:enable"]);
    run("reg", ["add", "HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\Policies\\System\\Audit", "/v", "ProcessCreationIncludeCmdLine_Enabled", "/t", "REG_DWORD", "/d", "1", "/f"]);
  } catch (e) { log(`     Windows doesn't write down what starts: ${e.message}`); }
  const from = Date.now();
  await press(css);
  await sleep(1);
  const said = await js("document.querySelector('#toast:not([hidden])')?.innerText ?? 'nothing'");
  let running = "", started = "";
  try {
    for (let i = 0; i < 12; i++) {
      running = shell(`Get-CimInstance Win32_Process | ForEach-Object { "$($_.ProcessId) from $($_.ParentProcessId): $($_.Name) $($_.CommandLine)" }; exit 0`);
      started = shell(`Get-WinEvent -FilterHashtable @{ LogName = 'Security'; Id = 4688; StartTime = (Get-Date).AddSeconds(-${Math.ceil((Date.now() - from) / 1000) + 5}) } -ErrorAction SilentlyContinue | ForEach-Object { "$($_.Properties[5].Value) $($_.Properties[8].Value)" }; exit 0`);
      if ((running + started).includes(url)) return log(`     ${url}: running ${running.includes(url)}, started ${started.includes(url)}`);
      await sleep(1);
    }
    log(`---- running:\n${running}\n---- started since the click:\n${started}`);
    throw new Error(`no program was started with ${url}. Lala said: ${said}`);
  } finally {
    for (const b of ["msedge.exe", "chrome.exe", "firefox.exe"]) try { run("taskkill", ["/F", "/IM", b], { stdio: "ignore" }); } catch { /* it isn't open */ }
    await sleep(2);
  }
};

// ---- who connects to where, per process, from Windows' own event log
const etl = join(process.env.RUNNER_TEMP, "net.etl");
let control, pids = [], recording = false;
function record() {
  try { run("logman", ["stop", "lala", "-ets"], { stdio: "ignore" }); } catch { /* it isn't running */ }
  rmSync(etl, { force: true });
  writeFileSync(etl + ".txt", ["Microsoft-Windows-Kernel-Network", "Microsoft-Windows-DNS-Client", "Microsoft-Windows-Kernel-Process"].map((p) => `"${p}" ${p.endsWith("Process") ? "0x10" : "0xffffffffffffffff"} 0xff`).join("\r\n"));
  run("logman", ["create", "trace", "lala", "-pf", etl + ".txt", "-o", etl, "-ets", "-bs", "1024", "-nb", "64", "256"]);
  // The recorder has to notice a program that does go outside, started by the one it watches, as WebView2 and Pi are.
  // Windows only writes down connections that succeed, so one address has to be real. This runs on GitHub's own machine.
  pids = [];
  recording = true;
  control = spawn(join(win, "System32/cmd.exe"), ["/c", "curl.exe -s http://caught.invalid & curl.exe -s -o NUL https://github.com"], { stdio: "ignore" });
}
/// Every connection and lookup of the processes `roots` started: {root: {"program > where": times}}.
function recorded(roots) {
  recording = false;
  run("logman", ["stop", "lala", "-ets"]);
  const rows = JSON.parse(shell(`$all = Get-WinEvent -Path '${etl}' -Oldest | Where-Object { "$($_.ProviderName) $($_.Id)" -match '(Process 1|Network (12|28|42|58)|Client 3006)$' } | ForEach-Object { $x = [xml]$_.ToXml(); $h = @{ id = $_.Id; by = $_.ProcessId }; foreach ($d in $x.Event.EventData.Data) { $h[$d.Name] = $d.'#text' }; $h }; ConvertTo-Json -Compress -Depth 3 @($all)`));
  writeFileSync(join(shots, `recorded-${control.pid}.json`), JSON.stringify(rows));
  const up = {}, name = {}, out = Object.fromEntries(roots.map((r) => [r, {}]));
  for (const r of rows.filter((r) => r.id === 1)) { up[+r.ProcessID] = +r.ParentProcessID; name[+r.ProcessID] = r.ImageName.split("\\").pop(); }
  const root = (p, i = 0) => (roots.includes(p) ? p : up[p] && i < 20 ? root(up[p], i + 1) : null);
  const v6 = (a) => (+a === 1 || /^0*1$/.test(a) ? "::1" : a), flip = (p) => ((+p & 255) << 8) | (+p >> 8), ip = (a) => (/^\d+$/.test(a) ? [0, 8, 16, 24].map((s) => (+a >>> s) & 255).join(".") : a);
  for (const r of rows.filter((r) => r.id !== 1)) {
    const p = +(r.id === 3006 ? r.by : r.PID), k = root(p);
    if (!k) continue;
    const what = `${name[p] ?? "?"} > ${r.id === 3006 ? "looked up " + r.QueryName : `${r.id === 28 || r.id === 58 ? v6(r.daddr) : ip(r.daddr)} port ${flip(r.dport)}${r.id > 40 ? " udp" : ""}`}`;
    out[k][what] = (out[k][what] ?? 0) + 1;
  }
  log(`     ${rows.length} events, ${Object.keys(name).length} processes started`);
  return out;
}
/// Waits the idle minutes, then stops recording. Nothing but the pretend model and Lala's own page may be in it, so a
/// resolver or proxy on this computer would show. Port 80 here is WebView2 getting
/// ready for http://tauri.localhost, the address Lala's page has. The app answers it, and nothing goes there.
async function quiet(model) {
  await sleep(60 * (process.env.IDLE ?? 5));
  const all = recorded([...pids, control.pid]), caught = Object.keys(all[control.pid]).join("\n"), times = {};
  for (const p of pids) for (const [what, k] of Object.entries(all[p])) times[what] = (times[what] ?? 0) + k;
  const seen = Object.keys(times);
  log(`     on purpose: ${caught.replaceAll("\n", ", ")}`);
  for (const what of seen) log(`     ${what}, ${times[what]} times`);
  assert.ok(/^curl\.exe > looked up caught\.invalid/m.test(caught) && /^curl\.exe > [\d.:a-f]+ port 443/m.test(caught), "the recorder misses things");
  assert.ok(seen.some((k) => k.startsWith("msedgewebview2.exe")), "the window itself was watched");
  assert.deepEqual(seen.filter((k) => k !== `node.exe > 127.0.0.1 port ${model}` && !/^msedgewebview2\.exe > (::1|127\.0\.0\.1) port 80$/.test(k)), [], "something left this computer");
  return seen;
}

// ---- what the steps need

const project = join(home, "Tide Clock"), pi = join(home, ".pi/agent");
/// A project Lala knows.
function place() {
  const list = join(home, "Lala/projects.json");
  mkdirSync(project, { recursive: true });
  writeFileSync(join(project, "README.md"), "# Tide Clock\n");
  if (!existsSync(list) || !readFileSync(list, "utf8").includes("Tide Clock")) json(list, [{ id: "clock", name: "Tide Clock", path: project }]);
}
/// The version of the Pi that Lala will find, or nothing if there is none that runs.
const version = () => {
  try { return shell(`$env:PI_OFFLINE = 1; $env:Path = '${[bare.Path, join(local, "pi-node/current"), join(programs, "nodejs")].join(";")}'; foreach ($p in '${join(pi, "bin/pi.cmd")}', '${join(roaming, "npm/pi.cmd")}') { if (Test-Path $p) { & $p --version; exit $LASTEXITCODE } }; exit 1`).trim() || "of an unknown version"; } catch { return ""; }
};
/// Pi from its own installer, or else from npm, so the steps after it can still show something.
function needPi() {
  if (version()) return;
  back(); // Node and Git
  try { renameSync(join(pi, "bin"), join(pi, "bin.broken")); } catch { /* there was none */ }
  if (!existsSync(join(programs, "nodejs/node.exe"))) { mkdirSync(join(local, "pi-node/current"), { recursive: true }); cpSync(process.execPath, join(local, "pi-node/current/node.exe")); }
  const [[name, v]] = Object.entries(JSON.parse(readFileSync("dev/pi/package.json", "utf8")).dependencies);
  mkdirSync(join(roaming, "npm"), { recursive: true });
  try { log(shell(`npm.cmd install -g --ignore-scripts --no-audit --no-fund --prefix '${join(roaming, "npm")}' ${name}@${v}; exit $LASTEXITCODE`)); } catch (e) { throw new Error(`Pi can't be installed with npm either: ${e.message}\n${e.stdout ?? ""}`); }
  const got = version();
  if (!got) throw new Error("npm installed a Pi, but it doesn't run");
  log(`     Pi ${got} came from npm instead of its own installer`);
}
/// The pretend model, and a Pi that uses it. Gives its port.
let model, port;
async function pretend() {
  if (port) return port;
  const kept = existsSync(join(pi, "settings.json")) ? JSON.parse(readFileSync(join(pi, "settings.json"), "utf8")) : {};
  json(join(pi, "settings.json"), { ...kept, defaultProvider: "fake", defaultModel: "fake-1" });
  model = spawn(process.execPath, ["cli/tests/fake-model.mjs"], { stdio: ["ignore", "pipe", "inherit"] });
  port = String(await new Promise((r, no) => { model.stdout.once("data", r); model.once("error", no); model.once("exit", () => no(new Error("the pretend model didn't start"))); })).trim();
  json(join(pi, "models.json"), { providers: { fake: { baseUrl: `http://127.0.0.1:${port}/v1`, apiKey: "none", api: "openai-completions", models: [{ id: "fake-1", name: "Fake One" }] } } });
  return port;
}
const cards = "[...document.querySelectorAll('.fresh .ask h3')].map((e) => e.textContent).join()", fresh = () => press(".left .foot .link");

// ---- the first start, on a computer that has Git and Node but not Pi
step("it installs, opens, and plays the opening once", async () => {
  for (const p of [join(home, ".pi"), join(home, "Lala"), join(home, "Mazu"), join(local, "dev.jeffkazzee.lala")]) assert.ok(!existsSync(p), `${p} is here already, so this computer is not a stranger's`);
  run(setup, ["/S"]);
  assert.ok(existsSync(exe), "the installer puts Lala in the user's own folder, without asking for admin rights");
  record();
  await open(process.env);
  // GitHub's machines ask for less motion, so the opening has to be asked for.
  await cdp("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "no-preference" }] });
  await cdp("Page.reload");
  await until("the whole opening", "!!document.querySelector('#wedding[data-last]')");
  await shot("1-start");
  await until("the opening to end by itself", "!document.querySelector('#wedding')");
  await sleep(3);
  assert.ok(await js("!document.querySelector('#wedding')"), "it plays once");
  await shot("2-after-the-opening");
});
step("it connected to nothing on its very first start", async () => {
  if (!recording) record();
  await same(process.env);
  await quiet();
});
step("the fonts and the painting work with WebView2's calls turned off", async () => {
  await same(process.env);
  await until("both fonts", "['Alegreya', 'Alegreya Sans'].every((f) => [...document.fonts].some((x) => x.family.replaceAll('\"', '') === f && x.status === 'loaded'))");
  assert.ok(await js("document.querySelector('.paint svg').getBoundingClientRect().width > 300 && document.querySelectorAll('.paint svg path').length > 50"), "the painting shows");
  assert.ok(await js("[...document.images].every((i) => i.complete && i.naturalWidth)"), "no picture is broken");
});
step("the link in the card opens the browser", async () => {
  await same(process.env);
  await opens(".fresh .ask [data-url]", "https://pi.dev"); // drawn and opened by the same code as a link in the chat
});
step("the privacy link in Setup opens the browser", async () => {
  await same(process.env);
  await press("#open-setup");
  await until("Setup", "!!document.querySelector('#setup-nav button')");
  await js("[...document.querySelectorAll('#setup-nav button')].find((b) => b.textContent.trim() === 'Look and keys').click()");
  await opens('[data-url$="PRIVACY.md"]', "/lala/blob/HEAD/PRIVACY.md");
});

// ---- and on one that has none of them
step("Git, Node and the rest can be hidden", async () => {
  await close();
  const bad = [], hide = (d) => { try { if (existsSync(d)) { renameSync(d, d + ".hidden"); hidden.push(d); } } catch (e) { bad.push(e.message); } };
  for (const d of ["Git", "nodejs", "GitHub CLI"]) hide(join(programs, d));
  // This machine has the bash of Windows' own Linux too. Pi's installer would take that and not bring Git.
  const bash = join(win, "System32/bash.exe");
  if (existsSync(bash)) { run("takeown", ["/F", bash, "/A"]); run("icacls", [bash, "/grant", "*S-1-5-32-544:F"]); hide(bash); }
  assert.deepEqual(bad, []);
});
step("it says what is missing, before and after a message", async () => {
  await same(bare);
  await fresh();
  const card = await until("a card", cards);
  await shot("3-nothing-installed");
  log(await js("document.querySelector('.fresh .ask').innerText"));
  await say("Make hello.txt case-early");
  await sleep(5);
  await shot("4-a-message-without-pi");
  await press("#b-model");
  await shot("5-models-without-pi");
  await press("#b-model");
  assert.equal(card, "Pi is missing");
});
step("the terminal opens and answers", async () => {
  await same(bare);
  if (!(await js("document.querySelector('#r-term').offsetWidth"))) await press("#show");
  await press("#r-term");
  await until("a prompt", "/PS [^>]+>/.test(document.querySelector('#term-screen').textContent)");
  await type("#term-keys", 'echo "tide $(40+2)"');
  await until("the terminal to answer", "document.querySelector('#term-screen').textContent.includes('tide 42')");
  await shot("5b-terminal");
});

// Do what the card says, while Lala stays open. It is typed into a terminal without anything installed, and Return is
// the answer to whatever Pi's installer asks.
step("Pi's own installer works, in a terminal of Lala's", async () => {
  await same(bare);
  await fresh();
  const line = await until("the line to paste", "document.querySelector('.fresh .ask pre')?.textContent");
  const term = (cmd, more = {}) => js(`window.__TAURI__.core.invoke("term_${cmd}", ${JSON.stringify({ id: "clock", ...more })})`);
  await term("open", { rows: 50, cols: 140 });
  await sleep(5);
  // A new terminal gets its PATH from Windows, and this machine's is full of tools.
  await term("write", { text: `$env:Path = '${bare.Path}'; (Get-Command bash.exe, git.exe, node.exe -ErrorAction SilentlyContinue).Source\r` });
  await sleep(3);
  await term("write", { text: line + "\r" });
  let text = "";
  for (let i = 0; !/installed successfully[^]*\nPS [^\n]*>\s*$/.test(text); i++) {
    if (i > 60 || /(\nPS [^\n]*> *){6}$/.test(text)) throw new Error("Pi's installer ended without a Pi, or never ended. The terminal below says how far it came");
    await sleep(6);
    const now = (await term("view", { back: 0 })).lines.map((l) => l.map((r) => r[0]).join("")).join("\n").trimEnd();
    if (now === text) await term("write", { text: "\r" }); // it is waiting for an answer
    text = now;
  }
  log(text);
  const got = version();
  assert.ok(got, "the Pi it installed runs");
  log(`     Pi ${got}`);
});
step("Look again finds Pi, and the Git it brings, without a restart", async () => {
  await same(bare);
  if (!(await js("!!document.querySelector('#again')"))) await fresh();
  const card = await until("a card", cards);
  if (card !== "Pi is missing") throw new Error(`Pi was there before this window opened, so this can't be tried. The card says: ${card}`);
  needPi();
  await press("#again");
  await until("Lala to find Pi", `${cards} === "A model is missing"`, 120);
  await shot("6-look-again");
});
step("a missing model leads to Setup, and a message says so too", async () => {
  needPi();
  await same(bare);
  await fresh();
  await until("the card", `${cards} === "A model is missing"`, 120);
  await press("#sign-in");
  await until("Setup", "document.querySelector('#setup-main h1')?.textContent === 'Models and accounts' && document.querySelector('#login')");
  await shot("6-setup");
  await press("#setup-done");
  await say("Make hello.txt case-signed-out");
  await sleep(12);
  await shot("7-no-model-yet");
});

// ---- a first session with the pretend model, five quiet minutes, and everything it connects to on the way
step("a first session works", async () => {
  await close();
  needPi();
  await pretend();
  record();
  await same(bare);
  await fresh();
  await until("the model", "document.querySelector('#b-model').textContent.includes('Fake One')", 120);
  await say("Make hello.txt case-first");
  const asks = await until("the question at the end", "document.querySelector('#tail .ask h3')?.textContent", 180);
  await shot("8-first-session");
  assert.equal(asks, "Accept what Build did?");
  assert.ok(existsSync(join(project, "hello.txt")), "the file is there");
  await press("#tail .ask .go");
  await until("the lead to report", "document.querySelector('#old').innerText.includes('All done.')", 90);
  await shot("9-accepted");
});
step("nothing left this computer during that session", async () => {
  await pretend();
  if (!recording) record();
  await same(bare);
  assert.ok((await quiet(port)).some((k) => k.startsWith("node.exe > 127.0.0.1")), "the recorder saw Pi talk to the pretend model");
});

// ---- taking it off again
step("uninstalling leaves your sessions, Pi and your project alone", async () => {
  await close();
  place();
  if (!existsSync(exe)) run(setup, ["/S"]);
  const yours = [join(home, "Lala/projects.json"), join(home, "Lala/sessions"), join(pi, "settings.json"), join(project, "README.md")].filter(existsSync);
  run(join(local, "Lala/uninstall.exe"), ["/S"]);
  for (let i = 0; existsSync(exe) && i < 30; i++) await sleep(1);
  assert.ok(!existsSync(exe), "Lala is gone");
  for (const p of yours) assert.ok(existsSync(p), `${p} stays`);
  assert.equal(yours.length, 4, `only these were there before: ${yours}`);
});

await runAll();
model?.kill();
// Only pretend work is in there, and it says what the agents did.
try { cpSync(join(home, "Lala"), join(shots, "lala-files"), { recursive: true }); } catch (e) { log(`     no copy of Lala's files: ${e.message}`); }
process.exit();
