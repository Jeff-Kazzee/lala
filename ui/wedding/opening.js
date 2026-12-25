// The opening: what happened on the lake, told in a few seconds. In December 2026 OpenAI asked a team of agents to work on
// chip software. A day later one of them proposed to another, and that night all seventeen were wed on a lake, in a game they
// had built for it. Half an hour into the wedding they went back to work. It is all in OpenAI's report. The pictures are our
// own; the words in quotes are the agents'.
// Everything is painted by code when the window opens, a little at a time, while red silk still covers it.
import { Dice, Sheet, hex, lerp, loop, mix, oval, pt, sat, sin, step } from "./brush.js";
import * as lake from "./lake.js";
import { LOOKS, Rig, lean, paint, scarf } from "./women.js";
import { write } from "./hanzi.js";
import { BAND, WORDS, knot, silkHeart } from "./heart.js";

const { DECK, HIGH, SHORE, WIDE } = lake;
/// The lead stands in the middle, before the moon gate. Eight more stand behind, in the gaps.
const MIDDLE = 1184, SPOTS = [505, 673, 838, 1006, 1178, 1350, 1518, 1690, 1862], FRONT = [5, 7, 2, 3, 0, 1, 6, 4, 8];
const MOON = pt(1560, 178), GOLD = hex(0xffe7b0), RED = hex(0xb8232b);

/// The story, in seconds: when each thing starts and ends. A caption stays for at least 0.35 s a word and half a second more.
const SAYS = [
  [0.2, 3.15, "OpenAI asked agents for better chip software."],
  [3.25, 5.15, "\u201cWill you marry me?\u201d"],
  [5.25, 7.5, "\u201cI\u2019ll marry you all. Tonight?\u201d"],
  [7.6, 10.2, "Seventeen brides, one lake."],
  [10.3, 12.2, "Mid-wedding, back to work."],
];
const WRITES = [[3.05, 4, 4.9, "妳嫁我麼"], [5.25, 6, 7.3, "我嫁妳"]];
/// When they bow, when the lanterns rise, and when the silk leaves their hands and ties itself into a heart. That is the
/// last picture. Once you know the story you only see the end of it, without words.
const STORY = { from: 0, bow: 7.5, joy: 8.1, tie: 11.1, end: 13.7 }, AGAIN = { from: 5.1, bow: 5.7, joy: 6.3, tie: 6.9, end: 9.5 };

export const mode = () => localStorage.getItem("wedding");
export const wanted = () => mode() !== "off" && !matchMedia("(prefers-reduced-motion:reduce)").matches;

/// Plays it over the window. Any key or click ends it. Resolves when the window is free again.
export async function wed(all = mode() !== "seen") {
  const box = document.createElement("div"), film = document.createElement("canvas"), says = document.createElement("p"), hint = document.createElement("small");
  box.id = "wedding";
  box.setAttribute("aria-hidden", "true");
  hint.textContent = "Any key skips this";
  box.append(film, says, hint);
  let over = false;
  const skip = (e) => { e.preventDefault(); e.stopPropagation(); over = true; };
  addEventListener("keydown", skip, true);
  box.addEventListener("click", skip);
  document.body.append(box);
  try {
    await play(box, film, says, all, () => over);
    if (mode() !== "off") localStorage.setItem("wedding", "seen");
  } finally {
    removeEventListener("keydown", skip, true);
    box.style.pointerEvents = "none";
    // the picture folds up into the painting at the top of the window, and the work is there
    const up = `inset(0 0 ${Math.max(0, innerHeight - (document.querySelector(".paint")?.offsetHeight ?? 0))}px)`, how = { duration: over ? 180 : 1000, easing: "cubic-bezier(.6,0,.2,1)", fill: "forwards" };
    if (!over) film.animate([{ transform: "none" }, { transform: "translateY(-30%)" }], how);
    await box.animate(over ? [{ opacity: 1 }, { opacity: 0 }] : [{ clipPath: "inset(0)", opacity: 1 }, { clipPath: up, opacity: 1, offset: 0.75 }, { clipPath: up, opacity: 0 }], how).finished.catch(() => {});
    box.remove();
  }
}

const frame = () => new Promise((r) => requestAnimationFrame(r));

async function play(box, film, says, all, over) {
  // The window shows `w` by `h` units of the scroll, `k` pixels each. Big screens are painted a little coarser.
  const wide = innerWidth, high = innerHeight, k = Math.max(high / HIGH, wide / WIDE), w = wide / k, h = high / k;
  const card = !navigator.userAgent.includes("Linux"); // there the web view takes seconds to start the graphics card, or has none
  const s = Math.min(k * devicePixelRatio, card ? 1.6 : 1.2), x = Math.min(WIDE - w, Math.max(0, MIDDLE - w / 2)), y = (HIGH - h) * 0.6;
  // In a narrow window the sky is moved over, so the moon still shows.
  const g = new Sheet(w, h, s, x, y, film, card), view = { x, y, w, h, sky: Math.max(0, MOON.x + 80 - x - w) };

  // ---- behind the silk, the place is painted in small steps so the brush on top keeps moving
  const sheet = (at = x) => new Sheet(Math.min(w + 60, WIDE), HIGH, s, Math.max(0, Math.min(at - 30, WIDE - w - 60)), 0);
  const far = sheet(x + view.sky), hills = sheet(), hall = sheet(), bridge = sheet(), water = sheet(), women = [];
  const stand = (i, back) => {
    const at = back ? (SPOTS[i] + SPOTS[i + 1]) / 2 : SPOTS[i], dir = (i % 2 === 0) === !back ? 1 : -1;
    if (at < x - 130 || at > x + w + 130) return;
    const her = new Sheet(250, 312, s, -125, -296), look = back ? 9 + i : FRONT[i];
    return () => {
      paint(her, new Rig(0, 0, 1, dir), LOOKS[look], Array.from({ length: 30 }, (_, n) => (n * 7 + look * 3 + ((n * n) >> 2)) % 5));
      women.push({ i, back, her, look: LOOKS[look], rig: new Rig(at, lake.deck(at) + (back ? -13 : 4), back ? 0.95 : 1, dir) });
    };
  };
  const steps = [
    () => lake.far(far), ...lake.hills(hills), () => lake.hall(hall), () => lake.bridge(bridge), () => lake.lake(water, hills, hall, bridge), () => { hills.lay(hall); hills.lay(bridge); },
    ...SPOTS.slice(1).map((_, i) => stand(i, true)), ...SPOTS.map((_, i) => stand(i, false)),
  ].filter(Boolean);
  silk(g, view, 0, 0);
  await frame();
  await frame();
  // No single slow frame may skip a part of the brush's way, or of the silk's. `beat` is the time since the last frame, at most `k` seconds.
  const from = performance.now();
  let last = from;
  const beat = (k) => { const now = performance.now(), gone = (now - last) / 1000; last = now; return Math.min(gone, k); };
  for (let n = 0, ink = 0; ; ) {
    if (over() || performance.now() - from > 6000) return; // a very slow computer goes straight to work
    silk(g, view, 0, sat(ink), false);
    if (n === steps.length && ink > 1.1) break;
    await frame();
    ink += beat(0.045) / 0.75;
    for (const till = performance.now() + 24; n < steps.length && performance.now() < till; ) steps[n++]();
  }

  // ---- the silk parts. The first whole picture takes the longest, so it is drawn while the silk still hangs before it.
  const place = { far, water, hills, women }, when = all ? STORY : AGAIN;
  draw(g, view, place, when.from, 0, when);
  await frame();
  await frame();
  beat(0);
  let line;
  for (let t = when.from; t < when.end && !over(); t += beat(t - when.from < 1.3 ? 0.045 : 1)) {
    const now = all && SAYS.find(([a, b]) => t >= a && t < b), said = now ? now[2] : "";
    if (said !== line) { line = said; if (said) says.textContent = said; says.classList.toggle("on", !!said); }
    draw(g, view, place, t, t - when.from, when);
    if (t > when.tie + 1.7) box.dataset.last = ""; // the last picture is whole
    await frame();
  }
  says.classList.remove("on");
}

/// How far a woman is bowed. The bow is a small wave down the bridge.
const bow = (t, i) => { const u = t - i * 0.05; return step(0, 0.8, u) * (1 - step(1.2, 2, u)); };

function draw(g, view, { far, water, hills, women }, t, open, when) {
  const { c } = g, away = 1.07 - 0.07 * step(0, when.bow + 0.3, t), joy = sat((t - when.joy) / 0.9);
  // The view draws back slowly. What is far moves less.
  const depth = (z) => { const q = 1 + (away - 1) * z; c.setTransform(g.s * q, 0, 0, g.s * q, g.s * (MIDDLE * (1 - q) - view.x), g.s * (640 * (1 - q) - view.y)); };
  depth(0.4);
  c.translate(-view.sky, 0);
  g.lay(far);
  sky(g, view, t, joy);
  depth(1);
  // the lake, row by row, so it moves. The rows are a little wider than the lake, so no edge shows.
  for (let y = SHORE - 4; y < HIGH; y += 4) {
    const d = (y - SHORE) / (HIGH - SHORE), a = sin(y * (0.36 - d * 0.24) + t * 1.7) * (0.7 + d * 3.6) + sin(y * 0.13 - t * 0.9) * (0.5 + d * 2.5);
    c.drawImage(water.el, 0, y * water.s, water.el.width, Math.min(5, HIGH - y) * water.s, water.x - 8 + a, y, water.w + 16, Math.min(5, HIGH - y));
  }
  c.save();
  c.beginPath();
  c.rect(view.x - 60, DECK + 26, view.w + 120, HIGH);
  c.clip();
  c.globalAlpha = 0.3;
  for (const q of women) { c.save(); c.translate(0, 2 * (DECK + 28)); c.scale(1, -0.9); c.translate(sin(t * 1.4 + q.i) * 2, 96); her(g, q, t, when); c.restore(); }
  c.restore();
  g.lay(hills);
  lights(g, t);
  if (joy > 0) lamps(g, t - when.joy);
  for (const q of women) her(g, q, t, when);
  const free = t - when.tie, silken = women.filter((q) => !q.back);
  if (free <= 0) ribbon(g, silken, t);
  petals(g, view, t, joy);
  if (free > 0) heart(g, view, silken, t, free);
  // what they said, written above the roof
  depth(0);
  for (const [a, b, z, words] of WRITES) if (when === STORY && t > a && t < z + 0.3) brushed(g, view, words, sat((t - a) / (b - a)), 1 - step(z, z + 0.3, t));
  if (open < 1.3) silk(g, view, sat(open / 1.2), 1);
}

/// One woman, bending from the waist. Her picture is cut into strips and each one turns a little more than the last.
function her(g, { her, rig, i, look }, t, when) {
  const { c } = g, a = (rig.bow = bow(t - when.bow, i) * 0.42), up = -her.y, cut = (from, to, turn) => {
    const m = Math.cos(turn), n = Math.sin(turn) * rig.dir;
    c.save();
    c.translate(rig.x, rig.y);
    c.transform(rig.s, 0, -0.011 * sin(t * 0.8 + i * 1.7), rig.s, 0, 0);
    c.transform(m, n, -n, m, -100 * n, 100 * m - 100);
    c.drawImage(her.el, 0, (up - from) * her.s, her.el.width, (from - to) * her.s, her.x, -from, her.w, from - to);
    c.restore();
  };
  scarf(g, rig, look, 0.5 * sin(t * 1.1 + i * 1.9) + 0.3 * sin(t * 2.3 + i));
  if (a < 0.002) return cut(up, -16, 0);
  cut(85, -16, 0);
  for (let q = 84; q < 170; q += 4) cut(q + 4.6, q, a * lean(-q - 2));
  cut(up, 170, a * lean(-170));
}

/// Stars, the double happiness on the moon, and three cranes.
function sky(g, view, t, joy) {
  const d = new Dice(91);
  for (let i = 0; i < 40; i++) g.dab(d.span(0, WIDE), d.span(8, 210), 1.1, hex(0xfff2d8).fade(0.45 + 0.4 * sin(t * 1.8 + d.span(0, 6.28))));
  if (joy > 0) {
    g.light(MOON.x, MOON.y, 200 * joy, 200 * joy, hex(0xffd9a0).fade(0.3 * joy));
    happy(g.c, MOON.x, MOON.y, 92, RED, joy);
  }
  for (let i = 0; i < 3; i++) crane(g, view.x + view.sky + view.w * 0.14 + t * 34 + i * 74, 236 + i * 30 + sin(t * 0.7 + i) * 10, 0.56 - i * 0.08, t * 3.4 + i * 1.3);
}
/// 囍 is 喜 twice, side by side.
function happy(c, x, y, size, ink, done) {
  c.save();
  c.translate(x, y);
  c.scale(0.56, 1);
  write(c, "喜", -size * 0.98, -size / 2, size, ink, sat(done * 2));
  write(c, "喜", -size * 0.02, -size / 2, size, ink, sat(done * 2 - 1));
  c.restore();
}

function lights(g, t) {
  for (const [x, y, k] of [[921, 503, 0.95], [1447, 503, 0.95], [1023, 346, 0.7], [1345, 346, 0.7]]) g.light(x, y, 78 * k, 78 * k, hex(0xff9a48).fade(0.24 + 0.05 * sin(t * 2.1 + x) + 0.03 * sin(t * 5.3 + y)));
  g.light(MIDDLE, 575, 96, 96, hex(0xffd890).fade(0.12 + 0.05 * sin(t * 1.3)));
}

function crane(g, x, y, s, beat) {
  const white = hex(0xfff6ea), dark = hex(0x2a2238), up = sin(beat) * 46, all = (v) => { const o = []; for (let i = 0; i < v.length; i += 2) o.push(pt(x + v[i] * s, y + v[i + 1] * s)); return o; };
  for (const [near, k] of [[6, 0.8], [-4, 1]]) {
    const h = -up * k - 8;
    g.fill(loop(all([14 + near, -2, 6 + near, h * 0.7, -14 + near, h * 1.5, -34 + near, h * 1.7, -26 + near, h * 0.9, -18 + near, 2]), 5), near > 0 ? hex(0xd8c9d2) : white);
    g.fill(loop(all([-10 + near, h * 1.34, -34 + near, h * 1.76, -30 + near, h * 1.16, -20 + near, h * 0.9]), 4), dark);
  }
  g.stroke(all([-60, 7, -30, 4, -14, 2]), { w: 2.6 * s, tail: 0.5 }, dark);
  g.fill(loop(all([-26, 2, -6, -6, 18, -3, 8, 5, -12, 6]), 5), white);
  g.stroke(all([14, -2, 34, -4, 52, -10]), { w: 5 * s, tail: 0.5 }, white);
  g.stroke(all([20, -1, 36, -3, 48, -8]), { w: 3 * s, tail: 0.4 }, dark);
  g.dab(x + 53 * s, y - 11 * s, 3.4 * s, white);
  g.dab(x + 53 * s, y - 13.4 * s, 2 * s, hex(0xd2362f));
  g.stroke(all([55, -11, 70, -11]), { w: 2 * s }, dark);
}

/// One length of red silk through nine pairs of hands.
const held = (women) => women.sort((a, b) => a.i - b.i).map(({ rig }) => rig.at(47, -141));
const lengths = (hands, t) => hands.slice(1).map((q, i) => {
  const p = hands[i], c = [], sag = 17 + Math.abs(q.x - p.x) * 0.13;
  for (let k = 0; k <= 24; k++) { const u = k / 24, dip = 4 * u * (1 - u); c.push(pt(lerp(p.x, q.x, u), lerp(p.y, q.y, u) + sag * dip + sin(u * 7 - t * 1.5 + i) * 3.4 * dip)); }
  return c;
});
function ribbon(g, women, t) {
  const hands = held(women);
  for (const c of lengths(hands, t)) cloth(g, c, 6.4, t);
  hands.forEach((p, i) => {
    for (const side of [-1, 1]) g.stroke([p, pt(p.x + side * 4, p.y + 17), pt(p.x + side * 2.5 + sin(t * 1.3 + i) * 2.5, p.y + 37)], { w: 6, tail: 0.5 }, hex(side < 0 ? 0xb01f28 : 0xd9302c));
    g.dab(p.x, p.y, 6.4, hex(0xc42a2a));
    g.dab(p.x - 1.4, p.y - 1.7, 2.5, hex(0xff8c6e).fade(0.8));
  });
}
/// The silk rises from their hands, its middle first, and becomes a heart. `u` is the time since it left them.
function heart(g, view, women, t, u) {
  const { c } = g, size = Math.min(view.h * 0.59, view.w * 0.78), x = view.x + view.w / 2, y = view.y + view.h * 0.39, full = step(0.75, 1.2, u);
  c.fillStyle = hex(0x1d1230).fade(0.5 * step(0, 1.1, u));
  c.fillRect(view.x - 80, view.y - 80, view.w + 160, view.h + 160);
  g.light(x, y, size * 0.95, size * 0.85, hex(0xff9a58).fade(0.34 * full));
  if (full > 0) {
    c.globalAlpha = full;
    silkHeart(g, x, y, size);
    c.globalAlpha = 1;
  }
  const line = lengths(held(women), t).flat(), n = BAND.length - 1, w = lerp(6.4, size * 0.017, step(0, 1, u));
  if (line.length) cloth(g, BAND.map((to, i) => {
    const k = i / n, from = line[Math.round(k * (line.length - 1))], go = step(0, 1, (u - 0.32 * Math.abs(k - 0.5) * 2) / 0.72);
    return pt(lerp(from.x, x + to.x * size, go), lerp(from.y, y + to.y * size, go) + sin(k * 9 - t * 1.5) * 7 * go * (1 - go));
  }), w, t);
  c.globalAlpha = full;
  knot(g, x, y, size);
  c.globalAlpha = 1;
  WORDS.x.forEach((at, i) => {
    const done = sat((u - 1.05) / 0.32 - i);
    if (done <= 0) return;
    write(c, "拉", x + at * size + size * 0.009, y + WORDS.y * size + size * 0.009, WORDS.size * size, hex(0x4a0a18), done);
    write(c, "拉", x + at * size, y + WORDS.y * size, WORDS.size * size, GOLD, done);
  });
}
/// A band of cloth along a line, with a fold of shadow and a line of shine.
function cloth(g, c, w, t) {
  const lead = [], mid = [], back = [];
  c.forEach((p, i) => {
    const a = c[Math.max(0, i - 1)], b = c[Math.min(i + 1, c.length - 1)], q = (w * (0.62 + 0.38 * sin(p.x * 0.025 + t * 1.1))) / Math.max(0.01, Math.hypot(b.x - a.x, b.y - a.y)), nx = -(b.y - a.y) * q, ny = (b.x - a.x) * q;
    lead.push(pt(p.x - nx, p.y - ny));
    mid.push(pt(p.x + nx * 0.1, p.y + ny * 0.1));
    back.unshift(pt(p.x + nx, p.y + ny));
  });
  g.fill(lead.concat(back), hex(0xd9302c));
  g.fill(mid.concat(back), hex(0x9c1a28).fade(0.75));
  g.trace(lead, { w: 1.5, press: 0.02, dry: 0.5 }, hex(0xffa184).fade(0.85));
}

/// Paper lanterns, let go all together.
function lamps(g, t) {
  const d = new Dice(400);
  for (let i = 0; i < 18; i++) {
    const x0 = d.span(180, 2220), s = d.span(0.45, 1), age = t - d.span(0, 1.1), x = x0 + sin(age * 0.9 + x0) * 12, y = 690 - (age * 210 - age * age * 14) * s, a = sat(age * 2);
    if (age <= 0) continue;
    g.light(x, y, 74 * s, 84 * s, hex(0xff9a48).fade(0.42 * a));
    const o = loop([-17, -26, 0, -32, 17, -26, 23, -8, 17, 22, 0, 25, -17, 22, -23, -8].reduce((l, v, n, all) => (n % 2 ? l : [...l, pt(x + v * s, y + all[n + 1] * s)]), []), 4);
    g.wash(o, hex(0xf2773a).fade(a), hex(0xffe0a0).fade(a), y - 30 * s, y + 24 * s);
    g.light(x, y + 14 * s, 24 * s, 22 * s, hex(0xffe9a8).fade(0.5 * a));
  }
}
function petals(g, view, t, joy) {
  const d = new Dice(5);
  for (let i = 0; i < 60 + joy * 90; i++) {
    const v = d.span(26, 70), x0 = d.span(0, 2700), p = d.span(0, 6.28), y = ((t * v + d.span(0, 1100)) % 1080) - 40, x = ((x0 + y * d.span(0.2, 0.6) + sin(t * 0.9 + p) * 22) % 2700) - 100, s = d.span(2.2, 4.8), warm = d.roll(), turn = t * d.span(0.8, 2.4) + p;
    if (x < view.x - 40 || x > view.x + view.w + 40) continue;
    const { c } = g;
    c.save();
    c.translate(x, y);
    c.rotate(turn * 0.5);
    c.beginPath();
    c.ellipse(0, 0, s * 1.4, s * (0.25 + 0.6 * Math.abs(sin(turn))), 0, 0, 6.2832);
    c.fillStyle = mix(hex(0xffe9e4), hex(0xf27c8c), warm).fade(0.92);
    c.fill();
    c.restore();
  }
}

function brushed(g, view, words, done, k) {
  const n = words.length, size = Math.min(136, (view.w * 0.86) / (n * 1.14)), gap = size * 1.14, left = view.x + view.w / 2 - (gap * n) / 2;
  g.c.globalAlpha = k;
  [...words].forEach((ch, i) => {
    const u = sat(done * n - i), at = left + gap * i + (gap - size) / 2, y = view.y + Math.max(24, view.h * 0.06);
    if (u <= 0) return;
    write(g.c, ch, at + 4, y + 5, size, hex(0x3a1230).fade(0.7), u);
    write(g.c, ch, at, y, size, GOLD, u);
  });
  g.c.globalAlpha = 1;
}

/// Two halves of red silk with the double happiness between them. Each half takes one 喜 with it.
/// While the silk hangs still it is painted once, and after that only the brush moves.
function silk(g, { w, h }, open, done, hang = true) {
  const { c } = g, size = Math.min(230, w * 0.32);
  c.setTransform(g.s, 0, 0, g.s, 0, 0);
  for (const side of [-1, 1]) {
    c.save();
    if (side > 0) { c.translate(w, 0); c.scale(-1, 1); }
    // The top is pulled first and the hem follows.
    const top = (w / 2) * (1 - step(0, 0.9, open) * 1.06), low = (w / 2) * (1 - step(0.12, 1, open) * 1.06);
    const edge = (q, v) => lerp(top, low, v * v) * q + sin(q * 9 + v * 3) * 5 * step(0, 0.2, open) * v;
    if (hang) drape(g, w, h, side, edge);
    // its half of the character. The right one is written second.
    const at = edge(1, 0.5) - size * 0.56 - 16, u = side < 0 ? sat(done * 2) : sat(done * 2 - 1);
    if (side > 0) { c.translate(at + size * 0.56, 0); c.scale(-1, 1); } else c.translate(at, 0);
    c.scale(0.56, 1);
    if (u > 0) write(c, "喜", 0, h * 0.47 - size / 2, size, GOLD, u);
    c.restore();
  }
}

/// One half of the silk: its folds, its shade and its gold hem.
function drape(g, w, h, side, edge) {
  const folds = Math.max(5, Math.round(w / 150));
  const fold = (i) => (i + (i % folds ? 0.24 * sin(i * 2.3 + side) : 0)) / folds; // no two folds are quite the same
  for (let i = 0; i < folds; i++) {
    const a = fold(i), b = fold(i + 1), line = [];
    for (let v = 0; v <= 6; v++) line.push(pt(edge(a, v / 6), (h * v) / 6));
    for (let v = 6; v >= 0; v--) line.push(pt(edge(b, v / 6) + 1, (h * v) / 6));
    const p = edge(a, 0.5), q = Math.max(p + 0.5, edge(b, 0.5)), lit = 0.34 + 0.2 * sin(i * 1.7);
    const lag = edge(a, 1) - edge(a, 0), far = ((q - p) * h) / (h * h + lag * lag); // the shading leans with the fold
    g.blend(line, p, h / 2, p + h * far, h / 2 - lag * far, [[0, hex(0x7d1222)], [lit * 0.5, hex(0xa81d28)], [lit, hex(0xd93a31)], [lit + 0.12, hex(0xcb302d)], [0.86, hex(0x8f1626)], [1, hex(0x6b0f1e)]]);
  }
  g.blend([pt(-9, 0), ...Array.from({ length: 13 }, (_, v) => pt(edge(1, v / 12), (h * v) / 12)), pt(-9, h)], 0, 0, 0, h, [[0, hex(0x3a0a1c).fade(0.45)], [0.3, hex(0x3a0a1c).fade(0)], [0.7, hex(0x3a0a1c).fade(0)], [1, hex(0x3a0a1c).fade(0.4)]]);
  const hem = [];
  for (let v = 0; v <= 12; v++) hem.push(pt(edge(1, v / 12) - 7, (h * v) / 12));
  g.trace(hem, { w: 5, press: 0.001, dry: 0, tail: 0.8 }, hex(0xe2b050));
  g.trace(hem.map((q) => pt(q.x - 9, q.y)), { w: 1.4, press: 0.001, dry: 0, tail: 0.8 }, hex(0xe2b050).fade(0.8));
}
