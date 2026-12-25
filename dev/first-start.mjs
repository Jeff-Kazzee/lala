// A stranger's first minute on Windows, and what the app connects to there. The first-start workflow runs this on a
// machine it may take apart: it hides Git and Node, installs Lala and Pi like a person would, and removes Lala again.
// node dev/first-start.mjs <installer> <folder for pictures>
import { spawn, execFileSync } from "node:child_process";
import { mkdirSync, writeFileSync, readFileSync, existsSync, renameSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";
import assert from "node:assert/strict";

const [setup, shots] = process.argv.slice(2).map((p) => resolve(p)), sleep = (s) => new Promise((r) => setTimeout(r, s * 1000));
const { USERPROFILE: home, LOCALAPPDATA: local, ProgramFiles: programs, SystemRoot: win } = process.env;
const exe = join(local, "Lala", "lala-app.exe"), app = "lala-app.exe", ps = join(win, "System32/WindowsPowerShell/v1.0/powershell.exe");
const run = (program, args, o) => execFileSync(program, args, { timeout: 300_000, maxBuffer: 1e9, ...o });
const shell = (line) => run(ps, ["-NoProfile", "-Command", line]).toString();
const json = (p, v) => { mkdirSync(join(p, ".."), { recursive: true }); writeFileSync(p, JSON.stringify(v)); };
mkdirSync(shots, { recursive: true });

// What Windows itself has, and nothing a developer added.
const bare = Object.fromEntries(Object.entries(process.env).filter(([k]) => !/^(path$|lala_|pi_|node|npm)/i.test(k)));
bare.Path = [join(win, "System32"), win, join(win, "System32/Wbem"), join(win, "System32/WindowsPowerShell/v1.0")].join(";");

// ---- the window, over the debugging port of WebView2. It is opened by a policy, because WebView2 doesn't listen to
// environment variables in a program that runs as administrator, as everything does on GitHub's machines.
const flags = (program, args) => run("reg", ["add", "HKLM\\Software\\Policies\\Microsoft\\Edge\\WebView2\\AdditionalBrowserArguments", "/v", program, "/d", args, "/f"]);
flags(app, "--remote-debugging-port=9222");
let lala, page, n = 0;
async function open(env) {
  lala = spawn(exe, { env, stdio: "ignore" });
  for (let i = 0; ; i++) {
    try {
      const all = await (await fetch("http://127.0.0.1:9222/json", { signal: AbortSignal.timeout(5000) })).json();
      page = new WebSocket(all.find((t) => t.type === "page").webSocketDebuggerUrl);
      await new Promise((r, no) => { page.onopen = r; page.onerror = no; setTimeout(no, 5000); });
      return;
    } catch (e) { if (i > 90) throw new Error("Lala started, but its window never opened", { cause: e }); await sleep(1); }
  }
}
/// The window the step before left open, or a new one if that step failed and closed it.
const same = async (env) => { if (page?.readyState !== WebSocket.OPEN) { await open(env); await skip(); } };
/// The whole screen, for when there is no page to ask.
const desktop = (name) => console.log(shell(`Add-Type -AssemblyName System.Windows.Forms, System.Drawing; $b = [Windows.Forms.SystemInformation]::VirtualScreen; $i = New-Object Drawing.Bitmap $b.Width, $b.Height; [Drawing.Graphics]::FromImage($i).CopyFromScreen($b.Location, [Drawing.Point]::Empty, $b.Size); $i.Save('${join(shots, name + ".png")}'); Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'lala|webview' } | ForEach-Object { $_.CommandLine }`));
const close = async () => { page?.close(); try { run("taskkill", ["/IM", app], { stdio: "ignore" }); } catch { /* gone already */ } await sleep(4); try { run("taskkill", ["/T", "/F", "/PID", String(lala?.pid)], { stdio: "ignore" }); } catch { /* it closed by itself */ } await sleep(2); };
/// Ask the page. A window that is gone, or closes meanwhile, says nothing at all, so that is an error here.
const cdp = (method, params = {}) => new Promise((r, no) => {
  const id = ++n, to = page, end = (f, v) => { clearTimeout(late); to.removeEventListener("message", on); to.removeEventListener("close", gone); f(v); };
  const on = ({ data }) => { const v = JSON.parse(data); if (v.id === id) v.error ? end(no, new Error(v.error.message)) : end(r, v.result); };
  const gone = () => end(no, new Error("Lala's window is gone")), late = setTimeout(() => end(no, new Error("Lala's window doesn't answer")), 60_000);
  if (to.readyState !== WebSocket.OPEN) return gone();
  to.addEventListener("message", on);
  to.addEventListener("close", gone);
  to.send(JSON.stringify({ id, method, params }));
});
const js = async (expression) => { const r = await cdp("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }); if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description); return r.result.value; };
const shot = async (name) => { await sleep(1); writeFileSync(join(shots, name + ".png"), Buffer.from((await cdp("Page.captureScreenshot")).data, "base64")); console.log("     picture " + name); };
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
/// One step failing, such as Pi's own installer, doesn't hold up the others. It closes the window, and the next step opens its own.
let failed = 0, ended = false;
const step = async (t, f) => {
  try { await f(); console.log("ok   " + t); } catch (e) {
    failed++;
    console.log(`FAIL ${t}\n${e.stack}`);
    try { await shot("failed-" + failed); } catch { try { desktop("failed-" + failed); } catch { /* no picture then */ } }
    await close();
  }
};
/// What was hidden comes back, and a test that stops halfway says so.
const hidden = [];
process.on("exit", () => {
  for (const d of hidden) try { renameSync(d + ".hidden", d); } catch (e) { console.log(`     ${d} is still hidden: ${e.message}`); }
  if (ended) return;
  console.log("FAIL the test stopped before its end. Any step without a line above has not run.");
  process.exitCode = 1;
});
/// A link has to reach Windows, which starts the user's browser with the address. A browser that is open already takes the
/// address from a new process that is gone at once, so it is closed again after each link.
const opens = async (css, url) => {
  await press(css);
  await sleep(1);
  const said = await js("document.querySelector('#toast:not([hidden])')?.innerText ?? 'nothing'");
  try {
    for (let i = 0; !shell("(Get-CimInstance Win32_Process).CommandLine").includes(url); i++) { if (i > 15) throw new Error(`no program was started with ${url}. Lala said: ${said}`); await sleep(1); }
  } finally {
    for (const b of ["msedge.exe", "chrome.exe", "firefox.exe"]) try { run("taskkill", ["/F", "/IM", b], { stdio: "ignore" }); } catch { /* it isn't open */ }
    await sleep(2);
  }
};

// ---- who connects to where, per process, from Windows' own event log
const etl = join(process.env.RUNNER_TEMP, "net.etl");
let control;
function record() {
  try { run("logman", ["stop", "lala", "-ets"], { stdio: "ignore" }); } catch { /* it isn't running */ }
  rmSync(etl, { force: true });
  writeFileSync(etl + ".txt", ["Microsoft-Windows-Kernel-Network", "Microsoft-Windows-DNS-Client", "Microsoft-Windows-Kernel-Process"].map((p) => `"${p}" ${p.endsWith("Process") ? "0x10" : "0xffffffffffffffff"} 0xff`).join("\r\n"));
  run("logman", ["create", "trace", "lala", "-pf", etl + ".txt", "-o", etl, "-ets", "-bs", "1024", "-nb", "64", "256"]);
  // The recorder has to notice a program that does go outside, started by the one it watches, as WebView2 and Pi are.
  // Windows only writes down connections that succeed, so one address has to be real. This runs on GitHub's own machine.
  control = spawn(join(win, "System32/cmd.exe"), ["/c", "curl.exe -s http://caught.invalid & curl.exe -s -o NUL https://github.com"], { stdio: "ignore" });
}
/// Every connection and lookup of the processes `roots` started: {root: {"program > where": times}}.
function recorded(roots) {
  run("logman", ["stop", "lala", "-ets"]);
  const rows = JSON.parse(shell(`$all = Get-WinEvent -Path '${etl}' -Oldest | Where-Object { "$($_.ProviderName) $($_.Id)" -match '(Process 1|Network (12|28|42|58)|Client 3006)$' } | ForEach-Object { $x = [xml]$_.ToXml(); $h = @{ id = $_.Id; by = $_.ProcessId }; foreach ($d in $x.Event.EventData.Data) { $h[$d.Name] = $d.'#text' }; $h }; ConvertTo-Json -Compress -Depth 3 @($all)`));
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
  console.log(`     ${rows.length} events, ${Object.keys(name).length} processes started`);
  return out;
}
/// Waits the idle minutes, then stops recording. Nothing but the pretend model and Lala's own page may be in it, so a
/// resolver or proxy on this computer would show. Port 80 here is WebView2 getting
/// ready for http://tauri.localhost, the address Lala's page has. The app answers it, and nothing goes there.
async function quiet(model) {
  await sleep(60 * (process.env.IDLE ?? 5));
  const all = recorded([lala.pid, control.pid]), seen = Object.keys(all[lala.pid]), caught = Object.keys(all[control.pid]).join("\n");
  console.log(`     on purpose: ${caught.replaceAll("\n", ", ")}`);
  for (const what of seen) console.log(`     ${what}, ${all[lala.pid][what]} times`);
  assert.ok(/^curl\.exe > looked up caught\.invalid/m.test(caught) && /^curl\.exe > [\d.:a-f]+ port 443/m.test(caught), "the recorder misses things");
  assert.ok(seen.some((k) => k.startsWith("msedgewebview2.exe")), "the window itself was watched");
  assert.deepEqual(seen.filter((k) => k !== `node.exe > 127.0.0.1 port ${model}` && !/^msedgewebview2\.exe > (::1|127\.0\.0\.1) port 80$/.test(k)), [], "something left this computer");
  return seen;
}

// ---- the first start, on a computer that has Git and Node but not Pi
for (const p of [join(home, ".pi"), join(home, "Lala"), join(home, "Mazu"), join(local, "dev.jeffkazzee.lala")]) assert.ok(!existsSync(p), `${p} is here already, so this computer is not a stranger's`);
await step("it installs, opens, and connects to nothing on its very first start", async () => {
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
  await quiet();
});
await step("the fonts, the painting and the links work with WebView2's calls turned off", async () => {
  await same(process.env);
  await until("both fonts", "['Alegreya', 'Alegreya Sans'].every((f) => [...document.fonts].some((x) => x.family.replaceAll('\"', '') === f && x.status === 'loaded'))");
  assert.ok(await js("document.querySelector('.paint svg').getBoundingClientRect().width > 300 && document.querySelectorAll('.paint svg path').length > 50"), "the painting shows");
  assert.ok(await js("[...document.images].every((i) => i.complete && i.naturalWidth)"), "no picture is broken");
  await opens(".fresh .ask [data-url]", "https://pi.dev"); // drawn and opened by the same code as a link in the chat
  await press("#open-setup");
  await until("Setup", "!!document.querySelector('#setup-nav button')");
  await js("[...document.querySelectorAll('#setup-nav button')].find((b) => b.textContent.trim() === 'Look and keys').click()");
  await until("the privacy link", "!!document.querySelector('[data-url$=\"PRIVACY.md\"]')");
  await opens('[data-url$="PRIVACY.md"]', "/lala/blob/HEAD/PRIVACY.md");
  await close();
});

// ---- and on one that has none of them
const project = join(home, "Tide Clock"), pi = join(home, ".pi/agent");
await step("a project is there, and Git, Node and the rest are hidden", async () => {
  mkdirSync(project);
  writeFileSync(join(project, "README.md"), "# Tide Clock\n");
  json(join(home, "Lala/projects.json"), [{ id: "clock", name: "Tide Clock", path: project }]);
  const hide = (d) => { if (existsSync(d)) { renameSync(d, d + ".hidden"); hidden.push(d); } };
  for (const d of ["Git", "nodejs", "GitHub CLI"]) hide(join(programs, d));
  // This machine has the bash of Windows' own Linux too. Pi's installer would take that and not bring Git.
  const bash = join(win, "System32/bash.exe");
  if (existsSync(bash)) { run("takeown", ["/F", bash, "/A"]); run("icacls", [bash, "/grant", "*S-1-5-32-544:F"]); hide(bash); }
});
const cards = "[...document.querySelectorAll('.fresh .ask h3')].map((e) => e.textContent).join()";
await step("it says what is missing, and gives the line", async () => {
  await open(bare);
  await skip();
  await shot("3-nothing-installed");
  console.log(await js("document.querySelector('.fresh .ask').innerText"));
  assert.equal(await js(cards), "Pi is missing");
  await say("Make hello.txt case-early");
  await sleep(5);
  await shot("4-a-message-without-pi");
  await press("#b-model");
  await shot("5-models-without-pi");
  await press("#b-model");
  await js("document.querySelector('#m').focus()");

  // The terminal in the window opens and answers.
  if (!(await js("document.querySelector('#r-term').offsetWidth"))) await press("#show");
  await press("#r-term");
  await until("a prompt", "/PS [^>]+>/.test(document.querySelector('#term-screen').textContent)");
  await type("#term-keys", 'echo "tide $(40+2)"');
  await until("the terminal to answer", "document.querySelector('#term-screen').textContent.includes('tide 42')");
  await shot("5b-terminal");
});

// Do what the card says, while Lala stays open. It is typed into a terminal without anything installed, and Return is
// the answer to whatever Pi's installer asks.
await step("Pi's own installer is all it takes", async () => {
  await same(bare);
  await press(".left .foot .link");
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
    if (i > 60) throw new Error("Pi's installer never finished:\n" + text);
    await sleep(6);
    const now = (await term("view", { back: 0 })).lines.map((l) => l.map((r) => r[0]).join("")).join("\n").trimEnd();
    if (now === text) await term("write", { text: "\r" }); // it is waiting for an answer
    text = now;
  }
  console.log(text);
  await press("#again");
  await until("Lala to find Pi, and the Git it brings, without a restart", `${cards} === "A model is missing"`, 120);
  await shot("6-look-again");
  await press("#sign-in");
  await until("Setup", "document.querySelector('#setup-main h1')?.textContent === 'Models and accounts' && document.querySelector('#login')");
  await shot("6-setup");
  await press("#setup-done");
  await say("Make hello.txt case-signed-out");
  await sleep(12);
  await shot("7-no-model-yet");
  await close();
});

// ---- a first session with the pretend model, five quiet minutes, and everything it connects to on the way
let model;
await step("a first session works, and nothing left this computer", async () => {
  const kept = existsSync(join(pi, "settings.json")) ? JSON.parse(readFileSync(join(pi, "settings.json"), "utf8")) : {};
  json(join(pi, "settings.json"), { ...kept, defaultProvider: "fake", defaultModel: "fake-1" });
  model = spawn(process.execPath, ["cli/tests/fake-model.mjs"], { stdio: ["ignore", "pipe", "inherit"] });
  const port = String(await new Promise((r, no) => { model.stdout.once("data", r); model.once("exit", () => no(new Error("the pretend model didn't start"))); })).trim();
  json(join(pi, "models.json"), { providers: { fake: { baseUrl: `http://127.0.0.1:${port}/v1`, apiKey: "none", api: "openai-completions", models: [{ id: "fake-1", name: "Fake One" }] } } });
  record();
  await open(bare);
  await skip();
  await press(".left .foot .link");
  await until("the model", "document.querySelector('#b-model').textContent.includes('Fake One')");
  await say("Make hello.txt case-first");
  const asks = await until("the question at the end", "document.querySelector('#tail .ask h3')?.textContent", 180);
  await shot("8-first-session");
  assert.equal(asks, "Accept what Build did?");
  assert.ok(existsSync(join(project, "hello.txt")) || (await js("document.body.innerText")).includes("hello.txt"));
  await press("#tail .ask .go");
  await until("the lead to report", "document.querySelector('#old').innerText.includes('All done.')", 90);
  await shot("9-accepted");
  assert.ok((await quiet(port)).some((k) => k.startsWith("node.exe > 127.0.0.1")), "the recorder saw Pi talk to the pretend model");
  await close();
});
model?.kill();

// ---- taking it off again
await step("uninstalling leaves your sessions, Pi and your project alone", async () => {
  run(join(local, "Lala/uninstall.exe"), ["/S"]);
  for (let i = 0; existsSync(exe) && i < 30; i++) await sleep(1);
  assert.ok(!existsSync(exe), "Lala is gone");
  for (const p of [join(home, "Lala/projects.json"), join(home, "Lala/sessions"), join(pi, "settings.json"), join(project, "README.md")]) assert.ok(existsSync(p), `${p} stays`);
});
ended = true;
process.exit(failed ? 1 : 0);
