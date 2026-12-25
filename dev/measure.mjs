// How big the installers are, how soon the window can be used, and how much memory it takes. Run it after a release build:
// node dev/measure.mjs [target/release]. It fails when an installer is too big or missing,
// or when the app does not open. The time and the memory are numbers to watch.
import { execFileSync, spawn } from "node:child_process";
import { appendFileSync, existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const root = process.argv[2] ?? "target/release", os = process.platform;
// The Linux packages are 6.7 MB. They should come down to 6 like the others.
const LIMIT = os === "linux" ? 7e6 : 6e6;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms)), run = (...a) => execFileSync(a[0], a.slice(1), { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] });
const say = (t) => { console.log(t); if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, t + "\n\n"); };

// ---- size
let bad = false;
for (const kind of { win32: ["nsis/.exe"], darwin: ["dmg/.dmg"], linux: ["deb/.deb", "rpm/.rpm"] }[os]) {
  const [folder, end] = kind.split("/"), at = join(root, "bundle", folder), files = existsSync(at) ? readdirSync(at).filter((f) => f.endsWith(end)) : [];
  if (!files.length) { bad = true; say(`No ${end} was built.`); }
  for (const f of files) {
    const size = statSync(join(at, f)).size, over = size > LIMIT;
    bad ||= over;
    say(`${f}: ${(size / 1e6).toFixed(2)} MB. ${over ? "That is over the limit of" : "The limit is"} ${LIMIT / 1e6} MB.`);
  }
}

// ---- time and memory
/// The app and the web view's own processes, in MB. Memory they share is counted once where the system can say so.
const memory = {
  linux: (pid) => {
    const kids = new Map(), all = [pid];
    for (const p of readdirSync("/proc").filter((d) => /^\d+$/.test(d))) try { const up = +readFileSync(`/proc/${p}/stat`, "utf8").split(") ").pop().split(" ")[1]; kids.set(up, [...(kids.get(up) ?? []), +p]); } catch {}
    for (const p of all) all.push(...(kids.get(p) ?? []));
    return all.reduce((n, p) => { try { return n + +/^Pss:\s+(\d+)/m.exec(readFileSync(`/proc/${p}/smaps_rollup`, "utf8"))[1] / 1e3; } catch { return n; } }, 0);
  },
  win32: (pid) => +run("powershell", "-NoProfile", "-Command", `$all = Get-CimInstance Win32_Process; $ids = @(${pid}); for ($i = 0; $i -lt $ids.Count; $i++) { $ids += @($all | Where-Object { $_.ParentProcessId -eq $ids[$i] -and $ids -notcontains $_.ProcessId } | ForEach-Object { $_.ProcessId }) }; (Get-CimInstance Win32_PerfFormattedData_PerfProc_Process | Where-Object { $ids -contains $_.IDProcess } | Measure-Object WorkingSetPrivate -Sum).Sum`) / 1e6,
  // The web view's processes belong to the system there, so the ones that were not there before are counted.
  darwin: (pid, before) => web().filter(([p]) => p === pid || !before.has(p)).reduce((n, [, mb]) => n + mb, 0),
};
const web = () => run("top", "-l", "1", "-stats", "pid,mem,command").split("\n").map((l) => /^\s*(\d+)\S*\s+(\d+)([KMG])\S*\s+(.*)/.exec(l)).filter((m) => m && /lala-app|com\.apple\.Web/.test(m[4])).map((m) => [+m[1], +m[2] * { K: 1e-3, M: 1, G: 1e3 }[m[3]]]);

try {
  const app = join(root, os === "win32" ? "lala-app.exe" : "lala-app"), times = [];
  let mb = 0;
  for (let i = 0; i < 3; i++) {
    const dir = mkdtempSync(join(tmpdir(), "lala-measure-")), file = join(dir, "usable"), before = new Set(os === "darwin" ? web().map(([p]) => p) : []), start = Date.now();
    const it = spawn(app, { stdio: "ignore", env: { ...process.env, LALA_HOME: join(dir, "home"), LALA_TIMING: file } }), over = new Promise((r) => { it.once("exit", r); it.once("error", r); });
    try {
      while (!existsSync(file) || !readFileSync(file, "utf8")) { if (Date.now() - start > 120000 || it.exitCode !== null || it.signalCode || !it.pid) throw new Error("the window did not open"); await sleep(20); }
      times.push(+readFileSync(file, "utf8") - start);
      await sleep(3000); // it settles
      if (it.exitCode !== null || it.signalCode) throw new Error("it closed by itself");
      try { mb = memory[os](it.pid, before); } catch {}
    } finally {
      it.kill();
      await Promise.race([over, sleep(5000)]);
      try { rmSync(dir, { recursive: true, force: true, maxRetries: 5 }); } catch {}
    }
  }
  say(`The window can be used after ${times.map((t) => (t / 1000).toFixed(2)).join(", ")} s (three starts, without the opening).`);
  say(mb > 0 ? `It takes ${Math.round(mb)} MB of memory.` : "Its memory could not be read here.");
} catch (e) {
  bad = true;
  say(`The app did not start: ${e.message.split("\n")[0]}.`);
}
process.exit(bad ? 1 : 0);
