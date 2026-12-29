// Lala's window. It shows what the Rust core knows and sends back what you click. It keeps no work of its own.
import { scene, boat } from "./scene.js";
import { hand, her, part } from "./wedding/crew.js";
import { mark as heart, written } from "./wedding/heart.js";
import { wanted, wed } from "./wedding/opening.js";
import { E, inline, md, diff } from "./text.js";
import { $, $$, ago, ask, big, call, calm, clock, copy, day, dayIn, did, invoke, listen, menu, put, toast, undoIt } from "./kit.js";
import { bar, boxKey, centre, cycleMode, cycleThinking, givePics, pi, pickMode, pickModel, plus, readPi, runOwn, starting, stopped, takePics, thumbs, tidy } from "./compose.js";
import { closeSetup, deskEvent, isOpen, openSetup, redraw } from "./setup.js";
import { openTerm, termEvent, termGone } from "./term.js";
import { lay, swap, swapped, wide } from "./panes.js";

const root = document.documentElement;
const panes = $(".panes"), log = $("#log"), box = $("#m");
const lamp = '<svg viewBox="0 0 18 28" aria-hidden="true"><path d="M9 0v4" stroke="var(--call)" stroke-width="1.5"/><path d="M5 5C-1 9-1 17 5 21H13C19 17 19 9 13 5Z" fill="var(--verm)"/><path d="M5 3.5h8v2H5zM5 20.5h8v2H5z" fill="var(--gold)"/><path d="M9 23v5" stroke="var(--verm)" stroke-width="1.5"/></svg>';
const dots = '<svg viewBox="0 0 16 16" aria-hidden="true"><g fill="currentColor"><circle cx="3" cy="8" r="1.4"/><circle cx="8" cy="8" r="1.4"/><circle cx="13" cy="8" r="1.4"/></g></svg>';

export let V = { projects: [], sessions: [], agents: [], settings: null };
export let cur = null; // the open session, or null on the new-session screen
export let project = null; // picked on the new-session screen
let missing = []; // programs Lala needs that aren't installed
let chat = { from: 0, items: [], marks: [] };
let listing = { notes: [], changed: [], folder: "" };
let right = "files"; // files, changes, term or gh
let view = null; // the open file {path, note}, or the open issue or pull request {k, repo, x}
let shown = null; // the open file's text and changes
let work = null; // what the session changed, for the Changes tab
let how = "";
let editing = null; // {was, now} while the open file is being changed
let older = false; // show every settled session
let hits = null; // sessions found by the search box
const live = {}, draft = {}, github = {};

export const session = (id = cur) => V.sessions.find((s) => s.id === id);
export const inProject = (id) => V.projects.find((p) => p.id === id);
const notes = () => new Set(listing.notes);
export const refreshNow = async () => { V = (await call("view")) ?? V; left(); sky(); if (cur) tail(); else fresh(); redraw(); };

/// "bash cargo test" becomes "running cargo test".
const verbs = { read: "reading", grep: "searching for", find: "looking for", ls: "looking in", bash: "running", powershell: "running", edit: "changing", write: "writing", start_ensemble: "sending an ensemble", ask_user: "asking you", write_note: "writing a note", hand_over: "handing over", verdict: "writing the verdict", propose_plan: "showing you a plan", remember: "remembering", codemode: "using its tools" };
const doing = (d) => {
  const [tool, ...rest] = d.trim().split("\n")[0].split(" ");
  return ((verbs[tool] ?? tool) + " " + rest.join(" ")).trim();
};

// ---- left

const mark = (s) => (s.settled ? `<i>${ago(s.updated)}</i>` : s.state === "needs" ? '<i class="n">needs you</i>' : s.state === "working" ? '<i class="w">working</i>' : `<i>${ago(s.updated)}</i>`);
const row = (s) => `<div class="line"><button class="row" data-s="${E(s.id)}" data-k="s ${E(s.id)}" aria-current="${s.id === cur}"><span>${E(s.title)}</span>${mark(s)}</button><button class="dots" data-sm="${E(s.id)}" data-k="sm ${E(s.id)}" aria-label="More for ${E(s.title)}" aria-haspopup="menu">${dots}</button></div>`;

function left() {
  if (hits) {
    const found = hits.map((id) => session(id)).filter(Boolean);
    put($("#inbox"), found.length ? "<h2>Found</h2>" + found.map(row).join("") : '<p class="note">Nothing matches that.</p>');
    return;
  }
  const open = V.sessions.filter((s) => !s.settled).sort((a, b) => b.pinned - a.pinned), need = open.filter((s) => s.state === "needs"), old = V.sessions.filter((s) => s.settled);
  const newest = (l) => Math.max(0, ...l.map((s) => s.updated));
  const groups = V.projects.map((p) => [p, open.filter((s) => s.project === p.id)]).sort((a, b) => newest(b[1]) - newest(a[1]));
  const few = older ? old : old.slice(0, 5);
  put($("#inbox"),
    (need.length ? "<h2>Needs you</h2>" + need.map((s) => `<button class="wait" data-s="${E(s.id)}" data-k="n ${E(s.id)}">${lamp}<b>${E(s.asks[0].q)}</b><small>${E(s.title)}</small></button>`).join("") : "") +
    (groups.length ? "<h2>Active</h2>" + groups.map(([p, l]) => `<div class="line proj"><h3>${E(p.name)}</h3><button class="dots" data-new="${E(p.id)}" data-k="np ${E(p.id)}" aria-label="New session in ${E(p.name)}" title="New session"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/></svg></button><button class="dots" data-pm="${E(p.id)}" data-k="pm ${E(p.id)}" aria-label="More for ${E(p.name)}" aria-haspopup="menu">${dots}</button></div>` + l.map(row).join("")).join("") : '<p class="note">No projects yet.</p>') +
    (old.length ? "<h2>Settled</h2>" + few.map(row).join("") : "") +
    (few.length < old.length ? `<button class="row" id="older" data-k="older"><i>Show ${old.length - few.length} older</i></button>` : ""));
}

const sessionMenu = (id, el) => {
  const s = session(id);
  menu(el, `More for ${s.title}`, [
    ...(s.settled ? [] : [{ label: s.pinned ? "Unpin" : "Pin to the top", run: () => call("pin", { id, on: !s.pinned }) }]),
    { label: "Rename", run: () => act.rename(id) },
    { label: "Carry on in a copy", run: () => act.fork(id) },
    { label: "Save as a web page", run: () => act.export(id) },
    ...(id === cur && s.context ? [{ label: "Tidy its memory", run: tidy }] : []),
    s.settled ? { label: "Bring back", run: () => act.bringBack(id) } : { label: "Settle", run: () => act.settle(id) },
    { label: "Delete", bad: true, run: () => act.remove(id) },
  ], { end: true });
};
const projectMenu = (id, el) => menu(el, `More for ${inProject(id).name}`, [
  { label: "New session", run: () => start(id) },
  { label: "Rename", run: () => act.renameProject(id) },
  { label: "Delete", bad: true, run: () => act.deleteProject(id) },
], { end: true });

/// What a delete would take with it, in words. Empty when nothing is only here.
async function only(ids) {
  const got = await call("only_here", { ids });
  if (!got) return " Lala couldn't check if there is work here that exists nowhere else. If there is, it goes too.";
  const [commits, loose] = got, n = (x, one, many) => (x ? `${x} ${x === 1 ? one : many}` : "");
  const all = [n(commits, "commit", "commits"), n(loose, "file nobody committed", "files nobody committed")].filter(Boolean).join(" and ");
  return all ? ` This work exists nowhere else and goes too: ${all}.` : "";
}

/// Everything you can do to a session or project from a menu, a command or a key.
export const act = {
  rename: async (id) => { const v = await ask({ title: "Rename this session", fields: [{ name: "title", label: "Name", value: session(id).title, need: true }], yes: "Rename" }); if (v) call("rename", { id, title: v.title }); },
  fork: async (id, at = null) => { const to = await call("fork", { id, at }); if (to) { await refreshNow(); await pick(to); } return to; },
  copyLast: () => { const m = chat.items.findLast((m) => m.who === "lala"); if (m) copy(m.text); else toast("Lala hasn't said anything yet."); },
  export: async (id) => { if (await call("export", { id })) toast("Saved the conversation."); },
  settle: async (id) => {
    if (!(await did("settle", { id, on: true }))) return;
    await refreshNow();
    if (id === cur) pick(V.sessions.find((s) => !s.settled)?.id ?? null);
    toast("Settled. Writing in it brings it back.", async () => { await call("settle", { id, on: false }); await refreshNow(); pick(id); });
  },
  bringBack: async (id) => { if (await did("settle", { id, on: false })) { await refreshNow(); pick(id); } },
  remove: async (id) => {
    const s = session(id), busy = s.state === "working" ? " Its agents are stopped first." : "";
    if (!(await ask({ title: `Delete "${s.title}"?`, text: `Its chat, its notes and its own copy of the project are gone for good.${busy}${await only([id])} Your own folder stays as it is.`, yes: "Delete", no: "Keep it", bad: true }))) return false;
    if (!(await did("delete_session", { id }))) return false;
    delete draft[id];
    if (id === cur) here(null);
    await refreshNow();
    if (!cur && !isOpen()) pick(V.sessions.find((s) => !s.settled)?.id ?? null);
    toast("Deleted.");
    return true;
  },
  renameProject: async (id) => { const v = await ask({ title: "Rename this project", text: "Only its name in Lala changes, not its folder.", fields: [{ name: "name", label: "Name", value: inProject(id).name, need: true }], yes: "Rename" }); if (v && (await did("rename_project", { id, name: v.name }))) await refreshNow(); },
  deleteProject: async (id) => {
    const p = inProject(id), ids = V.sessions.filter((s) => s.project === id).map((s) => s.id);
    const with_ = ids.length ? ` ${ids.length === 1 ? "Its session goes" : `Its ${ids.length} sessions go`} with it, for good.${await only(ids)}` : "";
    if (!(await ask({ title: `Delete ${p.name} from Lala?`, text: `The folder ${p.path} stays as it is.${with_}`, yes: "Delete", no: "Keep it", bad: true }))) return false;
    if (!(await did("delete_project", { id }))) { await refreshNow(); return false; }
    here(ids.includes(cur) ? null : cur, project === id ? null : project);
    delete pi[id];
    await refreshNow();
    if (!cur && !isOpen()) pick(V.sessions.find((s) => !s.settled)?.id ?? null);
    toast(`Deleted ${p.name}.`);
    return true;
  },
  file: (path) => openFile(path, false),
  terminal: (line) => side("term", line),
};

const count = (n) => ["No", "One", "Two", "Three", "Four", "Five", "Six"][n] ?? String(n);
function sky() {
  const need = V.sessions.filter((s) => s.state === "needs").length, out = V.agents.filter((a) => a.name !== "Lala").length;
  put($("#sum"), `${need ? `${count(need)} ${need === 1 ? "session needs" : "sessions need"} you.` : "Nothing needs you."}<span> ${out ? `${count(out)} ${out === 1 ? "agent is" : "agents are"} out.` : ""}</span>`);
  fleet();
}

/// Every ensemble member is a woman in a boat of her own. Lala itself, with the crown, stays home in the pavilion.
const slots = [2130, 2470, 1800, 1480, 1200, 920], boats = new Map(), home = [2960, 318, 0.9], lead = [2772, 301, 0.25, -1], aboard = [-10, 9, 0.36];
const berth = (slot) => [slots[slot], 302 + ((slot * 5) % 13), 1.24 - ((slot * 7) % 3) * 0.09];
function place(el, [x, y, k]) {
  el.style.setProperty("--x", x + "px");
  el.style.setProperty("--y", y + "px");
  el.style.setProperty("--k", k);
}
function fleet() {
  const here = new Set();
  for (const a of V.agents) {
    if (a.name === "Lala") continue;
    const key = a.session + "/" + a.name;
    here.add(key);
    let b = boats.get(key);
    if (!b) {
      const slot = slots.findIndex((_, i) => ![...boats.values()].some((o) => o.slot === i));
      if (slot < 0) continue; // the lake is full; the inbox still lists everyone
      const el = document.createElementNS("http://www.w3.org/2000/svg", "g");
      const look = part(a.role, [...boats.values()].map((o) => o.look));
      el.innerHTML = boat[0] + her(look, ...aboard) + boat[1] + `<text class="tag" x="4" y="50" text-anchor="middle">${E(a.name)}</text>`; // the role is in the label and beside the steps
      el.setAttribute("tabindex", "0");
      el.setAttribute("role", "button");
      el.dataset.s = a.session;
      el.classList.add("boat", "home");
      place(el, home);
      $("#water").append(el);
      el.getBoundingClientRect(); // start at the pavilion, then sail
      el.classList.remove("home");
      place(el, berth(slot));
      boats.set(key, (b = { el, slot, look }));
    }
    b.el.classList.toggle("needs", a.state === "needs");
    b.el.setAttribute("aria-label", `${a.name}${a.name === a.role ? "" : `, ${a.role}`}, on ${session(a.session)?.title ?? "a session"}${a.state === "needs" ? ", needs you" : ""}`);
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
  tie();
}
/// One length of red silk runs from the lead through everyone's hands. It is tied again when they have arrived.
let tied = "";
function tie() {
  const at = [hand(...lead), ...[...boats.values()].map(({ slot }) => { const [x, y, k] = berth(slot), [a, b] = hand(...aboard); return [x + a * k, y + b * k]; }).sort((a, b) => b[0] - a[0])].map((p) => p.map(Math.round));
  const line = at.length < 2 ? "" : "M" + at[0] + at.slice(1).map(([x, y], i) => { const [u, v] = at[i], sag = Math.min(44, 8 + (u - x) * 0.07); return `C${[u + (x - u) * 0.3, v + sag, u + (x - u) * 0.7, y + sag, x, y].map(Math.round)}`; }).join("");
  if (line === tied) return;
  tied = line;
  const silk = $("#ribbon");
  silk.classList.remove("on");
  if (line) setTimeout(() => { if (tied === line) { silk.setAttribute("d", line); silk.classList.add("on"); } }, 3200);
}

// ---- middle

function message(m, before, i) {
  const line = !before || day(before.at) !== day(m.at) ? `<p class="day">${day(m.at)}</p>` : "";
  if (m.who === "note") return `${line}<p class="aside">${inline(m.text, notes())}</p>`;
  if (m.who === "run") return `${line}<pre class="ran">${E(m.text)}</pre>`;
  const say = `<div class="does">${m.text ? `<button class="link" data-copy="${i}">Copy</button>` : ""}${m.who === "you" && chat.marks.includes(i) ? `<button class="link" data-back="${i}">Go back to here</button>` : ""}</div>`;
  if (m.who === "you") return `${line}<div class="msg me${m.text.startsWith("!") ? " cmd" : ""}"><b>You</b>${E(m.text)}${(m.pictures ?? []).map((p) => `<button class="pic" data-pic="${E(p)}" aria-label="Open the picture"></button>`).join("")}${say}</div>`;
  return `${line}<div class="msg"><b>Lala</b><div class="md">${md(m.text, notes())}</div>${say}</div>`;
}
/// Pictures in the chat are read when they are first drawn.
async function drawPics() {
  const id = cur;
  for (const b of $$("#old .pic:empty")) {
    const r = await invoke("read_file", { id, note: true, path: b.dataset.pic }).catch(() => null);
    if (id !== cur || !r?.image) continue;
    b.replaceChildren(Object.assign(document.createElement("img"), { src: r.image, alt: "" }));
    keep(() => {});
  }
}

/// A rule of the allowed list in a few words.
export const allowed = (r) => (r.kind === "folder" ? (r.text === "." ? "changes to this project's files" : `changes in ${r.text}`) : r.text.replace(/ \*$/, " …"));
/// Change the chat without losing your place: stay at the end if you were there.
function keep(f) {
  const end = log.scrollHeight - log.scrollTop - log.clientHeight < 90;
  f();
  if (end) log.scrollTop = log.scrollHeight;
}
const drawChat = () => { $("#old").innerHTML = chat.items.map((m, i) => message(m, chat.items[i - 1], chat.from + i)).join(""); drawPics(); };

// Numbered plan notes opt a session into a small index beside the current question.
// Links name files, never verdicts. The core owns the run state and all answers.
function trail() {
  const paths = listing.notes;
  if (!paths.includes("plan-1.md")) return "";
  const link = (path, label) => paths.includes(path) ? `<button class="link" data-f="${E(path)}" data-k="trail ${E(path)}">${E(label)}</button>` : "";
  const versions = paths.filter((p) => /^plan-[1-9]\d*\.md$/.test(p)).sort((a, b) => a.localeCompare(b, "en", { numeric: true }));
  const plans = versions.length <= 3 ? versions : [versions[0], ...versions.slice(-2)];
  const checks = paths.flatMap((path) => {
    const m = /^evidence\/(?:(.+)-(\d+)-)?round-(\d+)\.md$/.exec(path);
    return m ? [{ path, run: Number(m[2] ?? 1), round: Number(m[3]) }] : [];
  }).sort((a, b) => a.run - b.run || a.round - b.round);
  const recent = checks.slice(-2).map(({ path, run, round }) => link(path, `Run ${run}, round ${round}`));
  return `<section class="trail" aria-label="Session record">
    <div>${link("goal.md", "Goal")}${plans.map((p) => link(p, "Plan " + p.slice(5, -3))).join("")}${link("decisions.md", "Decisions")}${link("connections.md", "Connections")}</div>
    ${recent.length ? `<div>Evidence ${recent.join("")}</div>` : ""}
  </section>`;
}

function tail() {
  if (!cur) return;
  const s = session();
  if (!s) return;
  const text = (live[cur] ?? "").trim(), e = s.ensemble, crew = V.agents.filter((a) => a.session === cur && a.name !== "Lala");
  const busy = crew.find((a) => a.state === "working"), lead = V.agents.find((a) => a.session === cur && a.name === "Lala");
  let html = text ? `<div class="msg"><b>Lala</b><div class="md">${md(text, notes())}</div></div>` : "";
  if (e && crew.length) {
    html += `<section class="ens"><header><h3>${E(e.name)}</h3><span>${E(e.line)}</span></header><ol class="loop">${e.steps.map((t, i) => `<li class="${i < e.at ? "was" : i === e.at ? "now" : ""}"${i === e.at ? ' aria-current="step"' : ""}>${E(t)}${crew[i] && crew[i].name !== crew[i].role ? `<small>${E(crew[i].name)}</small>` : ""}</li>`).join("")}</ol><span>${busy ? `${E(busy.name)} is ${E(doing(busy.doing))}` : s.asks.length ? "Waiting for you" : ""}</span></section>`;
  }
  html += trail();
  for (const l of s.lines) html += `<p class="aside plug-line">${E(l)}</p>`;
  for (const a of s.asks) {
    const why = a.kind === "gate" ? `<pre${a.why.split("\n").length > 12 ? ' tabindex="0"' : ""}>${E(a.why)}</pre>${a.note ? `<p>${E(a.note)}</p>` : ""}` : a.why ? `<p>${inline(a.why, notes())}</p>` : "", id = E(a.id);
    const no = `<button class="btn quiet" data-no="${id}" data-k="x ${id}">${E(a.no)}</button>`;
    const how = a.options?.length ? a.options.map((o, i) => `<button class="btn ${i ? "quiet" : "go"}" data-yes="${id}" data-text="${E(o)}" data-k="o${i} ${id}">${E(o)}</button>`).join("") + no
      : (a.field !== undefined ? `<textarea class="field" id="field-${id}" data-k="t ${id}" rows="2" aria-label="${E(a.q)}">${E(a.field)}</textarea>` : "") + `<button class="btn go" data-yes="${id}" data-k="y ${id}">${E(a.yes)}</button>${a.always ? `<button class="btn quiet always" data-always="${id}" data-k="a ${id}" title="${E(a.always.text)}">Always allow <code>${E(allowed(a.always))}</code></button>` : ""}${no}`;
    html += `<section class="ask"><h3>${E(a.q)}</h3>${why}<div>${how}${a.file ? `<button class="link" data-f="${E(a.file)}">${a.kind === "plan" ? "Read the plan" : "See evidence"}</button>` : ""}</div></section>`;
  }
  // Don't draw over a field someone is typing in.
  if (!document.activeElement?.matches?.("#tail .field") || !html.includes(document.activeElement.id)) keep(() => put($("#tail"), html));
  $("#title").textContent = s.title;
  $("#line").textContent = inProject(s.project)?.name + (lead ? `, Lala is ${doing(lead.doing || "thinking")}` : s.settled ? ", settled" : "");
  $("#stop").hidden = !V.agents.some((a) => a.session === cur && a.state === "working") && s.state !== "working";
  $("#settle").hidden = s.settled || s.state !== "";
  $("#more").hidden = false;
  bar();
}

/// Without a model nothing works either, but only Pi knows if there is one.
const needs = () => (missing.length || pi[project ?? ""]?.models.length !== 0 ? missing : [{ title: "A model is missing", why: "Pi is ready. Now it needs a model to think with: a plan you already pay for, an API key, or a model on your own computer.", go: "Choose one in Setup" }]);

/// Read Pi, and show what that says about it. A Pi that doesn't start needs the same help as none.
async function reread(anew) {
  await readPi(undefined, anew);
  missing = (await call("ready", { stopped })) ?? [];
  if (!cur) fresh();
}

/// The new-session screen.
function fresh() {
  project = inProject(project)?.id ?? V.sessions[0]?.project ?? V.projects[0]?.id ?? null;
  $("#title").textContent = "New session";
  $("#line").textContent = "";
  for (const id of ["#stop", "#settle", "#more"]) $(id).hidden = true;
  $("#old").innerHTML = "";
  const lacks = needs();
  put($("#tail"), `<section class="fresh">${lacks.length ? `<div class="ask">${lacks.map((m) => `<h3>${E(m.title)}</h3><p>${E(m.why)}</p>${m.how ? `<p>${inline(m.how)}</p>` : ""}${m.line ? `<pre>${E(m.line)}</pre>` : ""}${m.then ? `<p>${inline(m.then)}</p>` : ""}`).join("")}<div>${lacks[0].go ? `<button class="btn go" id="sign-in">${E(lacks[0].go)}</button>` : '<button class="btn quiet" id="again">Look again</button>'}</div></div>` : ""}<h2>${V.projects.length ? "Which project?" : "Start with a project"}</h2>${V.projects.length ? `<div class="pick">${V.projects.map((p) => `<button data-p="${E(p.id)}" data-k="p ${E(p.id)}" aria-pressed="${p.id === project}" title="${E(p.path)}">${E(p.name)}</button>`).join("")}</div>` : '<p class="note">A project is a folder on this computer. Lala reads it, and sends small teams to do the work.</p>'}<button class="${V.projects.length ? "link" : "btn go"}" id="add">Add a project</button></section>`);
  bar();
}

async function newMessages() {
  if (!cur) return; // its session was deleted while this waited
  const id = cur, page = await call("chat", { id });
  if (!page || id !== cur) return;
  const { from, items, marks } = page, known = chat.from + chat.items.length, more = marks.length !== chat.marks.length;
  chat.marks = marks;
  if (from > known) {
    chat = { from, items, marks };
    keep(drawChat);
    return;
  }
  const add = items.slice(known - from);
  if (!add.length) { if (more) keep(drawChat); return; }
  for (const m of add) {
    if (m.who !== "lala") continue;
    // The finished message replaces the text that was streaming in. Keep anything that came after it.
    const text = (live[id] ?? "").trimStart(), said = m.text.trim();
    live[id] = text.startsWith(said) ? text.slice(said.length) : "";
  }
  keep(() => {
    let before = chat.items.at(-1), html = "";
    add.forEach((m, i) => { html += message(m, before, known + i); before = m; });
    chat.items.push(...add);
    $("#old").insertAdjacentHTML("beforeend", html);
  });
  drawPics();
}

let paging = false;
async function olderMessages() {
  if (paging || !cur || !chat.from) return;
  paging = true;
  const id = cur, page = await call("chat", { id, before: chat.from });
  if (page && id === cur) {
    const h = log.scrollHeight, y = log.scrollTop;
    chat = { from: page.from, items: [...page.items, ...chat.items], marks: page.marks };
    drawChat();
    log.scrollTop = y + log.scrollHeight - h;
  }
  paging = false;
}

// ---- right

const fileRow = (path, note) => `<button class="row" data-f="${E(path)}" data-note="${note ? 1 : ""}" data-k="f ${note} ${E(path)}" title="${E(path)}" aria-current="${right === "files" && view?.path === path && view.note === note}"><span>${E(path)}</span></button>`;

let found = null;
function files() {
  put($("#files"), found
    ? found.length ? found.map((p) => fileRow(p, false)).join("") : '<p class="note">No file has that name.</p>'
    : (listing.notes.length ? "<h2>Notes</h2>" + listing.notes.map((p) => fileRow(p, true)).join("") : "") + (listing.changed.length ? "<h2>Changed</h2>" + listing.changed.map((p) => fileRow(p, false)).join("") : ""));
}

/// The right side shows one of these at a time.
export function side(which, line) {
  if (isOpen()) closeSetup();
  right = which;
  for (const b of rtabs) { const on = b.dataset.side === which; b.setAttribute("aria-selected", on); b.tabIndex = on || (which === "gh" && b === rtabs[0]) ? 0 : -1; }
  $("#files").hidden = $(".hunt").hidden = which !== "files" || !cur;
  $("#body").hidden = which === "term";
  $("#term").hidden = which !== "term";
  see();
  if (which === "term") {
    const to = cur ?? project;
    if (to) return openTerm(to, line);
    side("files");
    return toast("Add a project first.");
  }
  if (which === "files" && view?.k) view = null;
  if (which === "files" && !view && cur && listing.notes.length) return openFile(listing.notes[0], true, false);
  if (which === "changes") readWork();
  body();
}

function sheet(name, tabs, html, more = "") {
  put($("#body"), `<div class="sheet"><div class="top"><span title="${E(name)}">${E(name)}</span><div>${tabs.map((t) => `<button data-how="${t}" data-k="h ${t}" aria-pressed="${t === how}">${t}</button>`).join("")}${more}</div></div><div class="doc">${html}</div></div>`);
}

function body() {
  if (right === "term") return;
  if (right === "changes") return changes();
  files();
  if (!view) return put($("#body"), `<p class="note" id="empty">${cur ? "Notes, evidence and changed files show up here." : "Files show up here once a session starts."}</p>`);
  if (!view.k) {
    if (!shown) return;
    if (shown.image) return sheet(view.path, [], '<img id="big" alt="">'), void ($("#big").src = shown.image);
    if (editing && $("#editor")) return; // a new box would put the cursor at the top
    if (editing) return sheet(view.path, [], `<textarea class="edit" id="editor" data-k="editor" spellcheck="false" aria-label="${E(view.path)}">${E(editing.now)}</textarea><div class="act"><button class="btn go" id="keep">Save</button><button class="btn quiet" id="unedit">Cancel</button></div>`);
    const tabs = [...(view.path.endsWith(".md") ? ["Preview"] : []), ...(shown.note ? [] : ["Text"]), ...(shown.diff ? ["Changes"] : [])];
    if (!tabs.includes(how)) how = tabs[0] === "Text" && shown.diff ? "Changes" : tabs[0] ?? "";
    if (tabs.length === 1 && how !== "Changes") tabs.length = 0;
    const html = how === "Changes" ? diff(shown.diff) : shown.note ? `<p class="meta">${E(shown.note)}</p>` : how === "Preview" ? `<div class="md">${md(shown.text, view.note ? notes() : new Set())}</div>` : `<pre>${E(shown.text)}</pre>`;
    return sheet(view.path, tabs, html, shown.note ? "" : '<button id="edit-it" data-k="edit-it">Edit</button>');
  }
  const { x, repo, k } = view;
  const state = k === "pr" ? `<p class="meta">${x.isDraft ? "Draft, " : ""}<span class="${x.checks === "checks failed" ? "bad" : ""}">${E(x.checks)}</span>${x.conflict ? ", conflicts with its base branch" : ""}</p>` : "";
  sheet(`${repo} #${x.number}`, [], `<h1>${E(x.title)}</h1>${state}<div class="md">${x.body?.trim() ? md(x.body, new Set()) : '<p class="meta">Nothing written.</p>'}</div><div class="act"><button class="btn go" id="give">${k === "pr" ? "Ask Lala to review" : "Give to Lala"}</button><button class="btn quiet" data-url="${E(x.url)}">Open on GitHub</button></div>`);
}

/// Ask before typed words are lost.
const mayLeave = async () => !editing || editing.now === editing.was || !!(await ask({ title: "Leave without saving?", text: `Your changes to ${view.path} aren't saved.`, yes: "Leave", no: "Stay", bad: true }));

async function openFile(path, note, move = true) {
  if (!(await mayLeave())) return;
  editing = null;
  view = { path, note };
  shown = null;
  if (right !== "files" || move) side("files");
  const want = view, id = cur, r = await call("read_file", { id, note, path });
  if (view !== want || id !== cur) return;
  shown = r ?? { text: "", note: "Lala couldn't open this file.", diff: null };
  body();
  if (move) $("#body").scrollTop = 0;
}

/// Read the lists again while agents work, and the open file with them.
async function refreshFiles() {
  const id = cur, l = id && (await call("list_files", { id }));
  if (!l || id !== cur) return;
  listing = l;
  tail();
  $("#n-changed").textContent = l.changed.length || "";
  if (right === "changes") return readWork();
  if (right !== "files") return;
  if (!view && l.notes.length) return openFile(l.notes[0], true, false);
  if (view && !view.k && !editing) {
    const want = view, r = await invoke("read_file", { id, note: view.note, path: view.path }).catch(() => null);
    if (r && view === want && id === cur && !editing) shown = r;
  }
  body();
}

// What the session changed, and what you can do with it.
async function readWork() {
  const id = cur, w = id ? await call("changes", { id }) : null;
  if (id !== cur || w === undefined) return;
  work = w;
  if (right === "changes") changes();
}
function changes() {
  if (!work) return put($("#body"), `<p class="note" id="empty">${cur ? (inProject(session()?.project)?.git ? "Nothing has changed yet. Agents work in a copy of the project, and what they change shows up here." : inProject(session()?.project)?.unborn ? "This folder has no commit yet, so Lala can't show what changed. After a first commit, each session gets its own copy." : "This folder isn't in git, so Lala can't show what changed.") : "Pick a session to see what it changed."}</p>`);
  const w = work, parts = w.diff.split(/^(?=diff --git )/m).filter(Boolean), of = (p) => parts.find((t) => t.includes(`\n+++ b/${p}`) || t.includes(`\n--- a/${p}`)) ?? "";
  const many = (n, one, more) => `${n} ${n === 1 ? one : more}`;
  const state = [w.loose ? `${many(w.loose, "file", "files")} not committed` : "", w.ahead ? `${many(w.ahead, "commit", "commits")} not in ${w.into || "your branch"} yet` : "", w.pushed ? "pushed" : ""].filter(Boolean).join(", ") || "Nothing left to do";
  put($("#body"), `<div class="work"><p class="meta">${E(state[0].toUpperCase() + state.slice(1))}. <span title="${E(w.branch)}">Branch ${E(w.branch)}</span></p>
    <div class="act">${w.loose ? '<button class="btn go" data-git="commit" data-k="g-commit">Commit</button>' : ""}${w.ahead && w.into && !w.loose ? `<button class="btn go" data-git="merge" data-k="g-merge">Bring into ${E(w.into)}</button>` : ""}${w.remote && w.ahead && !w.pushed && !w.loose ? '<button class="btn quiet" data-git="push" data-k="g-push">Push</button>' : ""}${w.remote && w.ahead && !w.loose ? '<button class="btn quiet" data-git="pr" data-k="g-pr">Open a pull request</button>' : ""}</div>
    ${w.files.map((f) => `<details data-k="d ${E(f.path)}"${w.files.length < 5 ? " open" : ""}><summary><span>${E(f.path)}</span><i><b class="good">+${f.added}</b> <b class="bad">−${f.removed}</b></i></summary>${of(f.path) ? diff(of(f.path)) : '<p class="meta">There is no text to show.</p>'}<p class="after"><button class="link" data-f="${E(f.path)}" data-note="">Open</button><button class="link danger" data-undo="${E(f.path)}">Undo these changes</button></p></details>`).join("")}</div>`);
}
async function gitDo(what) {
  const s = session(), w = work;
  const sharing = what === "push" || what === "pr";
  const share = sharing ? await call("prepare_share", { id: s.id, pr: what === "pr" }) : null;
  const cancel = () => share && call("git", { id: s.id, what: "cancel", text: "", ticket: share.ticket });
  if (sharing && (!share || session()?.id !== s.id)) return cancel();
  const v = await ask({
    commit: { title: "Commit the changes", text: `They are saved on ${w.branch}. Nothing leaves this computer.`, fields: [{ name: "text", label: "What changed", value: s.title, need: true }], yes: "Commit" },
    merge: { title: `Bring this work into ${w.into}?`, text: `The commits go into ${w.into} in your own folder. Nothing is pushed.`, yes: `Bring into ${w.into}` },
    push: { title: "Push this branch?", text: `${share?.warning}${share?.branch} goes to origin, the project's remote, where others may see it.`, yes: share?.warning ? "Push this history" : "Push", bad: !!share?.warning },
    pr: { title: "Open a pull request", text: `${share?.warning}This pushes ${share?.branch} to origin and opens the pull request on GitHub, under your name.`, bad: !!share?.warning, fields: [{ name: "text", label: "Title", value: s.title, need: true }], yes: share?.warning ? "Push and open" : "Open it" },
  }[what]);
  if (!v) return cancel();
  const r = await call("git", { id: s.id, what, text: v.text ?? "", ticket: share?.ticket });
  if (r === undefined) return;
  toast({ commit: "Saved.", merge: `The work is in ${w.into} now.`, push: "Pushed.", pr: "Opened the pull request." }[what]);
  readWork();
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

/// Two things only: how much of each plan is used, and what API keys cost.
async function openUsage(fresh = false) {
  const el = $("#p-usage");
  if (!el.textContent) put(el, '<p class="note">Asking your plans.</p>');
  const u = await call("usage", { fresh });
  if (!u) return;
  const when = (m) => (m.when ? `starts again ${m.when}` : m.resets ? `starts again ${dayIn(m.resets)}, ${clock(m.resets)}` : "");
  const plan = (p) => `<section class="plan"><h3>${E(p.name)}${p.tier ? ` <small>${E(p.tier)}</small>` : ""}</h3>${p.meters.map((m) => { const n = Math.round(m.used), id = E(`${p.key}-${m.name}`.replace(/\W+/g, "-")); return `<div class="meter${n >= 85 ? " bad" : ""}"><label for="${id}">${E(m.name)}</label><b>${n}% used</b><progress id="${id}" max="100" value="${Math.min(100, n)}"></progress><small>${E(when(m))}</small></div>`; }).join("")}${p.extra ? `<p class="meta">$${p.extra.toFixed(2)} on top of the plan.</p>` : ""}${p.meters.length || p.problem ? "" : `<p class="meta">This plan has no meter Lala can read. Lala used ${big(p.tokens ?? 0)} tokens of it in 30 days.</p>`}${p.problem ? `<p class="meta">${E(p.problem)}${p.meters.length ? ` This is from ${ago(p.at)}${ago(p.at) === "now" ? "" : " ago"}.` : ""}</p>` : ""}</section>`;
  const names = Object.fromEntries((Object.values(pi)[0]?.providers ?? []).map((p) => [p.id, p.name]));
  put(el, `<h2>Plans</h2>${u.plans.length ? u.plans.map(plan).join("") : '<p class="note">No plan found. Sign in to Claude Code, Codex, Grok or OpenCode on this computer and its limits show up here.</p>'}<h2>API keys, last 30 days</h2>${u.keys.length ? u.keys.map((k) => `<div class="row"><span>${E(names[k.provider] ?? k.provider)}</span><i>$${k.cost.toFixed(2)}</i></div>`).join("") + (u.keys.length > 1 ? `<div class="row sum"><span>Together</span><i>$${u.total.toFixed(2)}</i></div>` : "") : '<p class="note">Lala spent nothing on API keys.</p>'}<p class="note"><button class="link" id="usage-again" data-k="usage-again">Read again</button></p>`);
}

// ---- moving around

function go(pane) {
  panes.dataset.pane = pane;
  lay();
  for (const b of $$(".mob button")) b.setAttribute("aria-pressed", b.dataset.go === pane);
  if (pane === "chat") log.scrollTop = cur ? log.scrollHeight : 0;
}
function see() {
  if (wide()) { delete panes.dataset.nofiles; label(); } else go("files");
}
function label() {
  $("#show").textContent = wide() && !("nofiles" in panes.dataset) ? "Hide files" : "Files";
  $("#swap").textContent = swapped() ? "Swap back" : "Swap with chat";
  lay();
  box.placeholder = innerWidth < 640 ? "Tell Lala what you want" : "Tell Lala what you want. Type / for commands, @ for files";
}

export async function pick(id) {
  if (!(await mayLeave())) return;
  if (isOpen()) closeSetup();
  draft[cur ?? ""] = box.value;
  box.value = draft[id ?? ""] ?? "";
  here(id);
  size();
  thumbs();
  view = shown = found = editing = work = null;
  how = $("#hunt-file").value = $("#n-changed").textContent = "";
  chat = { from: 0, items: [], marks: [] };
  listing = { notes: [], changed: [], folder: "" };
  if (right !== "changes") right = "files";
  termGone();
  side(right);
  if (!wide()) go("chat");
  left();
  if (!id) {
    fresh();
    body();
    go("chat");
    reread();
    return box.focus();
  }
  const [page, l] = await Promise.all([call("chat", { id }), call("list_files", { id })]);
  if (cur !== id) return;
  if (page) chat = page;
  if (l) { listing = l; $("#n-changed").textContent = l.changed.length || ""; }
  drawChat();
  tail();
  go("chat");
  newMessages(); // anything said while this was loading
  readPi();
  const first = session()?.asks.find((a) => a.file)?.file ?? listing.notes[0];
  if (first && right === "files") await openFile(first, true, false);
  else body();
}

/// The session and project the person is at. Every change goes through here, so it is also where the page goes on if it has to load again.
function here(id, p = project) {
  cur = id;
  project = p;
  keepPlace();
}
/// WebKit keeps this in memory until Lala closes.
function keepPlace() {
  try { sessionStorage.setItem("place", JSON.stringify({ cur, project, draft: { ...draft, [cur ?? ""]: box.value } })); } catch { /* too long to keep */ }
}
const size = () => {
  keepPlace();
  if (CSS.supports("field-sizing", "content")) return;
  box.style.height = "auto";
  box.style.height = box.scrollHeight + "px";
};

async function send() {
  const text = box.value.trim(), id = cur;
  if (text === "/" || runOwn(text)) { box.value = ""; return size(); }
  const pictures = takePics();
  if (!text && !pictures.length) return;
  if (!id && !project) { givePics(pictures); return toast("Add a project first, so Lala knows where to work."); }
  if (!id && text.startsWith("!")) { givePics(pictures); return side("term", text.slice(1).trim()); }
  box.value = draft[id ?? ""] = "";
  size();
  $("#send").disabled = true;
  const line = text.startsWith("!") && text.slice(1).trim();
  const done = line ? (call("run", { id, line }), true) : id ? await did("say", { id, text, pictures }) : await call("new_session", { project, text: text || "Look at this picture", start: { ...starting(), pictures } });
  $("#send").disabled = false;
  if (!done) { if (cur === id && !box.value) { box.value = text; size(); } return givePics(pictures); }
  if (id) return void (log.scrollTop = log.scrollHeight);
  V = (await call("view")) ?? V;
  here(null);
  pick(done);
}

export const start = (id, text) => {
  here(cur, id || project);
  pick(null).then(() => { if (text) { box.value = text; size(); } });
};
export async function addProject() {
  const p = await call("add_project");
  if (p) { here(cur, p.id); await refreshNow(); }
  return p;
}

const dirty = new Set();
const refresh = calm(async () => {
  const mine = dirty.delete(cur);
  dirty.clear();
  V = (await call("view")) ?? V;
  if (mine) await newMessages();
  left();
  sky();
  if (cur && !session()) here(null); // deleted from somewhere else
  if (cur) tail(); else fresh();
  redraw();
}, 80);
const refreshSlowly = calm(refreshFiles, 900);
const streamed = calm(tail, 60);

const clicks = {
  sm: (d, el) => sessionMenu(d.sm, el),
  pm: (d, el) => projectMenu(d.pm, el),
  s: (d) => pick(d.s),
  new: (d) => start(d.new),
  p: (d) => { here(null, d.p); fresh(); reread(); if (right === "term") side("term"); box.focus(); },
  f: (d) => openFile(d.f, d.note === undefined || d.note === "1"),
  pic: (d) => openFile(d.pic, true),
  yes: (d) => call("answer", { id: cur, ask: d.yes, yes: true, text: d.text ?? document.getElementById("field-" + d.yes)?.value ?? null }),
  always: (d) => call("always", { id: cur, ask: d.always }),
  no: (d) => call("answer", { id: cur, ask: d.no, yes: false, text: null }),
  copy: (d) => copy(chat.items[d.copy - chat.from].text),
  back: async (d) => {
    const m = chat.items[d.back - chat.from], old = cur;
    if (!(await ask({ title: "Go back to here?", text: "You get a new session that ends just before this message, with the files as they were then. This one is settled and stays as it is.", yes: "Go back" }))) return;
    if (!(await act.fork(old, +d.back))) return;
    box.value = m.text;
    size();
    call("settle", { id: old, on: true });
  },
  undo: async (d) => { if ((await ask({ title: `Undo the changes to ${d.undo}?`, text: "The file goes back to how it was when this session began.", yes: "Undo them", no: "Keep them", bad: true })) && (await did("git", { id: cur, what: "discard", text: d.undo }))) readWork(); },
  git: (d) => gitDo(d.git),
  how: (d) => { how = d.how; body(); },
  side: (d) => side(d.side),
  go: (d) => go(d.go),
  again: (d) => openList(d.again, true),
  url: (d) => call("open_link", { url: d.url }),
  gh: async (d) => {
    if (!(await mayLeave())) return;
    editing = null;
    const [k, i, j] = d.gh.split(" "), r = github[k][i];
    view = { k, repo: r.repo, x: r.items[j] };
    side("gh");
    $("#body").scrollTop = 0;
  },
};
const buttons = {
  older: () => { older = true; left(); },
  add: async () => { const p = await addProject(); if (p) start(p.id); },
  again: async () => { missing = (await call("ready")) ?? []; fresh(); await reread(true); },
  "sign-in": () => openSetup("models"),
  give: () => {
    const { k, x, repo } = view;
    start(V.projects.find((p) => p.repo === repo)?.id, `${k === "pr" ? "Review pull request" : "Take on issue"} #${x.number}: ${x.title}\n${x.url}`);
  },
  plus,
  why: () => openSetup("why"),
  "b-mode": pickMode,
  "b-model": pickModel,
  "b-full": tidy,
  "usage-again": () => openUsage(true),
  "edit-it": () => { editing = { was: shown.text, now: shown.text }; body(); $("#editor").focus(); },
  unedit: () => { editing = null; body(); },
  keep: async () => {
    if (!(await did("save_file", { id: cur, note: view.note, path: view.path, was: editing.was, text: editing.now }))) return;
    editing = null;
    toast("Saved.");
    openFile(view.path, view.note, false);
  },
  "open-setup": () => (isOpen() ? closeSetup() : openSetup()),
  more: (el) => sessionMenu(cur, el),
  stop: () => call("stop", { id: cur }),
  settle: () => act.settle(cur),
  undo: undoIt,
  now: () => log.scrollTo({ top: log.scrollHeight, behavior: "smooth" }),
  show: () => { if (wide()) { panes.toggleAttribute("data-nofiles"); label(); } else go("files"); },
  swap,
  mode: () => { light(root.dataset.mode === "night" ? "day" : "night"); redraw(); },
};
const dark = matchMedia("(prefers-color-scheme:dark)");
export const look = () => localStorage.getItem("mode") ?? "";
/// "day", "night", or "" to follow the computer.
export function light(m) {
  if (m) localStorage.setItem("mode", m); else localStorage.removeItem("mode");
  const now = m || (dark.matches ? "night" : "day");
  root.dataset.mode = now;
  $("#mode").textContent = now === "night" ? "Day" : "Night";
}
dark.addEventListener("change", () => light(look()));

// ---- keys

function step(n) {
  const l = V.sessions.filter((s) => !s.settled), i = l.findIndex((s) => s.id === cur);
  if (l.length) pick(l[(i + n + l.length) % l.length].id);
}
const keys = {
  k: centre, l: () => { if (isOpen()) closeSetup(); pickModel(); }, n: () => start(null), ",": () => (isOpen() ? closeSetup() : openSetup()), b: () => buttons.show(),
  e: () => { const s = session(); if (s && !s.settled) act.settle(cur); }, "`": () => (right === "term" && !isOpen() ? (side("files"), box.focus()) : side("term")),
};
// By place on the keyboard: on a Mac, Option changes the letter.
const alts = { ArrowUp: () => step(-1), ArrowDown: () => step(1), KeyT: cycleThinking, KeyM: cycleMode, Digit1: () => side("files"), Digit2: () => side("changes"), Digit3: () => side("term") };
addEventListener("keydown", (e) => {
  if (e.defaultPrevented || document.querySelector("dialog[open]")) return;
  const ctrl = e.ctrlKey || e.metaKey;
  // In the terminal, Ctrl and a letter belong to the shell.
  const shell = document.activeElement?.id === "term-keys" && !e.metaKey;
  const f = ctrl && !e.altKey && !e.shiftKey ? keys[e.key.toLowerCase()] : e.altKey && !ctrl ? alts[e.code] : null;
  if (!f || (shell && e.key !== "`")) return;
  e.preventDefault();
  f();
});

document.addEventListener("click", (e) => {
  const b = e.target.closest("button,.boat");
  if (!b || b.closest("#setup,#pop,dialog")) return;
  if (buttons[b.id]) return buttons[b.id](b);
  const k = Object.keys(clicks).find((k) => k in b.dataset);
  if (k) clicks[k](b.dataset, b);
});
$("#inbox").addEventListener("contextmenu", (e) => {
  const d = e.target.closest(".line")?.querySelector("[data-sm],[data-pm]");
  if (!d) return;
  e.preventDefault();
  d.click();
});
$("#body").addEventListener("input", (e) => { if (e.target.id === "editor") editing.now = e.target.value; });
$("#water").addEventListener("keydown", (e) => {
  if (e.key !== "Enter" && e.key !== " ") return;
  e.preventDefault();
  pick(e.target.closest(".boat").dataset.s);
});
$("#say").addEventListener("submit", (e) => { e.preventDefault(); send(); });
box.addEventListener("input", size);
box.addEventListener("keydown", (e) => {
  if (boxKey(e)) return;
  // keyCode 229 is Enter while typing Chinese, Japanese or Korean: it picks a word, it doesn't send.
  if (e.key !== "Enter" || e.shiftKey || e.isComposing || e.keyCode === 229) return;
  e.preventDefault();
  if (!$("#send").disabled) send();
});
let atEnd = true;
new ResizeObserver(() => { if (atEnd && cur) log.scrollTop = log.scrollHeight; }).observe(log);
log.addEventListener("scroll", () => {
  if (!log.clientHeight) return; // hidden behind Setup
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

const tabs = $$(".left [role=tab]"), rtabs = $$(".right [role=tab]");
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
for (const [l, f] of [[tabs, tab], [rtabs, (b) => side(b.dataset.side)]]) {
  l.forEach((b, i) => {
    if (l === tabs) b.addEventListener("click", () => { if (isOpen()) closeSetup(); if (!wide()) go(innerWidth < 640 ? "inbox" : panes.dataset.pane); tab(b); });
    b.addEventListener("keydown", (e) => {
      const n = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
      if (!n) return;
      const t = l[(i + n + l.length) % l.length];
      f(t);
      t.focus();
    });
  });
}

// ---- begin

$("#scene").innerHTML = scene;
$("#why").innerHTML = heart;
$(".wm").insertAdjacentHTML("beforeend", written);
$("#water").innerHTML = her(0, ...lead) + '<path id="ribbon"/>';
light(look());
// The page's process ended and Lala loaded the page again: go on from where it was.
const back = location.hash === "#back" ? JSON.parse(sessionStorage.getItem("place")) ?? {} : null;
if (back) history.replaceState(null, "", "/");
else if (wanted()) wed();
document.body.classList.remove("wait");
addEventListener("resize", label);
addEventListener("panes", label);
label();
try {
  V = await invoke("view");
  await listen("lala", ({ payload: p }) => {
    if (p.type === "term") return termEvent(p.id);
    if (p.type === "desk") return deskEvent(p);
    if (p.type === "notice") return;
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
  if (back) {
    Object.assign(draft, back.draft);
    project = back.project ?? null;
    box.value = draft[""] ?? "";
    toast("The window stopped, so Lala loaded it again. Agents kept working.");
  }
  await pick(back && (back.cur === null || session(back.cur)) ? back.cur : V.sessions.find((s) => s.state === "needs")?.id ?? V.sessions.find((s) => !s.settled)?.id ?? null);
  if (window.timing) requestAnimationFrame(() => requestAnimationFrame(() => invoke("usable"))); // dev/measure.mjs
  setInterval(left, 60_000);
  addEventListener("focus", refresh); // a first commit made elsewhere changes where agents work
} catch (e) {
  $("#title").textContent = "Lala can't start";
  $("#tail").innerHTML = `<p class="msg">${E(e)}</p>`;
  $("#say").hidden = true;
}
