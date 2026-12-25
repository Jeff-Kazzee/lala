// Mazu's window. It shows what the Rust core knows and sends back what you click. It keeps no work of its own.
import { scene, boat } from "./scene.js";
import { E, inline, md, diff } from "./text.js";
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const $ = (s) => document.querySelector(s);
const $$ = (s) => [...document.querySelectorAll(s)];
const root = document.documentElement;
const panes = $(".panes"), log = $("#log"), box = $("#m");
const wide = () => innerWidth >= 1080;
const lamp = '<svg viewBox="0 0 18 28" aria-hidden="true"><path d="M9 0v4" stroke="var(--call)" stroke-width="1.5"/><path d="M5 5C-1 9-1 17 5 21H13C19 17 19 9 13 5Z" fill="var(--verm)"/><path d="M5 3.5h8v2H5zM5 20.5h8v2H5z" fill="var(--gold)"/><path d="M9 23v5" stroke="var(--verm)" stroke-width="1.5"/></svg>';

let V = { projects: [], sessions: [], agents: [] };
let cur = null; // the open session, or null on the new-session screen
let project = null; // picked on the new-session screen
let missing = []; // programs Mazu needs that aren't installed
let chat = { from: 0, items: [] };
let listing = { notes: [], changed: [], folder: "" };
let view = null; // the right pane: {k: "file" | "issue" | "pr" | "plugins", ...}
let shown = null; // the open file's text and changes
let how = "";
let older = false; // show every settled session
let hits = null; // sessions found by the search box
const live = {}, draft = {}, github = {};

const session = (id = cur) => V.sessions.find((s) => s.id === id);
const inProject = (id) => V.projects.find((p) => p.id === id);
const notes = () => new Set(listing.notes);

// ---- small tools

async function call(cmd, args) {
  try {
    return await invoke(cmd, args);
  } catch (e) {
    toast(String(e));
  }
}

/// Replace what an element shows, but only when it changed, and keep the keyboard where it was.
const last = new WeakMap();
function put(el, html) {
  if (last.get(el) === html) return;
  const at = el.contains(document.activeElement) ? document.activeElement.dataset.k : null;
  el.innerHTML = html;
  last.set(el, html);
  if (at) [...el.querySelectorAll("[data-k]")].find((b) => b.dataset.k === at)?.focus({ preventScroll: true });
}

/// Run f soon, and at most once every ms.
function calm(f, ms) {
  let timer = null, again = false;
  return function go() {
    if (timer) return void (again = true);
    timer = setTimeout(async () => {
      await f();
      timer = null;
      if (again) { again = false; go(); }
    }, ms);
  };
}

let undo = null;
function toast(text, back) {
  const t = $("#toast");
  t.firstElementChild.textContent = text;
  undo = back;
  $("#undo").hidden = !back;
  t.hidden = false;
  clearTimeout(toast.timer);
  toast.timer = setTimeout(() => (t.hidden = true), 9000);
}

const ago = (t) => {
  const s = Date.now() / 1000 - t;
  return s < 90 ? "now" : s < 5400 ? Math.round(s / 60) + " min" : s < 129600 ? Math.round(s / 3600) + " h" : Math.round(s / 86400) + " days";
};
const day = (t) => {
  const d = new Date(t * 1000), now = new Date(), start = (x) => new Date(x.getFullYear(), x.getMonth(), x.getDate());
  const n = Math.round((start(now) - start(d)) / 864e5);
  if (n < 2) return n < 1 ? "Today" : "Yesterday";
  return d.toLocaleDateString(undefined, n < 7 ? { weekday: "long" } : { day: "numeric", month: "long", year: d.getFullYear() === now.getFullYear() ? undefined : "numeric" });
};
const count = (n) => ["No", "One", "Two", "Three", "Four", "Five", "Six"][n] ?? String(n);
const big = (n) => (n >= 1e6 ? (n / 1e6).toFixed(1) + "M" : n >= 1e4 ? Math.round(n / 1e3) + "k" : n >= 1e3 ? (n / 1e3).toFixed(1) + "k" : String(n));

/// "bash cargo test" becomes "running cargo test".
const verbs = { read: "reading", grep: "searching for", find: "looking for", ls: "looking in", bash: "running", powershell: "running", edit: "changing", write: "writing", start_ensemble: "sending an ensemble", ask_user: "asking you", write_note: "writing a note", hand_over: "handing over", verdict: "writing the verdict" };
const doing = (d) => {
  const [tool, ...rest] = d.trim().split("\n")[0].split(" ");
  return ((verbs[tool] ?? tool) + " " + rest.join(" ")).trim();
};

// ---- left

const mark = (s) => (s.settled ? `<i>${ago(s.updated)}</i>` : s.state === "needs" ? '<i class="n">needs you</i>' : s.state === "working" ? '<i class="w">working</i>' : `<i>${ago(s.updated)}</i>`);
const row = (s) => `<button class="row" data-s="${E(s.id)}" data-k="s ${E(s.id)}" aria-current="${s.id === cur}"><span>${E(s.title)}</span>${mark(s)}</button>`;

function left() {
  if (hits) {
    const found = hits.map((id) => session(id)).filter(Boolean);
    put($("#inbox"), found.length ? "<h2>Found</h2>" + found.map(row).join("") : '<p class="note">Nothing matches that.</p>');
    return;
  }
  const open = V.sessions.filter((s) => !s.settled), need = open.filter((s) => s.state === "needs"), old = V.sessions.filter((s) => s.settled);
  const groups = V.projects.map((p) => [p, open.filter((s) => s.project === p.id)]).filter(([, l]) => l.length).sort((a, b) => b[1][0].updated - a[1][0].updated);
  const few = older ? old : old.slice(0, 5);
  put($("#inbox"),
    (need.length ? "<h2>Needs you</h2>" + need.map((s) => `<button class="wait" data-s="${E(s.id)}" data-k="n ${E(s.id)}">${lamp}<b>${E(s.asks[0].q)}</b><small>${E(s.title)}</small></button>`).join("") : "") +
    (groups.length ? "<h2>Active</h2>" + groups.map(([p, l]) => `<h3>${E(p.name)}</h3>` + l.map(row).join("")).join("") : '<p class="note">No open sessions.</p>') +
    (old.length ? "<h2>Settled</h2>" + few.map(row).join("") : "") +
    (few.length < old.length ? `<button class="row" id="older" data-k="older"><i>Show ${old.length - few.length} older</i></button>` : ""));
}

function sky() {
  const need = V.sessions.filter((s) => s.state === "needs").length, out = V.agents.filter((a) => a.name !== "Mazu").length;
  put($("#sum"), `${need ? `${count(need)} ${need === 1 ? "session needs" : "sessions need"} you.` : "Nothing needs you."}<span> ${out ? `${count(out)} ${out === 1 ? "agent is" : "agents are"} out.` : ""}</span>`);
  fleet();
}

/// Every ensemble member is a boat. Mazu itself stays home, in the pavilion.
const slots = [2130, 2470, 1800, 1480, 1200, 920], boats = new Map(), home = [2960, 318, 0.9];
function place(el, [x, y, k]) {
  el.style.setProperty("--x", x + "px");
  el.style.setProperty("--y", y + "px");
  el.style.setProperty("--k", k);
}
function fleet() {
  const here = new Set();
  for (const a of V.agents) {
    if (a.name === "Mazu") continue;
    const key = a.session + "/" + a.name;
    here.add(key);
    let b = boats.get(key);
    if (!b) {
      const slot = slots.findIndex((_, i) => ![...boats.values()].some((o) => o.slot === i));
      if (slot < 0) continue; // the lake is full; the inbox still lists everyone
      const el = document.createElementNS("http://www.w3.org/2000/svg", "g");
      el.innerHTML = boat + `<text class="tag" x="4" y="50" text-anchor="middle">${E(a.name)}</text>`;
      el.setAttribute("tabindex", "0");
      el.setAttribute("role", "button");
      el.dataset.s = a.session;
      el.classList.add("boat", "home");
      place(el, home);
      $("#water").append(el);
      el.getBoundingClientRect(); // start at the pavilion, then sail
      el.classList.remove("home");
      place(el, [slots[slot], 302 + ((slot * 5) % 13), 1.24 - ((slot * 7) % 3) * 0.09]);
      boats.set(key, (b = { el, slot }));
    }
    b.el.classList.toggle("needs", a.state === "needs");
    b.el.setAttribute("aria-label", `${a.name}, on ${session(a.session)?.title ?? "a session"}${a.state === "needs" ? ", needs you" : ""}`);
  }
  for (const [key, { el }] of boats) {
    if (here.has(key)) continue;
    boats.delete(key);
    el.classList.remove("needs");
    el.classList.add("home");
    el.removeAttribute("tabindex");
    place(el, home);
    setTimeout(() => el.remove(), 3600);
  }
}

// ---- middle

function message(m, before) {
  const line = !before || day(before.at) !== day(m.at) ? `<p class="day">${day(m.at)}</p>` : "";
  if (m.who === "note") return `${line}<p class="aside">${inline(m.text, notes())}</p>`;
  if (m.who === "you") return `${line}<div class="msg me"><b>You</b>${E(m.text)}</div>`;
  return `${line}<div class="msg"><b>Mazu</b><div class="md">${md(m.text, notes())}</div></div>`;
}

/// Change the chat without losing your place: stay at the end if you were there.
function keep(f) {
  const end = log.scrollHeight - log.scrollTop - log.clientHeight < 90;
  f();
  if (end) log.scrollTop = log.scrollHeight;
}
const drawChat = () => ($("#old").innerHTML = chat.items.map((m, i) => message(m, chat.items[i - 1])).join(""));

function tail() {
  if (!cur) return;
  const s = session();
  if (!s) return;
  const text = (live[cur] ?? "").trim(), e = s.ensemble, crew = V.agents.filter((a) => a.session === cur && a.name !== "Mazu");
  const busy = crew.find((a) => a.state === "working"), lead = V.agents.find((a) => a.session === cur && a.name === "Mazu");
  let html = text ? `<div class="msg"><b>Mazu</b><div class="md">${md(text, notes())}</div></div>` : "";
  if (e && crew.length) {
    html += `<section class="ens"><header><h3>${E(e.name)}</h3><span>${E(e.line)}</span></header><ol class="loop">${e.steps.map((t, i) => `<li class="${i < e.at ? "was" : i === e.at ? "now" : ""}"${i === e.at ? ' aria-current="step"' : ""}>${E(t)}</li>`).join("")}</ol><span>${busy ? `${E(busy.name)} is ${E(doing(busy.doing))}` : s.asks.length ? "Waiting for you" : ""}</span></section>`;
  }
  for (const a of s.asks) {
    const why = a.kind === "gate" ? `<pre>${E(a.why)}</pre>` : a.why ? `<p>${inline(a.why, notes())}</p>` : "";
    html += `<section class="ask"><h3>${E(a.q)}</h3>${why}<div><button class="btn go" data-yes="${E(a.id)}" data-k="y ${E(a.id)}">${E(a.yes)}</button><button class="btn quiet" data-no="${E(a.id)}" data-k="x ${E(a.id)}">${E(a.no)}</button>${a.file ? `<button class="link" data-f="${E(a.file)}">See evidence</button>` : ""}</div></section>`;
  }
  keep(() => put($("#tail"), html));
  $("#title").textContent = s.title;
  $("#line").textContent = inProject(s.project)?.name + (lead ? `, Mazu is ${doing(lead.doing || "thinking")}` : s.settled ? ", settled" : "");
  $("#stop").hidden = !V.agents.some((a) => a.session === cur && a.state === "working") && s.state !== "working";
  $("#settle").hidden = s.settled || s.state !== "";
  const git = inProject(s.project)?.git;
  $("#box").textContent = s.settled ? "This one is settled. Write to bring it back." : git ? "Agents work in their own copy. Pushing, publishing and deleting ask first." : "This folder isn't in git, so agents change it directly. Publishing and deleting ask first.";
}

/// The new-session screen.
function fresh() {
  project = inProject(project)?.id ?? V.sessions[0]?.project ?? V.projects[0]?.id ?? null;
  $("#title").textContent = "New session";
  $("#line").textContent = "";
  for (const id of ["#stop", "#settle"]) $(id).hidden = true;
  $("#old").innerHTML = "";
  put($("#tail"), `<section class="fresh">${missing.length ? `<div class="ask"><h3>${missing.length === 1 ? "One thing is" : "A few things are"} missing</h3>${missing.map((m) => `<p>${E(m.why)}</p>`).join("")}<div><button class="btn quiet" id="again">Look again</button></div></div>` : ""}<h2>${V.projects.length ? "Which project?" : "Start with a project"}</h2>${V.projects.length ? `<div class="pick">${V.projects.map((p) => `<button data-p="${E(p.id)}" data-k="p ${E(p.id)}" aria-pressed="${p.id === project}" title="${E(p.path)}">${E(p.name)}</button>`).join("")}</div>` : '<p class="note">A project is a folder on this computer. Mazu reads it, and sends small teams to do the work.</p>'}<button class="${V.projects.length ? "link" : "btn go"}" id="add">Add a project</button></section>`);
  const p = inProject(project);
  $("#box").textContent = !p ? "" : p.git ? "Agents work in their own copy. Pushing, publishing and deleting ask first." : "This folder isn't in git, so agents change it directly. Publishing and deleting ask first.";
}

async function newMessages() {
  const id = cur, page = await call("chat", { id });
  if (!page || id !== cur) return;
  const [from, items] = page, known = chat.from + chat.items.length;
  if (from > known) {
    chat = { from, items };
    keep(drawChat);
    return;
  }
  const add = items.slice(known - from);
  if (!add.length) return;
  for (const m of add) {
    if (m.who !== "mazu") continue;
    // The finished message replaces the text that was streaming in. Keep anything that came after it.
    const text = (live[id] ?? "").trimStart(), said = m.text.trim();
    live[id] = text.startsWith(said) ? text.slice(said.length) : "";
  }
  keep(() => {
    let before = chat.items.at(-1), html = "";
    for (const m of add) { html += message(m, before); before = m; }
    chat.items.push(...add);
    $("#old").insertAdjacentHTML("beforeend", html);
  });
}

let paging = false;
async function olderMessages() {
  if (paging || !cur || !chat.from) return;
  paging = true;
  const id = cur, page = await call("chat", { id, before: chat.from });
  if (page && id === cur) {
    const h = log.scrollHeight, y = log.scrollTop;
    chat = { from: page[0], items: [...page[1], ...chat.items] };
    drawChat();
    log.scrollTop = y + log.scrollHeight - h;
  }
  paging = false;
}

// ---- right

const fileRow = (path, note) => `<button class="row" data-f="${E(path)}" data-note="${note ? 1 : ""}" data-k="f ${note} ${E(path)}" title="${E(path)}" aria-current="${view?.k === "file" && view.path === path && view.note === note}"><span>${E(path)}</span></button>`;

let found = null;
function files() {
  const f = !view || view.k === "file";
  $("#files").hidden = $(".hunt").hidden = !f || !cur;
  $("#back").hidden = f;
  $("#rt").textContent = f ? "Files" : view.k === "plugins" ? "Plugins" : `${view.k === "pr" ? "Pull request" : "Issue"} ${view.x.number}`;
  if (!f) return;
  put($("#files"), found
    ? found.length ? found.map((p) => fileRow(p, false)).join("") : '<p class="note">No file has that name.</p>'
    : (listing.notes.length ? "<h2>Notes</h2>" + listing.notes.map((p) => fileRow(p, true)).join("") : "") + (listing.changed.length ? "<h2>Changed</h2>" + listing.changed.map((p) => fileRow(p, false)).join("") : ""));
}

function sheet(name, tabs, html) {
  put($("#body"), `<div class="sheet"><div class="top"><span title="${E(name)}">${E(name)}</span><div>${tabs.map((t) => `<button data-how="${t}" data-k="h ${t}" aria-pressed="${t === how}">${t}</button>`).join("")}</div></div><div class="doc">${html}</div></div>`);
}

function body() {
  files();
  if (!view) return put($("#body"), `<p class="note" id="empty">${cur ? "Notes, evidence and changed files show up here." : "Files show up here once a session starts."}</p>`);
  if (view.k === "plugins") return drawPlugins();
  if (view.k === "file") {
    if (!shown) return;
    const tabs = [...(view.path.endsWith(".md") ? ["Preview"] : []), ...(shown.note ? [] : ["Text"]), ...(shown.diff ? ["Changes"] : [])];
    if (!tabs.includes(how)) how = tabs[0] === "Text" && shown.diff ? "Changes" : tabs[0] ?? "";
    if (tabs.length === 1 && how !== "Changes") tabs.length = 0;
    const html = how === "Changes" ? diff(shown.diff) : shown.note ? `<p class="meta">${E(shown.note)}</p>` : how === "Preview" ? `<div class="md">${md(shown.text, view.note ? notes() : new Set())}</div>` : `<pre>${E(shown.text)}</pre>`;
    return sheet(view.path, tabs, html);
  }
  const { x, repo, k } = view;
  const state = k === "pr" ? `<p class="meta">${x.isDraft ? "Draft, " : ""}<span class="${x.checks === "checks failed" ? "bad" : ""}">${E(x.checks)}</span>${x.conflict ? ", conflicts with its base branch" : ""}</p>` : "";
  sheet(repo, [], `<h1>${E(x.title)}</h1>${state}<div class="md">${x.body?.trim() ? md(x.body, new Set()) : '<p class="meta">Nothing written.</p>'}</div><div class="act"><button class="btn go" id="give">${k === "pr" ? "Ask Mazu to review" : "Give to Mazu"}</button><button class="btn quiet" data-url="${E(x.url)}">Open on GitHub</button></div>`);
}

async function openFile(path, note, move = true) {
  view = { k: "file", path, note };
  shown = null;
  const want = view, id = cur, r = await call("read_file", { id, note, path });
  if (view !== want || id !== cur) return;
  shown = r ?? { text: "", note: "Mazu couldn't open this file.", diff: null };
  body();
  if (move) { $("#body").scrollTop = 0; see(); }
}

/// Read the lists again while agents work, and the open file with them.
async function refreshFiles() {
  const id = cur, l = id && (await call("list_files", { id }));
  if (!l || id !== cur) return;
  listing = l;
  if (!view && l.notes.length) return openFile(l.notes[0], true, false);
  if (view?.k === "file") {
    const want = view, r = await invoke("read_file", { id, note: view.note, path: view.path }).catch(() => null);
    if (r && view === want && id === cur) shown = r;
  }
  body();
}

let plugins = null;
async function openPlugins() {
  plugins = await call("list_plugins");
  if (!plugins) return;
  view = { k: "plugins" };
  body();
  see();
}
function drawPlugins() {
  const line = { new: "Not approved. It can't load.", changed: "Its files changed since you approved it, so it can't load." };
  put($("#body"), `<div class="plug"><p>A plugin can do anything you can do on this computer, so read it before you approve it. Mazu loads only approved ones, and only while their files stay exactly the same.</p><p class="note">Put a plugin's folder in ${E(plugins.folder)}</p>${plugins.plugins.map((p) => `<article><div><h3>${E(p.name)}</h3>${p.about ? `<p>${E(p.about)}</p>` : ""}<p class="${p.state === "changed" ? "bad" : ""}">${line[p.state] ?? `Approved ${day(p.at).toLowerCase()}${p.on ? "" : ", turned off"}`}</p></div>${p.state === "approved" ? `<button class="btn quiet" data-turn="${E(p.name)}" data-on="${p.on ? "" : 1}" data-k="t ${E(p.name)}">Turn ${p.on ? "off" : "on"}</button>` : `<button class="btn quiet" data-approve="${E(p.name)}" data-k="a ${E(p.name)}">Approve</button>`}</article>`).join("")}</div>`);
}

// ---- GitHub and usage

async function openList(kind, force = false) {
  const el = $("#p-" + kind);
  if (!github[kind]) put(el, '<p class="note">Reading GitHub.</p>');
  const all = await call("github", { kind, force });
  if (!all) return;
  github[kind] = all;
  const status = (x) => (kind === "pr" ? (x.conflict ? "conflicts" : x.checks.replace("checks ", "")) : "#" + x.number);
  const bad = (x) => x.conflict || x.checks === "checks failed";
  put(el, (all.length ? all.map((r, i) => `<h3>${E(r.repo)}</h3>${r.error ? `<p class="note">${E(r.error)}</p>` : ""}${r.items.map((x, j) => `<button class="row" data-gh="${kind} ${i} ${j}" data-k="g ${i} ${x.number}"><span class="wrap">${E(x.title)}</span><i class="${bad(x) ? "n" : ""}">${E(status(x))}</i></button>`).join("") || (r.error ? "" : `<p class="note">No open ${kind === "pr" ? "pull requests" : "issues"}.</p>`)}${r.items.length === 100 ? '<p class="note">These are the newest 100.</p>' : ""}`).join("") : '<p class="note">None of your projects are on GitHub yet.</p>') + (all.length ? `<p class="note"><button class="link" data-again="${kind}">Read again</button></p>` : ""));
}

async function openUsage() {
  const u = await call("usage", { days: 7 });
  if (!u) return;
  const list = (t, l) => (l.length ? `<h2>${t}</h2>` + l.map((x) => `<div class="row" title="${x.input} read, ${x.output} written, ${x.cached} from cache"><span>${E(x.name)}</span><i>${big(x.input + x.output)}</i></div>`).join("") : "");
  const cost = u.projects.reduce((n, p) => n + p.cost, 0);
  put($("#p-usage"), u.projects.length ? `<p class="note">New tokens in the last 7 days.</p>${list("By project", u.projects)}${list("By agent", u.agents)}${list("By model", u.models)}<p class="note">At API prices this comes to $${cost.toFixed(2)}. On a ChatGPT or Grok plan it counts toward the plan instead.</p>` : '<p class="note">No tokens used in the last 7 days.</p>');
}

// ---- moving around

function go(pane) {
  panes.dataset.pane = pane;
  for (const b of $$(".mob button")) b.setAttribute("aria-pressed", b.dataset.go === pane);
  if (pane === "chat") log.scrollTop = log.scrollHeight;
}
function see() {
  if (wide()) { delete panes.dataset.nofiles; label(); } else go("files");
}
function label() {
  $("#show").textContent = wide() && !("nofiles" in panes.dataset) ? "Hide files" : "Files";
  $("#swap").textContent = "swap" in panes.dataset ? "Swap back" : "Swap with chat";
}

async function pick(id) {
  draft[cur ?? ""] = box.value;
  cur = id;
  box.value = draft[id ?? ""] ?? "";
  size();
  view = shown = found = null;
  how = $("#hunt-file").value = "";
  chat = { from: 0, items: [] };
  listing = { notes: [], changed: [], folder: "" };
  left();
  if (!id) {
    fresh();
    body();
    go("chat");
    return box.focus();
  }
  const [page, l] = await Promise.all([call("chat", { id }), call("list_files", { id })]);
  if (cur !== id) return;
  if (page) chat = { from: page[0], items: page[1] };
  if (l) listing = l;
  drawChat();
  tail();
  go("chat");
  newMessages(); // anything said while this was loading
  const first = session()?.asks.find((a) => a.file)?.file ?? listing.notes[0];
  if (first) await openFile(first, true, false);
  else body();
}

const size = () => {
  if (CSS.supports("field-sizing", "content")) return;
  box.style.height = "auto";
  box.style.height = box.scrollHeight + "px";
};

async function send() {
  const text = box.value.trim(), id = cur;
  if (!text) return;
  if (!id && !project) return toast("Add a project first, so Mazu knows where to work.");
  $("#send").disabled = true;
  const done = id ? (await call("say", { id, text })) !== undefined : await call("new_session", { project, text });
  $("#send").disabled = false;
  if (!done) return;
  box.value = draft[id ?? ""] = "";
  size();
  if (id) return void (log.scrollTop = log.scrollHeight);
  V = (await call("view")) ?? V;
  cur = null;
  pick(done);
}

const start = (id, text) => {
  project = id ?? project;
  pick(null);
  if (text) { box.value = text; size(); }
};

const dirty = new Set();
const refresh = calm(async () => {
  const mine = dirty.delete(cur);
  dirty.clear();
  V = (await call("view")) ?? V;
  if (mine) await newMessages();
  left();
  sky();
  if (cur) tail(); else fresh();
}, 80);
const refreshSlowly = calm(refreshFiles, 900);
const streamed = calm(tail, 60);

const clicks = {
  s: (d) => pick(d.s),
  new: () => start(null),
  p: (d) => { project = d.p; fresh(); box.focus(); },
  f: (d) => openFile(d.f, d.note === undefined || d.note === "1"),
  yes: (d) => call("answer", { id: cur, ask: d.yes, yes: true }),
  no: (d) => call("answer", { id: cur, ask: d.no, yes: false }),
  how: (d) => { how = d.how; body(); },
  go: (d) => go(d.go),
  again: (d) => openList(d.again, true),
  url: (d) => call("open_github", { url: d.url }),
  approve: async (d) => { await call("approve_plugin", { name: d.approve }); openPlugins(); },
  turn: async (d) => { await call("turn_plugin", { name: d.turn, on: !!d.on }); openPlugins(); },
  gh: (d) => {
    const [k, i, j] = d.gh.split(" "), r = github[k][i];
    view = { k, repo: r.repo, x: r.items[j] };
    body();
    $("#body").scrollTop = 0;
    see();
  },
};
const buttons = {
  older: () => { older = true; left(); },
  add: async () => { const p = await call("add_project"); if (p) { V = (await call("view")) ?? V; start(p.id); } },
  again: async () => { missing = (await call("ready")) ?? []; fresh(); },
  give: () => {
    const { k, x, repo } = view;
    start(V.projects.find((p) => p.repo === repo)?.id, `${k === "pr" ? "Review pull request" : "Take on issue"} #${x.number}: ${x.title}\n${x.url}`);
  },
  plug: openPlugins,
  back: () => { const f = listing.notes[0]; view = null; if (f) openFile(f, true); else body(); },
  stop: () => call("stop", { id: cur }),
  settle: async () => {
    const id = cur;
    if ((await call("settle", { id, on: true })) === undefined) return;
    V = (await call("view")) ?? V;
    pick(V.sessions.find((s) => !s.settled)?.id ?? null);
    toast("Settled. Writing in it brings it back.", async () => { await call("settle", { id, on: false }); V = (await call("view")) ?? V; pick(id); });
  },
  undo: () => { $("#toast").hidden = true; undo?.(); },
  now: () => log.scrollTo({ top: log.scrollHeight, behavior: "smooth" }),
  show: () => { if (wide()) { panes.toggleAttribute("data-nofiles"); label(); } else go("files"); },
  swap: () => {
    const f = () => { panes.toggleAttribute("data-swap"); label(); log.scrollTop = log.scrollHeight; };
    if (document.startViewTransition && !matchMedia("(prefers-reduced-motion:reduce)").matches) document.startViewTransition(f); else f();
  },
  mode: () => { const m = root.dataset.mode === "night" ? "day" : "night"; localStorage.setItem("mode", m); light(m); },
};
const light = (m) => { root.dataset.mode = m; $("#mode").textContent = m === "night" ? "Day" : "Night"; };

document.addEventListener("click", (e) => {
  const b = e.target.closest("button,.boat");
  if (!b) return;
  if (buttons[b.id]) return buttons[b.id]();
  const k = Object.keys(clicks).find((k) => k in b.dataset);
  if (k) clicks[k](b.dataset);
});
$("#water").addEventListener("keydown", (e) => {
  if (e.key !== "Enter" && e.key !== " ") return;
  e.preventDefault();
  pick(e.target.closest(".boat").dataset.s);
});
$("#say").addEventListener("submit", (e) => { e.preventDefault(); send(); });
box.addEventListener("input", size);
box.addEventListener("keydown", (e) => {
  // keyCode 229 is Enter while typing Chinese, Japanese or Korean: it picks a word, it doesn't send.
  if (e.key !== "Enter" || e.shiftKey || e.isComposing || e.keyCode === 229) return;
  e.preventDefault();
  if (!$("#send").disabled) send();
});
let atEnd = true;
new ResizeObserver(() => { if (atEnd) log.scrollTop = log.scrollHeight; }).observe(log);
log.addEventListener("scroll", () => {
  const left = log.scrollHeight - log.scrollTop - log.clientHeight;
  atEnd = left < 90;
  $("#now").hidden = left < 420;
  if (log.scrollTop < 80) olderMessages();
});
$("#hunt-chat").addEventListener("input", calm(async () => {
  const words = $("#hunt-chat").value.trim();
  const r = words ? await call("search", { words }) : null;
  if (words !== $("#hunt-chat").value.trim()) return;
  hits = r;
  left();
}, 150));
$("#hunt-file").addEventListener("input", calm(async () => {
  const words = $("#hunt-file").value.trim(), id = cur;
  const r = words ? await call("find_files", { id, words }) : null;
  if (id !== cur || words !== $("#hunt-file").value.trim()) return;
  found = r;
  files();
}, 150));

const tabs = $$("[role=tab]");
function tab(t) {
  for (const b of tabs) {
    const on = b === t;
    b.setAttribute("aria-selected", on);
    b.tabIndex = on ? 0 : -1;
    $("#" + b.getAttribute("aria-controls")).hidden = !on;
  }
  const k = t.id.slice(2);
  if (k === "usage") openUsage();
  else if (k !== "inbox") openList(k);
}
tabs.forEach((b, i) => {
  b.addEventListener("click", () => tab(b));
  b.addEventListener("keydown", (e) => {
    const n = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (!n) return;
    const t = tabs[(i + n + tabs.length) % tabs.length];
    tab(t);
    t.focus();
  });
});

// ---- begin

$("#scene").innerHTML = scene;
light(localStorage.getItem("mode") ?? (matchMedia("(prefers-color-scheme:dark)").matches ? "night" : "day"));
addEventListener("resize", label);
label();
try {
  V = await invoke("view");
  await listen("mazu", ({ payload: p }) => {
    if (p.type === "text") {
      live[p.session] = (live[p.session] ?? "") + p.delta;
      if (p.session === cur) streamed();
      return;
    }
    dirty.add(p.session);
    refresh();
    if (p.session === cur) refreshSlowly();
  });
  V = await invoke("view"); // anything that happened before we were listening
  missing = await invoke("ready");
  sky();
  await pick(V.sessions.find((s) => s.state === "needs")?.id ?? V.sessions.find((s) => !s.settled)?.id ?? null);
  setInterval(left, 60_000);
} catch (e) {
  $("#title").textContent = "Mazu can't start";
  $("#tail").innerHTML = `<p class="msg">${E(e)}</p>`;
  $("#say").hidden = true;
}
