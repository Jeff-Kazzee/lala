// Small tools the whole window shares: calling the Rust core, menus, questions and toasts.
import { E } from "./text.js";
export const { invoke } = window.__TAURI__.core;
export const { listen } = window.__TAURI__.event;

export const $ = (s) => document.querySelector(s);
export const $$ = (s) => [...document.querySelectorAll(s)];

/// Ask the core for something. A problem shows as a toast and comes back as undefined.
export async function call(cmd, args) {
  try {
    return await invoke(cmd, args);
  } catch (e) {
    toast(String(e));
  }
}

/// Like call, for things that answer nothing: true when it worked.
export const did = async (cmd, args) => (await call(cmd, args)) !== undefined;

/// Replace what an element shows, but only when it changed, and keep the keyboard where it was.
const last = new WeakMap();
export function put(el, html) {
  if (last.get(el) === html) return;
  const at = el.contains(document.activeElement) ? document.activeElement.dataset.k : null;
  el.innerHTML = html;
  last.set(el, html);
  if (at) [...el.querySelectorAll("[data-k]")].find((b) => b.dataset.k === at)?.focus({ preventScroll: true });
}

/// Run f soon, and at most once every ms.
export function calm(f, ms) {
  let timer = null, again = false;
  return function go() {
    if (timer) return void (again = true);
    timer = setTimeout(async () => {
      try { await f(); } finally { timer = null; }
      if (again) { again = false; go(); }
    }, ms);
  };
}

let undo = null;
export function toast(text, back) {
  const t = $("#toast");
  t.firstElementChild.textContent = text;
  undo = back;
  $("#undo").hidden = !back;
  t.hidden = false;
  clearTimeout(toast.timer);
  toast.timer = setTimeout(() => (t.hidden = true), 9000);
}
export const undoIt = () => { $("#toast").hidden = true; undo?.(); };

export async function copy(text) {
  try {
    await navigator.clipboard.writeText(text);
  } catch {
    const t = Object.assign(document.createElement("textarea"), { value: text });
    document.body.append(t);
    t.select();
    document.execCommand("copy");
    t.remove();
  }
  toast("Copied.");
}

export const ago = (t) => {
  const s = Date.now() / 1000 - t;
  return s < 90 ? "now" : s < 5400 ? Math.round(s / 60) + " min" : s < 129600 ? Math.round(s / 3600) + " h" : Math.round(s / 86400) + " days";
};
export const day = (t) => {
  const d = new Date(t * 1000), now = new Date(), start = (x) => new Date(x.getFullYear(), x.getMonth(), x.getDate());
  const n = Math.round((start(d) - start(now)) / 864e5);
  if (n > -2 && n < 2) return n < 0 ? "Yesterday" : n ? "Tomorrow" : "Today";
  return d.toLocaleDateString(undefined, Math.abs(n) < 7 ? { weekday: "long" } : { day: "numeric", month: "long", year: d.getFullYear() === now.getFullYear() ? undefined : "numeric" });
};
/// A day in the middle of a sentence: "today", but "Sunday".
export const dayIn = (t) => day(t).replace(/^(Yesterday|Today|Tomorrow)$/, (w) => w.toLowerCase());
export const clock = (t) => new Date(t * 1000).toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit" });
export const big = (n) => (n >= 1e6 ? (n / 1e6).toFixed(1).replace(".0", "") + "M" : n >= 1e4 ? Math.round(n / 1e3) + "k" : n >= 1e3 ? (n / 1e3).toFixed(1) + "k" : String(n));

export const sw = (on, data, label, k = data) => `<input type="checkbox" role="switch" class="sw" ${data} data-k="${E(k)}" aria-label="${E(label)}"${on ? " checked" : ""}>`;

// ---- one popover for every menu, picker and suggestion list

const pop = $("#pop"), sheet = $("#pop-list"), hunt = $("#pop-find"), foot = $("#pop-foot");
let now = null; // {items(words), shown, at, label, input, foot, onfoot, close}

const words = () => (now.search ? hunt.value.trim() : now.words ?? "");
async function fill(keepAt) {
  const mine = now, w = words(), got = await mine.items(w);
  if (now !== mine || words() !== w) return;
  mine.shown = got;
  if (!keepAt || !got[mine.at]) mine.at = Math.max(0, w ? 0 : got.findIndex((x) => x.now));
  draw();
  if (!got.length && mine.follow) return hide();
}
function draw() {
  let group = "", html = "";
  now.shown.forEach((x, i) => {
    if ((x.group ?? "") !== group) { group = x.group ?? ""; html += `<h2 role="presentation">${E(group)}</h2>`; }
    html += `<div class="opt${x.bad ? " bad" : ""}" role="${now.role === "menu" ? "menuitem" : "option"}" id="opt-${i}" data-i="${i}" ${now.role === "menu" ? "" : `aria-selected="${!!x.now}"`}><span>${E(x.label)}</span>${x.about ? `<small>${E(x.about)}</small>` : ""}${x.hint ? `<i>${E(x.hint)}</i>` : ""}</div>`;
  });
  sheet.innerHTML = html || `<p class="note">${E(now.none ?? "Nothing matches that.")}</p>`;
  foot.hidden = !now.foot;
  if (now.foot) foot.innerHTML = now.foot();
  point(now.at);
  sit();
}
function point(i, move = true) {
  now.at = i;
  for (const o of sheet.querySelectorAll(".at")) o.classList.remove("at");
  const o = sheet.querySelector(`#opt-${i}`), key = now.follow ?? (now.search ? hunt : sheet);
  o?.classList.add("at");
  if (o) key.setAttribute("aria-activedescendant", o.id); else key.removeAttribute("aria-activedescendant");
  if (move) o?.scrollIntoView({ block: "nearest" });
}
/// Next to what opened it: below if there is room, above if not.
function sit() {
  const a = now.anchor.getBoundingClientRect(), m = 8, w = Math.min(now.wide ?? 300, innerWidth - 2 * m);
  pop.style.width = w + "px";
  const all = pop.scrollHeight - sheet.clientHeight + sheet.scrollHeight; // how tall it wants to be, even when it is squeezed now
  const under = innerHeight - a.bottom - 2 * m, over = a.top - 2 * m, up = now.up ? over > 160 : under < Math.min(all, 320) && over > under;
  pop.style.maxHeight = Math.min(up ? over : under, 520) + "px";
  pop.style.left = Math.max(m, Math.min(now.end ? a.right - w : a.left, innerWidth - w - m)) + "px";
  pop.style.top = up ? "auto" : a.bottom + 4 + "px";
  pop.style.bottom = up ? innerHeight - a.top + 4 + "px" : "auto";
}
function hide() {
  if (pop.matches(":popover-open")) pop.hidePopover();
}
function choose(i) {
  const x = now?.shown[i];
  if (!x) return;
  const mine = now;
  hide();
  (x.run ?? mine.pick)(x);
}

/// Open a list next to `anchor`. Items are {label, about, hint, group, now, bad, run}. With `search` it has a box to
/// type in. With `follow` it belongs to a text box that keeps the keyboard, like the list behind "/".
export function list(anchor, o) {
  const again = now?.anchor === anchor && !o.follow;
  hide();
  if (again) return;
  pop.popover = o.follow ? "manual" : "auto";
  now = { ...o, anchor, at: 0, shown: [], items: typeof o.items === "function" ? o.items : (w) => o.items.filter((x) => match(x, w)) };
  hunt.hidden = !o.search;
  hunt.value = "";
  hunt.placeholder = o.search ?? "";
  hunt.setAttribute("aria-label", o.search ?? "");
  sheet.setAttribute("role", o.role ?? "listbox");
  sheet.setAttribute("aria-label", o.label);
  sheet.innerHTML = '<p class="note">Reading.</p>';
  foot.hidden = true;
  const back = document.activeElement;
  now.back = o.follow ? null : back;
  anchor.setAttribute("aria-expanded", "true");
  pop.showPopover();
  sit();
  if (!o.follow) (o.search ? hunt : sheet).focus();
  return fill();
}
export const menu = (anchor, label, items, o = {}) => list(anchor, { label, items, role: "menu", wide: 230, ...o });
export const refill = () => now && fill(true);
export const following = () => now?.follow && pop.matches(":popover-open");
export const follow = (w) => { now.words = w; fill(); };
export const unfollow = () => now?.follow && hide();
export const match = (x, w) => { const t = `${x.label} ${x.about ?? ""} ${x.group ?? ""} ${x.also ?? ""}`.toLowerCase(); return w.toLowerCase().split(/\s+/).every((p) => t.includes(p)); };

pop.addEventListener("toggle", (e) => {
  if (e.newState !== "closed" || !now) return;
  now.anchor.removeAttribute("aria-expanded");
  now.follow?.removeAttribute("aria-activedescendant");
  if (now.back?.isConnected && (document.activeElement === document.body || pop.contains(document.activeElement))) now.back.focus({ preventScroll: true });
  if (!pop.matches(":popover-open")) now = null;
});
/// True when the list used the key.
export function popKey(e) {
  if (!now || !pop.matches(":popover-open")) return false;
  const n = now.shown.length, step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
  if (step && n) point((now.at + step + n) % n);
  else if (!now.search && !now.follow && (e.key === "Home" || e.key === "End")) point(e.key === "Home" ? 0 : n - 1);
  else if ((e.key === "Enter" || (e.key === "Tab" && now.follow)) && n && !e.isComposing) choose(now.at);
  else if (e.key === "Escape") hide();
  else return false;
  e.preventDefault();
  return true;
}
for (const el of [hunt, sheet]) el.addEventListener("keydown", popKey);
hunt.addEventListener("input", () => fill());
sheet.addEventListener("pointermove", (e) => { const o = e.target.closest(".opt"); if (o && now?.at !== +o.dataset.i) point(+o.dataset.i, false); });
sheet.addEventListener("mousedown", (e) => e.preventDefault()); // the keyboard stays where it is
sheet.addEventListener("click", (e) => { const o = e.target.closest(".opt"); if (o) choose(+o.dataset.i); });
foot.addEventListener("click", (e) => { const b = e.target.closest("button"); if (b) now?.onfoot?.(b.dataset, hide); });
addEventListener("resize", hide);

// ---- questions the window itself asks

/// Ask something in a dialog. Fields are {name, label, type, value, options, hint, need}. Gives the answers, or null for no.
export function ask({ title, text = "", fields = [], yes = "OK", no = "Cancel", bad = false }) {
  const d = document.createElement("dialog");
  d.className = "dlg";
  d.setAttribute("closedby", "any");
  d.setAttribute("aria-labelledby", "dlg-title");
  const field = (f) => {
    const at = `name="${E(f.name)}" id="fld-${E(f.name)}"${f.need ? " required" : ""}`;
    const box = f.options ? `<select ${at}>${f.options.map(([v, l]) => `<option value="${E(v)}"${v === f.value ? " selected" : ""}>${E(l)}</option>`).join("")}</select>`
      : f.type === "long" ? `<textarea ${at} rows="${f.rows ?? 4}">${E(f.value ?? "")}</textarea>`
      : `<input ${at} type="${f.type ?? "text"}" value="${E(f.value ?? "")}" placeholder="${E(f.place ?? "")}" autocomplete="off" spellcheck="false">`;
    return `<label for="fld-${E(f.name)}">${E(f.label)}</label>${box}${f.hint ? `<p class="hint">${E(f.hint)}</p>` : ""}`;
  };
  d.innerHTML = `<form method="dialog"><h2 id="dlg-title">${E(title)}</h2>${text ? `<p class="say-so">${E(text)}</p>` : ""}${fields.map(field).join("")}<div class="act"><button class="btn ${bad ? "danger" : "go"}" value="yes">${E(yes)}</button>${no ? `<button type="button" class="btn quiet" data-no>${E(no)}</button>` : ""}</div></form>`;
  document.body.append(d);
  d.querySelector("[data-no]")?.addEventListener("click", () => d.close(""));
  d.addEventListener("click", (e) => { if (e.target === d && !("closedBy" in d)) d.close(""); });
  return new Promise((done) => {
    d.addEventListener("close", () => {
      const v = d.returnValue === "yes" ? Object.fromEntries(new FormData(d.querySelector("form"))) : null;
      d.remove();
      done(v);
    });
    d.showModal();
    const first = d.querySelector("input,textarea,select") ?? (bad ? d.querySelector("[data-no]") : d.querySelector(".btn"));
    first.focus();
    if (first.matches("input:not([type=password])")) first.select();
  });
}

/// Something slow is happening. Gives back {say, close}. Cancelling calls `stop`.
export function busy(title, stop) {
  const d = document.createElement("dialog");
  d.className = "dlg";
  d.setAttribute("aria-labelledby", "busy-title");
  d.innerHTML = `<h2 id="busy-title">${E(title)}</h2><p class="say-so" role="status">One moment.</p><div class="act"><button class="btn go" data-open hidden>Open the page</button>${stop ? '<button class="btn quiet" data-no>Cancel</button>' : ""}</div>`;
  document.body.append(d);
  let page = "";
  const end = () => { d.close(); d.remove(); };
  d.addEventListener("cancel", (e) => { e.preventDefault(); if (stop) { stop(); end(); } });
  d.querySelector("[data-no]")?.addEventListener("click", () => { stop(); end(); });
  d.querySelector("[data-open]").addEventListener("click", () => call("open_link", { url: page }));
  d.showModal();
  return {
    say(text, url) {
      d.querySelector(".say-so").textContent = text;
      if (url) { page = url; d.querySelector("[data-open]").hidden = false; call("open_link", { url }); }
    },
    close: end,
  };
}
