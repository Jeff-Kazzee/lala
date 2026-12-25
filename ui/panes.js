// The shape of the window: lines you drag to resize, and grips you drag to move a pane. This computer remembers it.
import { $, $$, menu, toast } from "./kit.js";

const root = document.documentElement, box = $(".panes"), bars = $$(".panes>.sep"), still = matchMedia("(prefers-reduced-motion:reduce)");
const pane = { left: $(".left"), chat: $(".chat"), right: $(".right") }, names = { left: "The inbox", chat: "The chat", right: "The files" };
const usual = ["left", "chat", "right"];
export const wide = () => innerWidth >= 1080;
const between = (lo, n, hi) => Math.max(lo, Math.min(n, hi));

/// What the user changed: {order, left, side, paint, list}. Whatever is missing keeps its usual size.
let at = {};
try { at = JSON.parse(localStorage.getItem("panes")) ?? {}; } catch { /* start from the usual shape */ }
if (at.order && [...at.order].sort().join() !== [...usual].sort().join()) delete at.order;
const keep = () => localStorage.setItem("panes", JSON.stringify(at));

const order = () => (wide() && at.order) || usual;
const shown = () => order().filter((p) => (wide() ? p !== "right" || !("nofiles" in box.dataset) : p === "left" || p === (box.dataset.pane === "files" ? "right" : "chat")));
/// The pane that takes the space the others leave: the one in the middle, but never the inbox.
const main = (l) => (l.length > 2 && l[1] !== "left" ? l[1] : l.find((p) => p === "chat") ?? "right");
function sizes() {
  const l = shown(), all = box.clientWidth, side = l.length > 2, left = between(200, at.left ?? (wide() ? 292 : 262), Math.min(480, all - (side ? 700 : 320)));
  return { l, left, side: between(300, at.side ?? between(330, innerWidth * 0.3, 460), all - left - 380) };
}
const width = (p, s) => (p === "left" ? s.left : s.side);

/// Note how far every pane is scrolled, and get a function that puts it back. A web view forgets it when it hides or moves
/// one. A chat that was at its end goes to its end, whatever came in meanwhile.
export function places() {
  const was = $$(".panes .scroll,.panes .list").map((e) => [e, e.scrollTop, e.id === "log" && e.scrollHeight - e.scrollTop - e.clientHeight < 90]);
  return () => { for (const [e, top, end] of was) e.scrollTop = end ? e.scrollHeight : top; };
}

/// Put the panes where they belong. Safe to call at any time.
export function lay() {
  box.dataset.wide = wide();
  root.style.setProperty("--paint", at.paint ? between(96, at.paint, innerHeight * 0.4) + "px" : "");
  root.style.setProperty("--list", at.list ? at.list + "px" : "");
  if (innerWidth < 640) return void (box.style.gridTemplateColumns = "");
  if (!box.clientWidth) return; // Setup is open. Closing it calls this again.
  const s = sizes(), big = main(s.l), row = [];
  let n = 0;
  for (const p of order()) {
    if (s.l.includes(p) && s.l[0] !== p) row.push(bars[n++]);
    row.push(pane[p]);
  }
  bars.forEach((b, i) => {
    b.hidden = i >= n;
    if (b.hidden) return void row.push(b);
    const a = s.l[i], fixed = a === big ? s.l[i + 1] : a;
    b.setAttribute("aria-label", `Width of ${names[fixed].toLowerCase()}`);
    b.setAttribute("aria-valuenow", Math.round(width(fixed, s)));
    b.setAttribute("aria-valuemin", fixed === "left" ? 200 : 300);
    b.setAttribute("aria-valuemax", fixed === "left" ? 480 : Math.round(box.clientWidth - s.left - 380));
  });
  box.style.gridTemplateColumns = s.l.map((p) => (p === big ? "minmax(0,1fr)" : width(p, s) + "px")).join(" 1px ");
  box.dataset.big = big;
  if (row.every((e, i) => e === box.children[i])) return;
  // Moving an element can lose its scrolling and the keyboard. Browsers that can move it whole keep both.
  const again = places(), on = document.activeElement;
  for (const e of row) if (box.moveBefore) box.moveBefore(e, null); else box.append(e);
  again();
  if (on !== document.activeElement) on.focus({ preventScroll: true });
}

export const swapped = () => order().indexOf("right") < order().indexOf("chat");
export const swap = () => move(order().map((p) => ({ chat: "right", right: "chat" })[p] ?? p));
export const changed = () => Object.keys(at).length > 0;
export function reset() {
  at = {};
  localStorage.removeItem("panes");
  slide(lay);
}
function move(to) {
  at.order = to;
  if (to.join() === usual.join()) delete at.order;
  keep();
  slide(lay);
}
/// Change the layout and let every pane glide from where it was.
function slide(change) {
  const from = Object.values(pane).map((e) => [e, e.getBoundingClientRect().left]);
  for (const [e] of from) e.style.translate = "";
  change();
  dispatchEvent(new Event("panes"));
  if (still.matches) return;
  for (const [e, x] of from) {
    const d = x - e.getBoundingClientRect().left;
    if (d && e.offsetWidth) e.animate({ translate: [`${d}px 0`, "0 0"] }, { duration: 260, easing: "cubic-bezier(.2,.7,.2,1)" });
  }
}

/// A drag that follows one pointer: `begin` gives {to, end}. Escape and a lost pointer end it with end(false).
function drag(el, look, begin) {
  el.addEventListener("pointerdown", (e) => {
    if (e.button || !e.isPrimary) return;
    const go = begin(e);
    if (!go) return;
    el.setPointerCapture(e.pointerId);
    let far = false;
    const moved = (m) => {
      if (m.pointerId !== e.pointerId || !(m.buttons & 1)) return; // a move without the button isn't part of the drag
      if (!far && Math.hypot(m.clientX - e.clientX, m.clientY - e.clientY) < 4) return;
      far = true;
      root.dataset.drag = look;
      go.to(m.clientX - e.clientX, m.clientY - e.clientY, m);
    };
    const over = (ok) => {
      stop.abort();
      delete root.dataset.drag;
      if (el.hasPointerCapture(e.pointerId)) el.releasePointerCapture(e.pointerId);
      if (!far) return;
      go.end(ok);
      el.dataset.dragged = "";
      setTimeout(() => delete el.dataset.dragged, 60); // the click that ends a drag is not a click
    };
    const stop = new AbortController(), o = { signal: stop.signal };
    el.addEventListener("pointermove", moved, o);
    el.addEventListener("pointerup", (u) => u.pointerId === e.pointerId && over(true), o);
    el.addEventListener("pointercancel", (u) => u.pointerId === e.pointerId && over(false), o);
    el.addEventListener("lostpointercapture", () => over(false), o);
    addEventListener("keydown", (k) => { if (k.key === "Escape") { k.preventDefault(); k.stopPropagation(); over(false); } }, { ...o, capture: true });
  });
}

/// A line you can drag. `set(d, was)` changes the size by d pixels from what it was.
function line(el, up, was, set, clear) {
  drag(el, up ? "row" : "col", () => {
    const old = { ...at }, w = was();
    return { to: (x, y) => { set(up ? y : x, w); lay(); }, end: (ok) => { if (!ok) at = old; keep(); lay(); } };
  });
  el.addEventListener("keydown", (e) => {
    const n = (up ? { ArrowUp: -24, ArrowDown: 24 } : { ArrowLeft: -24, ArrowRight: 24 })[e.key];
    if (!n || e.altKey || e.ctrlKey || e.metaKey) return;
    e.preventDefault();
    set(n, was());
    keep();
    lay();
  });
  el.addEventListener("dblclick", () => { clear(); keep(); lay(); });
}
bars.forEach((b, i) => {
  const set = (p, n) => { if (p === "left") at.left = between(200, n, 480); else at.side = Math.max(300, n); };
  line(b, false, sizes, (d, s) => {
    const a = s.l[i], z = s.l[i + 1], big = main(s.l);
    if (a !== big) set(a, width(a, s) + d);
    if (z !== big) set(z, width(z, s) - d);
  }, () => { const l = shown(), big = main(l); for (const p of [l[i], l[i + 1]]) if (p !== big) delete at[p === "left" ? "left" : "side"]; });
});
line($("#sep-paint"), true, () => $(".paint").offsetHeight, (d, h) => (at.paint = between(96, h + d, innerHeight * 0.4)), () => delete at.paint);
line($("#sep-list"), true, () => $("#files").offsetHeight, (d, h) => (at.list = between(60, h + d, pane.right.offsetHeight - 200)), () => delete at.list);

// ---- grips

const place = (l, p, i) => { const rest = l.filter((x) => x !== p); rest.splice(i, 0, p); return rest; };
/// Where a pane would land: its new place among the panes on show, and where to draw the mark.
function landing(p, x) {
  const others = shown().filter((o) => o !== p).map((o) => [o, pane[o].getBoundingClientRect()]);
  const i = others.filter(([, r]) => r.left + r.width / 2 < x).length;
  return { i, x: i < others.length ? others[i][1].left : others.at(-1)[1].right };
}
/// The new order of all three, when only some are on show.
const full = (l) => (l.length > 2 ? l : place([...l, "right"], "right", order().indexOf("right")));

for (const g of $$(".grip")) {
  const p = g.dataset.move;
  drag(g, "move", () => {
    let to = null;
    const now = shown(), end = () => { delete box.dataset.drop; delete pane[p].dataset.up; };
    return {
      to: (x, _y, m) => {
        pane[p].dataset.up = "";
        pane[p].style.translate = x + "px 0";
        to = landing(p, m.clientX);
        const r = box.getBoundingClientRect(), same = place(now, p, to.i).join() === now.join();
        if (same) return void delete box.dataset.drop;
        box.dataset.drop = "";
        box.style.setProperty("--drop", between(r.left + 2, to.x, r.right - 2) + "px");
        box.style.setProperty("--top", r.top + "px");
      },
      end: (ok) => {
        end();
        const next = to && place(now, p, to.i);
        if (ok && next && next.join() !== now.join()) shift(p, next); else slide(lay);
      },
    };
  });
  const step = (n) => { const l = shown(), i = l.indexOf(p) + n; if (l[i]) shift(p, place(l, p, i)); };
  g.addEventListener("keydown", (e) => {
    const n = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
    if (!n || e.altKey || e.ctrlKey || e.metaKey) return;
    e.preventDefault();
    step(n);
  });
  // A plain click offers the same moves in words.
  g.addEventListener("click", () => {
    if ("dragged" in g.dataset) return;
    const l = shown(), i = l.indexOf(p);
    menu(g, "Move this pane", [
      ...(i > 0 ? [{ label: "Move left", hint: "←", run: () => step(-1) }] : []),
      ...(i < l.length - 1 ? [{ label: "Move right", hint: "→", run: () => step(1) }] : []),
      ...(changed() ? [{ label: "Put the panes back", run: back }] : []),
    ]);
  });
}
function shift(p, l) {
  const was = at.order;
  move(full(l));
  const n = shown(), i = n.indexOf(p);
  toast(`${names[p]} ${p === "right" ? "are" : "is"} now ${i === 0 ? "on the left" : i === n.length - 1 ? "on the right" : "in the middle"}.`, () => move(was ?? usual));
}
/// Every size and place back to the usual, with a way to undo it.
export function back() {
  const was = at;
  reset();
  toast("The panes are back in their usual places.", () => { at = was; keep(); slide(lay); });
}
