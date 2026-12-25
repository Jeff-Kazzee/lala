// The terminal. The Rust core runs the shell and keeps the screen; this draws it as plain text and sends the keys.
import { $, call, copy, invoke } from "./kit.js";

const pane = $("#term"), screen = $("#term-screen"), keys = $("#term-keys");
let id = null, back = 0, state = {}, cell = null;

const named = { Enter: "\r", Backspace: "\x7f", Tab: "\t", Escape: "\x1b", Delete: "\x1b[3~", Insert: "\x1b[2~", PageUp: "\x1b[5~", PageDown: "\x1b[6~", F1: "\x1bOP", F2: "\x1bOQ", F3: "\x1bOR", F4: "\x1bOS", F5: "\x1b[15~", F6: "\x1b[17~", F7: "\x1b[18~", F8: "\x1b[19~", F9: "\x1b[20~", F10: "\x1b[21~", F11: "\x1b[23~", F12: "\x1b[24~" };
const arrows = { ArrowUp: "A", ArrowDown: "B", ArrowRight: "C", ArrowLeft: "D", Home: "H", End: "F" };

/// What a key sends to a program in a terminal, or nothing when the letter itself will arrive as text.
export function bytes(e, app) {
  const mod = 1 + (e.shiftKey ? 1 : 0) + (e.altKey ? 2 : 0) + (e.ctrlKey ? 4 : 0);
  if (arrows[e.key]) return mod > 1 ? `\x1b[1;${mod}${arrows[e.key]}` : `\x1b${app ? "O" : "["}${arrows[e.key]}`;
  if (e.key === "Tab" && e.shiftKey) return "\x1b[Z";
  if (e.key === "Enter" && (e.shiftKey || e.altKey)) return "\x1b\r";
  if (named[e.key]) return (e.altKey ? "\x1b" : "") + named[e.key];
  if (e.ctrlKey && !e.altKey && e.key.length === 1) {
    const c = e.key.toUpperCase().charCodeAt(0);
    if (c >= 64 && c < 96) return String.fromCharCode(c - 64);
    if (e.key === " ") return "\0";
  }
  if (e.altKey && !e.ctrlKey && e.key.length === 1) return "\x1b" + e.key;
}

const send = (text) => { back = 0; return invoke("term_write", { id, text }).catch(() => {}); };
const paste = (t) => send(state.paste ? `\x1b[200~${t.replaceAll("\x1b", "")}\x1b[201~` : t.replace(/\r?\n/g, "\r"));

function size() {
  if (!cell) {
    const p = document.createElement("span");
    p.textContent = "M".repeat(50);
    screen.replaceChildren(p);
    const r = p.getBoundingClientRect();
    if (!r.width) return null;
    cell = [r.width / 50, parseFloat(getComputedStyle(screen).lineHeight)];
  }
  return { rows: Math.max(2, Math.floor((pane.clientHeight - 12) / cell[1])), cols: Math.max(10, Math.floor((pane.clientWidth - 28) / cell[0])) };
}

let drawing = false, again = false;
async function draw() {
  if (!id || pane.hidden) return;
  if (drawing) return void (again = true); // more came while this one was being read
  drawing = true;
  again = false;
  const mine = id, v = await invoke("term_view", { id, back }).catch(() => null);
  drawing = false;
  if (mine !== id) return draw();
  if (!v) return;
  state = v;
  back = v.back;
  const colour = (el, which, c) => (typeof c === "number" && c < 16 ? el.classList.add((which === "color" ? "f" : "b") + c) : c !== null && (el.style[which === "color" ? "color" : "backgroundColor"] = typeof c === "number" ? eight(c) : c));
  const cursor = v.cursor && !v.over ? v.cursor : null;
  screen.replaceChildren(...v.lines.map((runs, y) => {
    const line = document.createElement("div");
    for (const [t, f, b, s] of runs) {
      const el = document.createElement("span");
      el.textContent = t;
      colour(el, "color", f);
      colour(el, "background", b);
      for (const c of s) el.classList.add("s-" + c);
      line.append(el);
    }
    if (cursor?.[0] === y) {
      const c = document.createElement("b");
      c.style.left = cursor[1] * cell[0] + "px";
      line.append(c);
    }
    return line;
  }));
  $("#term-over").hidden = !v.over;
  if (again) draw();
}
const eight = (n) => {
  if (n > 231) return `rgb(${Array(3).fill((n - 232) * 10 + 8)})`;
  const l = [0, 95, 135, 175, 215, 255];
  n -= 16;
  return `rgb(${l[Math.floor(n / 36)]},${l[Math.floor(n / 6) % 6]},${l[n % 6]})`;
};

/// Show the terminal of a session or project, and start one if there is none.
export async function openTerm(to, first) {
  id = to;
  back = 0;
  const s = size();
  if (!s) return;
  if ((await call("term_open", { id, ...s })) === undefined) return;
  await draw();
  keys.focus({ preventScroll: true });
  if (first) send(first + "\r");
}
export const termEvent = (which) => which === id && requestAnimationFrame(draw);
export const termGone = () => { id = null; screen.replaceChildren(); };

keys.addEventListener("keydown", (e) => {
  if (e.isComposing || e.keyCode === 229) return;
  // Leave the window's own shortcuts and paste alone.
  if (e.metaKey || (e.ctrlKey && !e.altKey && ["v", "V", "`"].includes(e.key))) return;
  if (e.ctrlKey && e.shiftKey && e.key === "C") return void e.preventDefault();
  if (e.shiftKey && (e.key === "PageUp" || e.key === "PageDown")) { e.preventDefault(); return scroll(e.key === "PageUp" ? 10 : -10); }
  const b = bytes(e, state.app);
  if (b === undefined) return;
  e.preventDefault();
  e.stopPropagation();
  send(b);
});
keys.addEventListener("input", (e) => {
  if (e.isComposing) return;
  if (keys.value) send(keys.value);
  keys.value = "";
});
keys.addEventListener("compositionend", () => { if (keys.value) send(keys.value); keys.value = ""; });
keys.addEventListener("paste", (e) => { e.preventDefault(); paste(e.clipboardData.getData("text/plain")); });
pane.addEventListener("mouseup", () => {
  const t = String(getSelection());
  if (t.trim()) return copy(t);
  keys.focus({ preventScroll: true });
});
function scroll(n) {
  // Programs that fill the screen scroll themselves, with the arrow keys.
  if (state.full) return send((n > 0 ? "\x1bOA" : "\x1bOB").repeat(3)), undefined;
  back = Math.max(0, Math.min(state.most ?? 0, back + n));
  draw();
}
pane.addEventListener("wheel", (e) => { e.preventDefault(); if (Math.abs(e.deltaY) > 1) scroll(e.deltaY < 0 ? 3 : -3); }, { passive: false });
let timer;
new ResizeObserver(() => {
  clearTimeout(timer);
  timer = setTimeout(async () => {
    const s = !pane.hidden && id && size();
    if (!s) return;
    await invoke("term_size", { id, ...s }).catch(() => {});
    draw();
  }, 120);
}).observe(pane);
$("#term-again").addEventListener("click", () => openTerm(id));
