// What leaves the computer? strace writes down every connection and every program, for the window and all it starts.
// dev/test-privacy runs this.
import { spawn, spawnSync, execFileSync } from "node:child_process";
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, readdirSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import assert from "node:assert/strict";

assert.ok(existsSync(process.argv[2]), `${process.argv[2]} is not there. Run dev/test-window first: it builds the app.`);
const dir = mkdtempSync(join(tmpdir(), "lala-privacy-")), at = (...p) => join(dir, ...p), sleep = (s) => new Promise((r) => setTimeout(r, s * 1000));
const json = (p, v) => writeFileSync(at(p), JSON.stringify(v));
for (const d of ["lala", "pi", "repo"]) mkdirSync(at(d));
const model = spawn("node", ["cli/tests/fake-model.mjs"], { stdio: ["ignore", "pipe", "inherit"] });
const port = String(await new Promise((r) => model.stdout.once("data", r))).trim();
json("pi/models.json", { providers: { fake: { baseUrl: `http://127.0.0.1:${port}/v1`, apiKey: "none", api: "openai-completions", models: [{ id: "fake-1", name: "Fake One" }] } } });
json("pi/settings.json", { defaultProvider: "fake", defaultModel: "fake-1" });
json("lala/settings.json", { pi_dir: at("pi") });
json("lala/projects.json", [{ id: "clock", name: "Tide Clock", path: at("repo") }]);
const git = (...a) => execFileSync("git", ["-c", "user.name=Test", "-c", "user.email=test@example.com", ...a], { cwd: at("repo") });
git("init", "-q", "-b", "main"); writeFileSync(at("repo/README.md"), "# Tide Clock\n"); git("add", "-A"); git("commit", "-q", "-m", "first");

// The project's old address leads nowhere for strangers, so no link may use it.
const old = "Jeff-Kazzee/" + "mazu", links = spawnSync("grep", ["-rIl", ...[".git", ".cache", "target", "node_modules"].map((d) => "--exclude-dir=" + d), old, "."]);
assert.equal(links.status, 1, `${old} is still in ${links.stdout}`);

// The recorder has to notice somebody who does call out, or its silence means nothing. None of these leads anywhere.
const recorded = (log, ...cmd) => ["strace", ["-f", "-s", "200", "-e", "trace=connect,sendto,sendmsg,sendmmsg,execve,clone,clone3,fork,vfork", "-e", "signal=none", "-o", at(log), ...cmd]];
execFileSync(...recorded("control.log", "node", "-e", "require('dns').lookup('caught.invalid', () => {}); require('net').connect(9, '192.0.2.1').on('error', () => {}); require('dgram').createSocket('udp4').send('x', 9, '192.0.2.2'); require('net').createServer().listen('/tmp/resolver.sock', () => require('net').connect('/tmp/resolver.sock')); setTimeout(process.exit, 1500)"));

// With a key for a real provider Pi would fetch its model list, if Lala ever forgot to start it offline.
const PI = "/work/.cache/pi/node_modules/@earendil-works/pi-coding-agent/dist/cli.js";
const app = spawn(...recorded("lala.log", process.argv[2]), { stdio: "ignore", env: { ...process.env, LALA_PI: PI, OPENROUTER_API_KEY: "none", ANTHROPIC_API_KEY: "none", LALA_HOME: at("lala"), XDG_DATA_HOME: at("data") } });
const x = (...a) => execFileSync("xdotool", a.map(String), { timeout: 120000 });
x("search", "--sync", "--onlyvisible", "--name", "^Lala$");
const session = () => { const s = at("lala/sessions"), id = existsSync(s) && readdirSync(s)[0]; try { return JSON.parse(readFileSync(join(s, id, "session.json"))); } catch { return null; } };
// The first key ends the opening. On a busy computer the box may not be there yet, so try until a session starts.
for (let i = 0; !session() && i < 6; i++) {
  await sleep(8);
  x("key", "x");
  await sleep(4);
  x("mousemove", 640, 785, "click", 1, "key", "ctrl+a", "type", "--delay", 30, "Make hello.txt case-privacy");
  x("key", "Return");
  await sleep(4);
}
for (let i = 0; !session()?.asks.some((a) => a.kind === "end"); i++) {
  if (i > 90) { mkdirSync(".cache/shots", { recursive: true }); execFileSync("import", ["-window", "root", ".cache/shots/privacy-failed.png"]); throw new Error("The session never finished. See .cache/shots/privacy-failed.png."); }
  await sleep(1);
}
console.log("ok  one session, from a message to finished work");
await sleep(60 * (process.env.IDLE ?? 5));
x("search", "--name", "^Lala$", "windowclose");
await Promise.race([new Promise((r) => app.once("exit", r)), sleep(20)]);
model.kill();

// ---- who talked to whom. A thread belongs to the program that started it.
function read(log) {
  const ran = {}, parent = {}, who = (p) => ran[p] ?? (parent[p] ? who(parent[p]) : "?"), seen = {}, programs = new Set();
  const lines = readFileSync(at(log), "utf8").split("\n"), add = (to, p) => (seen[to] ??= new Set()).add(who(p));
  for (const l of lines) { const m = l.match(/^(\d+) .*(?:clone3?|v?fork)\b.* = (\d+)$/); if (m) parent[m[2]] = m[1]; }
  for (const l of lines) {
    const p = l.match(/^\d+/)?.[0], run = l.match(/execve\("([^"]+)", \[(.*?)\]/);
    if (run && !/ = -1 /.test(l)) programs.add(ran[p] = run[1].split("/").pop() + (/pi-coding-agent/.test(run[2]) ? " (Pi)" : ""));
    const to = l.match(/sin6?_port=htons\((\d+)\).*?(?:inet_addr\("|inet_pton\(AF_INET6, ")([^"]+)/);
    if (to) add(`${to[2]} port ${to[1]}`, p);
    if (/ sendmsg\(/.test(l)) continue; // the window talks to the screen this way, and that is no question
    // A program on this computer that looks names up or sends for others. The screen and the desktop's own bus are neither.
    const at = l.match(/connect\(.*sun_path=(@?"[^"]+)".* = 0$/)?.[1].replace('"', '');
    if (at && !/X11-unix|dbus|\/bus|at-spi/.test(at)) add("socket " + at, p);
    // A question to a name server: twelve bytes, then the name with a length before each part.
    for (const [, q] of l.matchAll(/\\1(?:\\0){6}((?:\\[0-7]{1,3}|\\[tnvfr]|[^\\"])+?)\\0/g)) add("looked up " + q.replace(/\\([0-7]{1,3}|[tnvfr])/g, ".").slice(1), p);
  }
  return { seen, programs: [...programs], out: Object.keys(seen).filter((to) => to !== `127.0.0.1 port ${port}`) };
}
const control = read("control.log"), { seen, programs, out } = read("lala.log");
assert.ok(["192.0.2.1 port 9", "192.0.2.2 port 9", "socket /tmp/resolver.sock"].every((o) => control.out.includes(o)) && control.out.some((o) => /caught.invalid/.test(o)), "the recorder misses things: " + control.out);
console.log("programs started: " + programs.join(", "));
for (const [to, by] of Object.entries(seen)) console.log(`${to}: ${[...by].join(", ")}`);
assert.ok(programs.includes("node (Pi)") && programs.includes("WebKitNetworkProcess"), "Pi and the window were both watched");
assert.deepEqual(out, [], "something left this computer");
console.log("ok  nothing left this computer");
process.exit(0);
