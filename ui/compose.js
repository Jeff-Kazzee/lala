// The box you write in: which model answers, how much agents may do, commands, files, pictures, and what is waiting.
import { E } from "./text.js";
import { $, ask, big, call, did, follow, following, invoke, list, menu, popKey, put, refill, toast, unfollow } from "./kit.js";
import { V, act, cur, inProject, pick, project, refreshNow, session, side, start } from "./app.js";
import { isOpen, openSetup } from "./setup.js";
import { back, changed, swap, swapped, wide } from "./panes.js";

const box = $("#m");

// ---- what Pi has

/// What Pi last said, by project. "" is for no project.
export const pi = {};
const reading = {};
/// What went wrong when Pi was last read, or nothing. An older answer still counts, so then it stays nothing.
export let stopped = null;
export const at = () => session()?.project ?? project ?? "";
const known = (p = at()) => pi[p] ?? pi[""] ?? Object.values(pi)[0];

/// Read Pi. The saved answer comes at once, a fresh one when it is ready.
export async function readPi(p = at(), fresh = false) {
  if (reading[p]) return reading[p];
  const get = async (fresh) => {
    const v = await invoke("look", { project: p || null, fresh }).catch((e) => {
      stopped = pi[p] ? null : String(e);
      if (!stopped || cur || isOpen()) toast(String(e)); bar(); // the new-session screen says it by itself
    });
    if (v) { stopped = null; pi[p] = v; bar(); refill(); }
    return v;
  };
  reading[p] = (async () => {
    const v = await get(fresh);
    if (v && !fresh && !v.models.length) return get(true); // someone may have signed in since
    if (v && !fresh && Date.now() / 1000 - v.at > 120) get(true);
    return v;
  })();
  try { return await reading[p]; } finally { delete reading[p]; }
}
/// Change something in Pi. Gives what Pi has now, or nothing if it didn't work.
/// Changes wait for each other. Of several models picked in a row, only the last is saved.
let line = Promise.resolve(), picks = 0;
export function changePi(step, p = at()) {
  const n = step.do === "model" ? ++picks : 0;
  const mine = line.then(async () => {
    if (n && n < picks) return;
    const v = await call("change", { project: p || null, step });
    if (!v) return;
    for (const k of Object.keys(pi)) delete pi[k];
    pi[p] = v;
    bar();
    return v;
  });
  line = mine.catch(() => {});
  return mine;
}

// ---- model, thinking and mode

export const modes = {
  ask: ["Ask first", "Everything but plain reading waits for your yes, unless you always allowed it."],
  auto: ["Auto", "A model judges risky steps you haven't allowed. What it doesn't call safe waits for your yes."],
  plan: ["Plan", "Lala writes a plan. Nothing changes before your yes."],
  full: ["YOLO", "Agents need no permission. Hooks, limits and accepting the work still count."],
};
let next = {}; // what the next new session starts with

const model = (key, p) => known(p)?.models.find((m) => `${m.provider}/${m.id}` === key);
export const choice = () => { const s = session(), k = known(); return { model: s ? s.model ?? null : null, thinking: s ? s.thinking ?? null : null, real: (s?.model ?? next.model ?? k?.model) || null, level: s?.thinking ?? next.thinking ?? k?.thinking ?? null, mode: s ? s.mode : next.mode ?? V.settings?.mode ?? "auto" }; };
/// Pi lowers a level the model doesn't have, so show what will really happen.
const level = (m, want) => (!m || m.levels.includes(want) ? want : m.levels.at(-1) === "off" ? "off" : m.levels.at(-1));
export const nameOf = (key, p) => model(key, p)?.name ?? key?.split("/").slice(1).join("/") ?? "";
export const price = (m) => (m.plan ? "on your plan" : m.cost && (m.cost[0] || m.cost[1]) ? `$${+m.cost[0].toFixed(2)} in, $${+m.cost[1].toFixed(2)} out` : "");

/// The list of Pi's own models. `on` is the one in use, `done(key)` gets the new one.
export function models(anchor, { on, thinking, first, done, think, foot, onfoot, p = at() }) {
  list(anchor, {
    label: "Models", search: "Find a model", wide: 420, end: anchor.id === "b-model", none: "Pi has no such model. Sign in to more under Setup.",
    items: async (w) => {
      const k = known(p) ?? (await readPi(p));
      if (!k) return [];
      if (!k.models.length) return [{ label: "Sign in to a model first", about: "Setup, Models and accounts", run: () => openSetup("models") }];
      const names = Object.fromEntries(k.providers.map((x) => [x.id, x.name]));
      const all = k.models.map((m) => ({ key: `${m.provider}/${m.id}`, label: m.name, also: m.id, hint: price(m), group: names[m.provider] ?? m.provider, plan: m.plan, now: `${m.provider}/${m.id}` === on }));
      const using = all.find((x) => x.now);
      all.sort((a, b) => b.plan - a.plan || a.group.localeCompare(b.group) || 0);
      const q = w.toLowerCase().split(/\s+/).filter(Boolean);
      const hits = all.filter((x) => q.every((t) => `${x.label} ${x.also} ${x.group}`.toLowerCase().includes(t)));
      return [...(w ? [] : first ?? []), ...(using && !w ? [{ ...using, group: "In use" }] : []), ...hits.filter((x) => w || !x.now)].slice(0, 400);
    },
    pick: (x) => done(x.key),
    foot: () => {
      const m = model(on, p), l = m?.levels ?? [];
      return (l.length > 1 && think ? `<div class="levels" role="group" aria-label="Thinking"><span>Thinking</span>${l.map((t) => `<button data-think="${t}" aria-pressed="${t === level(m, thinking())}">${t}</button>`).join("")}</div>` : "") + (foot?.() ?? "");
    },
    onfoot: (d, close) => { if (d.think) { think(d.think); refill(); } else onfoot?.(d, close); },
  });
}

/// In a session this changes that session. On the new-session screen it changes Pi's own default, as /model does in Pi.
export function pickModel() {
  if (!known()) readPi();
  const c = choice(), k = known();
  const own = async (model, thinking) => {
    if (cur) {
      if (await did("choose", { id: cur, choice: { model, thinking }, mode: session().mode })) await refreshNow();
    } else {
      next = { ...next, model, thinking };
      bar();
      if (await changePi({ do: "model", model, thinking: thinking ?? undefined })) toast(`${nameOf(model)} is now Pi's default.`);
    }
    bar();
  };
  models($("#b-model"), {
    on: c.real,
    thinking: () => choice().level,
    think: (t) => own(choice().real, t),
    done: (key) => own(key, level(model(key), choice().level)),
    first: cur && session().model && k?.model && session().model !== k.model ? [{ label: nameOf(k.model), hint: "Pi's default", run: async () => { await did("choose", { id: cur, choice: { model: null, thinking: null }, mode: session().mode }); refreshNow(); } }] : [],
    foot: () => (cur ? (choice().real && (choice().real !== known()?.model || choice().level !== known()?.thinking) ? '<button class="link" data-default="1">Make this Pi\'s default</button>' : '<p class="hint">This is Pi\'s default.</p>') : '<p class="hint">This is Pi\'s default, so Pi in a terminal uses it too.</p>'),
    onfoot: async (d, close) => {
      if (!d.default) return;
      const c = choice();
      close();
      if (await changePi({ do: "model", model: c.real, thinking: c.level ?? undefined })) toast(`${nameOf(c.real)} is now Pi's default.`);
    },
  });
}
export function cycleThinking() {
  const c = choice(), l = model(c.real)?.levels ?? [];
  if (l.length < 2) return toast("This model has no thinking levels.");
  const t = l[(l.indexOf(level(model(c.real), c.level)) + 1) % l.length];
  if (cur) did("choose", { id: cur, choice: { model: session().model ?? null, thinking: t }, mode: session().mode }).then(refreshNow);
  else { next.thinking = t; bar(); }
}
/// YOLO is never one slip away.
export const sure = (what) => ask({ title: "Let agents do everything?", text: `Agents in ${what} need no permission. They can push, publish, delete and change files outside the project. Hooks, limits and accepting the work still count.`, yes: "Turn on YOLO", no: "Keep asking", bad: true });
async function setMode(mode) {
  if (mode === choice().mode) return;
  if (mode === "full" && !(await sure("this session"))) return;
  if (cur) { if (await did("choose", { id: cur, choice: { model: session().model ?? null, thinking: session().thinking ?? null }, mode })) await refreshNow(); } else next.mode = mode;
  bar();
}
export const pickMode = () => menu($("#b-mode"), "How much agents may do", Object.entries(modes).map(([k, [label, about]]) => ({ label, about, now: k === choice().mode, run: () => setMode(k) })), { wide: 330, role: "listbox" });
export const cycleMode = () => { const l = ["auto", "plan", "ask"]; setMode(l[(l.indexOf(choice().mode) + 1) % l.length]); };

/// The row under the text box.
export function bar() {
  const c = choice(), m = model(c.real), s = session(), p = inProject(at());
  $("#b-mode").textContent = modes[c.mode][0];
  $("#b-mode").classList.toggle("bad", c.mode === "full");
  const t = level(m, c.level);
  $("#b-model").textContent = c.real ? nameOf(c.real) + (t && t !== "off" ? `, ${t}` : "") : known() ? "Pick a model" : stopped ? "No Pi yet" : "Reading Pi";
  const full = s?.context && m?.context ? Math.min(100, Math.round((s.context / m.context) * 100)) : 0;
  $("#b-full").hidden = !full;
  $("#b-full").textContent = `${full}% full`;
  $("#b-full").title = full ? `Lala's memory of this session holds ${big(s.context)} of ${big(m.context)} tokens.` : "";
  $("#b-full").classList.toggle("bad", full > 80);
  $("#box").textContent = !at() ? "" : s?.settled ? "This one is settled. Write to bring it back." : p?.unborn ? "This folder has no commit yet, so agents change it directly. After a first commit, each session gets its own copy." : !p?.git ? "This folder isn't in git, so agents change it directly." : { ask: "Everything but plain reading waits for your yes, unless you always allowed it.", plan: "Nothing changes before you say yes to a plan.", full: "Agents work in their own copy and need no permission. Hooks and limits still count.", auto: "Agents work in their own copy. A model judges risky steps you haven't allowed, or asks you." }[c.mode];
  const q = s?.queued ?? [];
  put($("#queue"), q.map((t, i) => `<div><span>${E(t)}</span><button class="link" data-now="${i}" data-k="qn${i}">Send now</button><button class="link" data-drop="${i}" data-k="qd${i}">Remove</button></div>`).join(""));
  $("#queue").hidden = !q.length;
}
$("#queue").addEventListener("click", (e) => {
  const b = e.target.closest("button");
  if (b) call("unqueue", { id: cur, n: +(b.dataset.now ?? b.dataset.drop), now: "now" in b.dataset });
});
export async function tidy() {
  const s = session();
  if (!s) return;
  const v = await ask({ title: "Tidy Lala's memory?", text: "Lala keeps a summary of this session and forgets the details. The chat stays here for you to read.", fields: [{ name: "words", label: "Anything it must keep", place: "Optional" }], yes: "Tidy it" });
  if (v) call("compact", { id: s.id, words: v.words });
}

// ---- pictures

const pics = {};
const mine = () => (pics[cur ?? ""] ??= []);
export function thumbs() {
  const el = $("#pics");
  el.replaceChildren(...mine().map((url, i) => {
    const b = Object.assign(document.createElement("button"), { type: "button", title: "Remove this picture" });
    b.setAttribute("aria-label", `Remove picture ${i + 1}`);
    b.append(Object.assign(document.createElement("img"), { src: url, alt: "" }));
    b.addEventListener("click", () => { mine().splice(i, 1); thumbs(); });
    return b;
  }));
  el.hidden = !mine().length;
}
function add(files) {
  for (const f of files) {
    if (!/^image\/(png|jpeg|gif|webp)$/.test(f.type)) { toast("Only PNG, JPEG, GIF and WebP pictures go here. Type @ to name a file of the project."); continue; }
    if (f.size > 8e6) { toast("That picture is over 8 MB."); continue; }
    const r = new FileReader(), to = mine();
    r.onload = () => { to.push(r.result); thumbs(); };
    r.readAsDataURL(f);
  }
  if (files.length) box.focus();
}
export const takePics = () => mine().splice(0);
export const givePics = (l) => { mine().push(...l); thumbs(); };
$("#pic-file").addEventListener("change", (e) => { add([...e.target.files]); e.target.value = ""; });
box.addEventListener("paste", (e) => { const f = [...e.clipboardData.files]; if (f.length) { e.preventDefault(); add(f); } });
const chatPane = $(".chat");
chatPane.addEventListener("dragover", (e) => { if ([...e.dataTransfer.types].includes("Files")) { e.preventDefault(); chatPane.classList.add("over"); } });
chatPane.addEventListener("dragleave", (e) => { if (!chatPane.contains(e.relatedTarget)) chatPane.classList.remove("over"); });
addEventListener("dragover", (e) => e.preventDefault());
addEventListener("drop", (e) => { e.preventDefault(); chatPane.classList.remove("over"); if (chatPane.contains(e.target)) add([...e.dataTransfer.files]); });

export const plus = () => menu($("#plus"), "Add", [
  { label: "Picture", hint: "or paste it", run: () => $("#pic-file").click() },
  { label: "File of the project", hint: "@", run: () => insert("@") },
  { label: "Command or skill", hint: "/", run: () => { box.value = "/" + box.value.replace(/^\//, ""); insert("", 1); } },
  { label: "Run something yourself", hint: "!", run: () => { box.value = "!" + box.value.replace(/^!/, ""); insert("", 1); } },
]);
function insert(t, to) {
  box.focus();
  if (to !== undefined) box.setSelectionRange(to, to);
  const i = box.selectionStart, before = box.value.slice(0, i);
  box.setRangeText((t && before && !/\s$/.test(before) ? " " : "") + t, i, box.selectionEnd, "end");
  box.dispatchEvent(new Event("input"));
}

// ---- "/" for commands and "@" for files

/// Lala's own commands. The rest of the list is Pi's: skills, prompts and what plugins add.
export const own = () => [
  { name: "model", about: "Pick the model and how hard it thinks", run: pickModel },
  { name: "mode", about: "How much agents may do on their own", run: pickMode },
  { name: "plan", about: "Lala writes a plan before anyone starts", run: () => setMode("plan") },
  { name: "new", about: "Start a new session", run: () => start(null) },
  ...(cur ? [
    { name: "compact", about: "Tidy Lala's memory of this session", run: tidy },
    { name: "name", about: "Rename this session", run: () => act.rename(cur) },
    { name: "fork", about: "Carry on in a copy of this session", run: () => act.fork(cur) },
    { name: "copy", about: "Copy Lala's last answer", run: act.copyLast },
    { name: "export", about: "Save the conversation as a web page", run: () => act.export(cur) },
    { name: "settle", about: "Close this session", run: () => act.settle(cur) },
    { name: "delete", about: "Delete this session for good", run: () => act.remove(cur) },
    { name: "stop", about: "Stop every agent in this session", run: () => call("stop", { id: cur }) },
    { name: "changes", about: "See, save and share what changed", run: () => side("changes") },
  ] : []),
  { name: "terminal", about: "Open a terminal in the project", run: () => side("term") },
  { name: "login", about: "Sign in to a model provider", run: () => openSetup("models") },
  ...[["skills", "Turn Pi's skills on and off"], ["plugins", "Add or remove Pi's plugins"], ["mcp", "Connect other services"], ["settings", "Everything else"]].map(([name, about]) => ({ name, about, run: () => openSetup(name === "settings" ? "look" : name) })),
];
/// Something typed after "/" that Lala does itself. True when it did.
export function runOwn(text) {
  const c = own().find((c) => text === "/" + c.name);
  c?.run();
  return !!c;
}
const kinds = { skill: "Skills", prompt: "Commands", extension: "From plugins" };
async function commands(w) {
  const k = known() ?? (await readPi());
  const lala = own().map((c) => ({ label: "/" + c.name, about: c.about, group: "Lala", run: () => { box.value = ""; box.dispatchEvent(new Event("input")); c.run(); } }));
  const theirs = (k?.commands ?? []).map((c) => ({ label: "/" + c.name, about: c.about, group: kinds[c.source] ?? "Pi", run: () => { box.value = `/${c.name} `; insert(""); } }));
  const q = w.toLowerCase(), all = [...lala, ...theirs.filter((c) => !lala.some((m) => m.label === c.label)).sort((a, b) => a.group.localeCompare(b.group))];
  return [...all.filter((c) => c.label.slice(1).toLowerCase().startsWith(q)), ...all.filter((c) => !c.label.slice(1).toLowerCase().startsWith(q) && c.label.toLowerCase().includes(q))];
}
async function mention(w) {
  const id = cur ?? project;
  if (!id) return [];
  const got = await call("find_files", { id, words: w }) ?? [];
  return got.slice(0, 20).map((p) => ({ label: p, run: () => {
    const i = box.selectionStart, from = box.value.slice(0, i).lastIndexOf("@");
    box.setRangeText(`@${/\s/.test(p) ? `"${p}"` : p} `, from, i, "end");
    box.dispatchEvent(new Event("input"));
  } }));
}
let which = "";
function suggest() {
  const before = box.value.slice(0, box.selectionStart), slash = before.match(/^\/([\w:.-]*)$/), file = before.match(/(?:^|\s)@([^\s"]*)$/);
  const kind = slash ? "/" : file ? "@" : "";
  if (!kind) { which = ""; return unfollow(); }
  if (which === kind && following()) return follow((slash ?? file)[1]);
  which = kind;
  list($("#say"), { label: slash ? "Commands" : "Files", wide: 460, up: true, follow: box, items: slash ? commands : mention, words: (slash ?? file)[1] });
}
box.addEventListener("input", suggest);
box.addEventListener("blur", () => setTimeout(() => document.activeElement !== box && unfollow(), 150)); // unless the user is already back in it
/// True when a list above the box used the key.
export const boxKey = (e) => following() && popKey(e);

// ---- the command centre

export function centre() {
  const things = [
    ...own().map((c) => ({ label: c.about, hint: "/" + c.name, group: "Do", run: c.run })),
    { label: "Usage of your plans and API keys", group: "Do", run: () => $("#t-usage").click() },
    { label: "Day or night", group: "Do", run: () => $("#mode").click() },
    ...(wide() ? [{ label: swapped() ? "Put the chat back in the middle" : "Swap the chat and the files", group: "Do", run: swap }] : []),
    ...(changed() ? [{ label: "Put the panes back in their usual places", group: "Do", run: back }] : []),
  ];
  list($("#centre-at"), {
    label: "Go to", search: "Go to a session, a file or a command", wide: 560,
    items: async (w) => {
      const low = w.toLowerCase(), open = V.sessions.filter((s) => (w ? s.title.toLowerCase().includes(low) : !s.settled)).slice(0, w ? 12 : 6).map((s) => ({ label: s.title, hint: inProject(s.project)?.name, group: "Sessions", now: s.id === cur, run: () => pick(s.id) }));
      const deep = w.length > 2 ? (await call("search", { words: w }) ?? []).map(session).filter((s) => s && !open.some((o) => o.label === s.title)).slice(0, 6).map((s) => ({ label: s.title, hint: "in the chat", group: "Sessions", run: () => pick(s.id) })) : [];
      const files = cur && w.length > 1 ? (await call("find_files", { id: cur, words: w }) ?? []).slice(0, 8).map((p) => ({ label: p, group: "Files", run: () => act.file(p) })) : [];
      return [...open, ...deep, ...things.filter((t) => `${t.label} ${t.hint ?? ""}`.toLowerCase().includes(low)), ...files];
    },
  });
}

export const starting = () => { const n = next; next = {}; return { model: n.model ?? null, thinking: n.thinking ?? null, mode: n.mode ?? null }; };
