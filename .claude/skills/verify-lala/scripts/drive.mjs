// The part of `drive` that runs inside the container. `serve` opens the window and keeps it open; every other command is one request to it.
import { execFileSync, spawn, spawnSync } from "node:child_process";
import { appendFileSync, mkdirSync, readFileSync, readdirSync, symlinkSync, writeFileSync } from "node:fs";
import http from "node:http";
import { at, make } from "./world.mjs";

const [cmd, ...args] = process.argv.slice(2);
const run = process.env.VERIFY_RUN, out = `/work/.cache/verify/${run}`, socket = at("drive.sock");
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// Every script on the page starts with these. They say what a person can see and press.
const IN_PAGE = `
const flat = (s) => String(s ?? "").replace(/\\s+/g, " ").trim().toLowerCase();
const shown = (l) => [...l].filter((e) => e.getClientRects().length && getComputedStyle(e).visibility !== "hidden");
const CONTROLS = "button, a[href], input, textarea, select, summary, [role=tab], [role=option], [role=menuitem], [role=button], [role=separator], [tabindex='0']";
const controls = (e) => shown([...(e.matches(CONTROLS) ? [e] : []), ...e.querySelectorAll(CONTROLS)]);
const name = (e) => (e.getAttribute("aria-label") || e.innerText || e.getAttribute("placeholder") || e.title || "").replace(/\\s+/g, " ").trim().slice(0, 100);
const words = (e) => [e.innerText ?? e.textContent, ...[...(e.matches("input, textarea") ? [e] : e.querySelectorAll("input, textarea"))].filter((f) => f.value && shown([f]).length).map((f) => f.value)].join("\\n").trim();
const tell = (e) => [e.getAttribute("role") || e.localName, JSON.stringify(name(e)), e.id && "#" + e.id, e.disabled && "disabled", ["selected", "pressed", "checked", "expanded"].filter((s) => e.getAttribute("aria-" + s) === "true").join(" "), e.checked && "checked"].filter(Boolean).join(" ");
const named = (text, css) => {
  const t = flat(text), all = [...new Set(shown(document.querySelectorAll(css)).flatMap(controls))].filter((e) => !e.disabled);
  for (const fits of [(n) => n === t, (n) => n.startsWith(t), (n) => n.includes(t)]) {
    const l = all.filter((e) => fits(flat(name(e))));
    if (l.length) return l.length === 1 ? l[0] : { many: l.map(tell).slice(0, 8) };
  }
};
`;

if (cmd === "serve") await serve(args[0]);
else if (cmd === "in") outside();
else {
  const r = await ask({ cmd, args, now: process.env.SOURCE_NOW });
  console.log(JSON.stringify(r, null, 1));
  process.exit(r.ok ? 0 : 1);
}

function ask(body) {
  return new Promise((done) => {
    const q = http.request({ socketPath: socket, method: "POST" }, async (r) => { let b = ""; for await (const d of r) b += d; done(JSON.parse(b)); });
    q.on("error", (e) => done({ ok: false, problem: `The window doesn't answer (${e.code}). Run: drive stop, then drive start.` }));
    q.end(JSON.stringify(body));
  });
}

/// A real command beside the window, to see what is really on disk and in git. `lala` is there too, with a folder of its own, because the window keeps its folder locked.
function outside() {
  const [place, ...rest] = args, places = ["project", "lala", "pi", "remote"];
  if (!places.includes(place) || !rest.length) { console.error("Say where, then the command: drive in " + places.join("|") + " git status"); process.exit(2); }
  const { LALA_PI, ...env } = process.env;
  const r = spawnSync(rest[0], rest.slice(1), { cwd: at(place), env: { ...env, PATH: at("bin") + ":" + env.PATH, LALA_HOME: at("cli") }, encoding: "utf8", input: "", timeout: 120000 });
  const code = r.error ? 127 : (r.status ?? 1);
  process.stdout.write(r.stdout ?? "");
  process.stderr.write(r.error ? r.error.message + "\n" : r.stderr);
  ask({ cmd: "note", args: [{ do: [cmd, ...args], exit: code, stdout: r.stdout, stderr: r.stderr }] }).then(() => process.exit(code));
}

async function serve(world) {
  mkdirSync(out, { recursive: true });
  const model = await make(world);
  symlinkSync(`${out}/lala`, at("bin/lala"));
  const env = { ...process.env, LALA_HOME: at("lala"), XDG_DATA_HOME: at("data"), PATH: at("bin") + ":" + process.env.PATH };
  delete env.LALA_PI; // Lala finds Pi the way it does for everyone: on the PATH
  const driver = spawn("tauri-driver", ["--port", "4444"], { stdio: "inherit", env });
  let id, step = 0, hiccups = 0;

  const wd = async (method, path, body) => {
    const r = await fetch("http://127.0.0.1:4444" + path, { method, body: body && JSON.stringify(body) }), v = (await r.json()).value;
    if (!r.ok) throw Object.assign(new Error(v?.message || v?.error || String(r.status)), { kind: v?.error });
    return v;
  };
  /// Only ever reads the page, so asking twice is safe. WebKit's driver now and then loses an answer; that is counted, never hidden.
  const js = async (script, ...a) => {
    for (let i = 0; ; i++) {
      try { return await wd("POST", `/session/${id}/execute/sync`, { script: IN_PAGE + script, args: a }); } catch (e) {
        if (i > 1 || !/parse script result/.test(e.message)) throw e;
        hiccups++;
        await sleep(100);
      }
    }
  };
  const until = async (ms, look) => {
    for (const end = Date.now() + ms; ; await sleep(100)) { const v = await look(); if (v || Date.now() > end) return v; }
  };
  const open = async () => {
    await until(20000, async () => { try { id = (await wd("POST", "/session", { capabilities: { alwaysMatch: { "tauri:options": { application: `${out}/lala-app` } } } })).sessionId; return true; } catch { return false; } });
    if (!id) throw new Error("The app didn't open.");
    // The page takes this off itself, so it stays when a script of the page didn't even load.
    if (!(await until(20000, () => js("return !document.body.classList.contains('wait')")))) throw new Error("The page never got ready. One of its scripts may be broken.");
    // Then Lala has to answer. Only after that the page has a title, and without an answer it says so and hides the box you write in.
    const first = await until(20000, () => js("const t = document.querySelector('#title').textContent; return t && { t, why: document.querySelector('#tail').innerText, failed: document.querySelector('#say').hidden }"));
    if (!first) throw new Error("The page is there, but Lala never answered it.");
    if (first.failed) throw new Error(`The window says "${first.t}": ${first.why}`);
    await js("if (!window.wrong) { window.wrong = []; addEventListener('error', e => wrong.push(e.message)); addEventListener('unhandledrejection', e => wrong.push(String(e.reason))); addEventListener('securitypolicyviolation', e => wrong.push('blocked ' + e.blockedURI)); }");
  };
  const pageLives = () => { try { return !!execFileSync("pgrep", ["-f", "WebKitWebProcess"]).length; } catch { return false; } };
  const picture = async (name) => {
    const file = `${String(step).padStart(3, "0")}-${name.replace(/[^\w-]+/g, "-").slice(0, 50)}.png`;
    await sleep(300); // what just came is still fading in
    writeFileSync(`${out}/${file}`, Buffer.from(await wd("GET", `/session/${id}/screenshot`), "base64"));
    return `.cache/verify/${run}/${file}`;
  };
  /// Like a person: look for it, and try again for a while if something is in front of it.
  const act = async (what, find, go) => {
    let last = `There is no ${what} on the screen.`;
    const ok = await until(15000, async () => {
      const f = await find();
      if (!f) return false;
      if (f.many) { last = `There are ${f.many.length} of ${what}: ${f.many.join(" | ")}. Add a selector to say which one.`; return false; }
      try { await go(f); return true; } catch (e) {
        if (!/intercept|stale|not interactable/.test(e.kind ?? "")) throw e;
        last = `${what} is there, but something is in front of it (${e.kind}).`;
        return false;
      }
    });
    if (!ok) throw new Error(last);
  };
  const el = (f) => `/session/${id}/element/${Object.values(f)[0]}`;
  const one = (css) => () => js("return document.querySelectorAll(arguments[0]).length > 1 && shown(document.querySelectorAll(arguments[0])).length > 1 ? { many: shown(document.querySelectorAll(arguments[0])).map(name).slice(0, 8) } : shown(document.querySelectorAll(arguments[0]))[0]", css);
  const KEYS = { enter: "\uE007", escape: "\uE00C", tab: "\uE004", space: " ", backspace: "\uE003", delete: "\uE017", up: "\uE013", down: "\uE015", left: "\uE012", right: "\uE014" }, HOLD = { ctrl: "\uE009", shift: "\uE008", alt: "\uE00A" };

  const does = {
    doctor: async (_, now) => {
      const pid = readdirSync("/proc").find((p) => /^\d+$/.test(p) && (() => { try { return readFileSync(`/proc/${p}/cmdline`, "utf8").startsWith(`${out}/lala-app`); } catch { return false; } })());
      const home = pid && readFileSync(`/proc/${pid}/environ`, "utf8").split("\0").find((l) => l.startsWith("LALA_HOME="))?.slice(10);
      let pi = "not installed";
      try { pi = execFileSync("pi", ["--version"], { env, encoding: "utf8" }).trim(); } catch { /* the world without Pi */ }
      const errors = await js("return window.wrong ?? ['the page was loaded again, so earlier errors are gone']");
      const problems = [
        !pid && "The app isn't running.",
        pid && home !== at("lala") && `The app uses ${home}, not this run's own folder.`,
        now && now !== process.env.VERIFY_SOURCE && `The source changed since this window was built (${process.env.VERIFY_SOURCE}, now ${now}). Run: drive stop, then drive start.`,
        model.exitCode !== null && "The pretend model has stopped.",
        (pi === "not installed") !== (world === "no-pi") && `Pi is ${pi} in the world ${world}.`,
        errors.length && "The page has errors.",
      ].filter(Boolean);
      return { ok: !problems.length, problems, run, world, source: process.env.VERIFY_SOURCE, pi, errors, hiccups, evidence: `.cache/verify/${run}` };
    },
    look: async ([css = "body"]) => js("const r = shown(document.querySelectorAll(arguments[0])); if (!r.length) return; const w = r.map(words).join('\\n'); return { words: w.slice(0, 5000), ...(w.length > 5000 ? { cut: w.length - 5000 } : {}), controls: r.flatMap(controls).map(tell) }", css).then((v) => v ?? Promise.reject(new Error(`Nothing on the screen matches ${css}.`))),
    press: ([text, css = "body"]) => act(`"${text}"`, () => js("return named(arguments[0], arguments[1])", text, css), (f) => wd("POST", el(f) + "/click", {})),
    click: ([css]) => act(css, one(css), (f) => wd("POST", el(f) + "/click", {})),
    type: ([css, text, enter]) => act(css, one(css), (f) => wd("POST", el(f) + "/value", { text: text + (enter === "--enter" ? KEYS.enter : "") })),
    key: async ([k, ...hold]) => {
      const v = KEYS[k.toLowerCase()] ?? k, held = hold.map((h) => HOLD[h] ?? Promise.reject(new Error(`Hold ctrl, shift or alt, not ${h}.`)));
      if ([...v].length !== 1) throw new Error(`There is no key ${k}. Use one character, or ${Object.keys(KEYS).join(", ")}.`);
      const keys = await Promise.all(held), down = (value) => ({ type: "keyDown", value }), up = (value) => ({ type: "keyUp", value });
      await wd("POST", `/session/${id}/actions`, { actions: [{ type: "key", id: "keys", actions: [...keys.map(down), down(v), up(v), ...keys.reverse().map(up)] }] });
    },
    pick: ([css, choice]) => act(`"${choice}" in ${css}`, () => js("const s = shown(document.querySelectorAll(arguments[0]))[0]; return s && [...s.options].find(o => flat(o.textContent) === flat(arguments[1]))", css, choice), (f) => wd("POST", el(f) + "/click", {})),
    folder: async ([path]) => {
      const x = (...a) => execFileSync("xdotool", a, { encoding: "utf8" }).trim();
      const win = await until(10000, () => { try { return x("search", "--onlyvisible", "--name", "Folder|Open|Select").split("\n").at(-1); } catch { return ""; } });
      if (!win) throw new Error("The system's folder window isn't open.");
      if (!path.startsWith("/")) throw new Error("Give the whole path, starting with /.");
      x("windowfocus", "--sync", win);
      x("key", "slash"); // opens the field for a path, which loses keys that come too soon
      await sleep(600);
      x("type", "--delay", "20", path.slice(1));
      await sleep(500);
      x("key", "Delete"); // the window adds a slash of its own, and would then take the first folder inside
      x("key", "Return");
      if (!(await until(5000, () => { try { return !x("search", "--onlyvisible", "--name", "Folder|Open|Select"); } catch { return true; } }))) {
        execFileSync("import", ["-window", "root", `${out}/folder-window.png`]);
        throw new Error(`The system's folder window is still open. See .cache/verify/${run}/folder-window.png.`);
      }
    },
    wait: async ([text, css = "body"]) => {
      const find = () => js("const l = shown(document.querySelectorAll(arguments[1])).map(words), t = flat(arguments[0]); return l.map(w => flat(w)).find(w => w.includes(t))?.slice(0, 600)", text, css), seen = await until(60000, find);
      if (!seen) throw new Error(`Waited a minute, and "${text}" isn't in ${css}.`);
      const shot = await picture(text);
      return { seen: css === "body" ? text : seen, picture: shot, ...((await find()) ? {} : { note: "It was gone again when the picture was taken." }) };
    },
    gone: async ([text, css = "body"]) => {
      if (!(await until(60000, () => js("const t = flat(arguments[0]); return !shown(document.querySelectorAll(arguments[1])).some(e => flat(words(e)).includes(t))", text, css)))) throw new Error(`Waited a minute, and "${text}" is still in ${css}.`);
    },
    shot: async ([name = "look"]) => ({ picture: await picture(name) }),
    size: async ([w, h]) => {
      try { await wd("POST", `/session/${id}/window/rect`, { width: +w, height: +h }); } catch { execFileSync("xdotool", ["search", "--name", "^Lala$", "windowsize", "--sync", w, h]); }
      if (!(await until(5000, () => js("return Math.abs(innerWidth - arguments[0]) < 4", +w)))) throw new Error(`The window didn't become ${w} wide.`);
    },
    reopen: async () => {
      await wd("DELETE", `/session/${id}`).catch(() => {}); // after a crash of the page there is nobody to say goodbye to
      id = undefined;
      try { execFileSync("pkill", ["-TERM", "-f", `${out}/lala-app`]); await sleep(2000); } catch { /* it closed by itself */ }
      await open();
    },
  };

  const record = (l) => appendFileSync(`${out}/steps.jsonl`, JSON.stringify({ n: step, at: new Date().toISOString(), ...l }) + "\n");
  let busy = Promise.resolve();
  const server = http.createServer(async (q, r) => {
    let b = "";
    for await (const d of q) b += d;
    const { cmd, args, now } = JSON.parse(b);
    busy = busy.then(async () => {
      if (cmd !== "doctor") step++;
      let a;
      if (cmd === "note") { record(args[0]); a = { ok: true }; } else {
        try { a = { ok: true, ...(await does[cmd](args, now)) }; } catch (e) {
          a = { ok: false, problem: e.message };
          try { a.picture = await picture("failed"); a.errors = await js("return window.wrong ?? []"); } catch { a.problem += pageLives() ? " The window doesn't answer either." : " The page's own process is gone, so WebKit crashed. See Gotchas in SKILL.md."; }
        }
        record({ do: [cmd, ...args], ...a });
      }
      r.end(JSON.stringify(a));
    });
  });

  await open();
  // The opening plays first. Any key ends it, like for everyone. `reopen` leaves it playing.
  await until(5000, () => js("return !!document.querySelector('#wedding')"));
  await does.key(["Escape"]);
  if (!(await until(10000, () => js("return !document.querySelector('#wedding')")))) throw new Error("The opening doesn't end.");
  if (world === "seeded" && !(await until(20000, () => js("return /Fake/.test(document.querySelector('#b-model').textContent)")))) throw new Error("Lala never found the pretend model.");
  server.listen(socket, () => writeFileSync(at("ready"), ""));
  driver.on("exit", () => { console.error("The driver stopped."); process.exit(1); });
}
