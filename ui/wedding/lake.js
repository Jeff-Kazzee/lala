// The place: a lake at dusk, mountains in mineral blue and green, a pavilion, and a bridge that turns nine times.
// Laid out as a handscroll, `WIDE` by `HIGH` units. Ported from Red Silk.
import { Bones, Dice, Sheet, cos, curve, hex, lerp, loop, mix, oval, pt, sin, step } from "./brush.js";

export const WIDE = 2400,
  HIGH = 1000,
  SHORE = 566,
  DECK = 838;

class Page extends Bones {
  constructor(x = 0, y = 0, s = 1) {
    super();
    Object.assign(this, { x, y, s });
  }
  at(x, y) {
    return pt(this.x + x * this.s, this.y + y * this.s);
  }
}
const ink = () => hex(0x231a33);

/// Colour of the evening at height `y`.
const EVENING = [
  [0, 0x35406a],
  [150, 0x5f5b86],
  [300, 0xa9728b],
  [420, 0xe39a83],
  [505, 0xf5c592],
  [566, 0xfbe3b6],
];
function sky(y) {
  const i = Math.max(
      1,
      EVENING.findIndex(([at]) => y < at),
    ),
    [a, p] = EVENING[i - 1],
    [b, q] = EVENING[i];
  return y >= SHORE ? hex(0xfbe3b6) : mix(hex(p), hex(q), step(a, b, y));
}

/// Sky, moon and the furthest hills. It moves more slowly than the rest.
export function far(g) {
  const p = new Page();
  g.blend(
    p.all([0, 0, WIDE, 0, WIDE, HIGH, 0, HIGH]),
    0,
    0,
    0,
    SHORE,
    Array.from({ length: 25 }, (_, i) => [i / 24, sky((i / 24) * SHORE)]),
  );
  const d = new Dice(12);
  // long brushed clouds
  for (let i = 0; i < 46; i++) {
    const y = d.span(40, 470);
    const x = d.span(-200, WIDE);
    const w = d.span(220, 640);
    const ink = mix(hex(0xffd9a8), hex(0xf08a7c), d.roll()).fade(0.05 + (0.12 * y) / 470);
    p.line(g, [x, y, x + w * 0.3, y - d.span(4, 16), x + w * 0.7, y + d.span(-8, 10), x + w, y - 4], d.span(5, 20), ink);
  }
  // moon
  p.glow(g, 1560, 178, 330, hex(0xffe9bd).fade(0.42));
  p.glow(g, 1560, 178, 130, hex(0xfff3d2).fade(0.6));
  p.dot(g, 1560, 178, 62, hex(0xfff2d0));
  p.glow(g, 1544, 164, 40, hex(0xffffff).fade(0.6));
  p.glow(g, 1584, 196, 26, hex(0xe9cfa2).fade(0.55));
  p.glow(g, 1552, 206, 16, hex(0xe9cfa2).fade(0.5));
  // the far range: only a breath of colour
  for (let i = 0; i < 13; i++) {
    const x = -120 + i * 200 + d.span(-50, 50);
    const h = d.span(90, 220);
    const w = d.span(260, 420);
    const o = p.shape([x, SHORE + 30, x + w * 0.16, SHORE - h * 0.5, x + w * 0.32, SHORE - h * 0.94, x + w * 0.46, SHORE - h, x + w * 0.62, SHORE - h * 0.72, x + w * 0.84, SHORE - h * 0.34, x + w, SHORE + 30]);
    const c = mix(hex(0x6d6f9c), hex(0xa07c98), d.roll());
    g.wash(o, c.fade(0.62), c.fade(0), SHORE - h, SHORE - 10);
    p.line(g, [x + w * 0.1, SHORE - h * 0.36, x + w * 0.24, SHORE - h * 0.8, x + w * 0.46, SHORE - h, x + w * 0.62, SHORE - h * 0.72, x + w * 0.84, SHORE - h * 0.34], 1.6, ink().fade(0.24));
  }
  for (let i = 0; i < 9; i++) {
    const c = p.at(i * 310, SHORE - 14 + d.span(-20, 10));
    g.glow(c.x, c.y, 380, hex(0xfdeccb).fade(0.6), 46);
  }
}

/// One buttress of a mountain: a rounded column of rock, folded and outlined in gold.
function rock(g, d, x, base, w, h, folds, cool) {
  const p = new Page();
  const top = base - h;
  const j = w * 0.03;
  const o = p.all([
    x - w * 0.05,
    base + 8,
    x + w * 0.04 + d.span(-j, j),
    base - h * 0.34,
    x + w * 0.09 + d.span(-j, j),
    base - h * 0.68,
    x + w * 0.2 + d.span(-j, j),
    top + h * 0.1,
    x + w * 0.38,
    top + h * 0.012,
    x + w * 0.56,
    top,
    x + w * 0.75,
    top + h * 0.075,
    x + w * 0.88 + d.span(-j, j),
    base - h * 0.64,
    x + w * 0.95 + d.span(-j, j),
    base - h * 0.3,
    x + w * 1.06,
    base + 8,
  ]);
  const c = curve(o, 6);
  const blue = mix(hex(0x1f5f97), hex(0x2a7f8f), cool);
  const jade = mix(hex(0x2f9a92), hex(0x4fa77e), cool);
  const clay = hex(0xd9b27c);
  const down = Array.from({ length: 13 }, (_, i) => {
    const t = i / 12;
    return [t, (t < 0.34 ? mix(blue, jade, t / 0.34) : mix(jade, clay, (t - 0.34) / 0.5)).fade(1 - step(0.84, 1, t))];
  });
  g.blend(c, 0, top, 0, base, down);
  // the lit side and the shaded side, only where there is already rock
  g.c.globalCompositeOperation = "source-atop";
  g.blend(
    c,
    x,
    0,
    x + w,
    0,
    [0, 0.125, 0.25, 0.375, 0.5, 0.7, 0.85, 1].map((q) => [q, q < 0.5 ? hex(0x1c3566).fade(0.28 * step(0.5, 0, q)) : hex(0xffd9a2).fade(0.14 * step(0.4, 1, q))]),
  );
  g.c.globalCompositeOperation = "source-over";
  const n = c.length;
  g.within(c);
  for (let i = 1; i < folds + 1; i++) {
    const t = i / (folds + 1) + d.span(-0.05, 0.05);
    const start = d.span(0.02, 0.16);
    const stop = d.span(0.5, 0.92);
    const path = [];
    for (let q = 0; q < 6; q++) {
      const v = lerp(1 - start, 1 - stop, q / 5);
      const a = c[Math.floor(v * (n / 2))];
      const b = c[n - 1 - Math.floor(v * (n / 2))];
      const u = t + sin(q * 1.3 + i) * 0.03;
      path.push(lerp(a.x, b.x, u));
      path.push(lerp(a.y, b.y, u));
    }
    p.line(g, path, w * d.span(0.07, 0.15), i % 2 === 0 ? hex(0xa9ecd2).fade(0.3) : hex(0x173f74).fade(0.36));
    p.line(g, path, d.span(1, 2), ink().fade(0.5));
  }
  // moss dots
  for (let i = 0; i < Math.floor(w * 0.16); i++) {
    const q = c[Math.floor(d.span(0.26, 0.76) * n)];
    p.dot(g, q.x + d.span(-6, 6), q.y + d.span(2, 14), d.span(1.2, 2.8), hex(0x123b46).fade(0.75));
  }
  g.open();
  g.trace(c.slice(2, n - 2), { w: 3, press: 0.3, dry: 0.7 }, ink().fade(0.7));
  const gold = [];
  for (const q of c.slice(n >> 2, (n * 3) >> 2)) {
    gold.push(pt(q.x + 1.2, q.y + 2.6));
  }
  g.trace(gold, { w: 1.5, press: 0.3, dry: 0.5 }, hex(0xf1c667).fade(0.85));
}
function mountain(g, d, x, base, w, h, cool) {
  rock(g, d, x + w * 0.48, base, w * 0.5, h * 0.64, 4, cool);
  rock(g, d, x - w * 0.04, base, w * 0.5, h * 0.76, 4, cool);
  rock(g, d, x + w * 0.22, base, w * 0.54, h, 5, cool);
  rock(g, d, x + w * 0.6, base, w * 0.44, h * 0.42, 3, cool);
  rock(g, d, x - w * 0.12, base, w * 0.4, h * 0.36, 3, cool);
}

/// A leaning pine with flat pads of needles.
function pine(g, d, x, y, h, lean) {
  const p = new Page(x, y, h);
  const bark = hex(0x4a2c33);
  p.line(g, [0, 0.02, lean * 0.08, -0.3, lean * -0.05, -0.6, lean * 0.13, -0.96], 0.075, bark);
  for (const q of [
    [0.13, 0.96, 0.3],
    [-0.2, 0.76, 0.28],
    [0.3, 0.66, 0.3],
    [-0.3, 0.5, 0.25],
    [0.26, 0.4, 0.22],
  ]) {
    const cx = lean * q[0];
    const cy = -q[1];
    p.line(g, [lean * 0.02, cy * 0.94, cx, cy + q[2] * 0.12], 0.03, bark);
    const c = p.at(cx, cy);
    g.fill(oval(c.x, c.y, q[2] * h, q[2] * 0.3 * h), hex(0x1f5f5c).fade(0.85));
    for (let i = 0; i < 34; i++) {
      const t = d.span(-1, 1);
      const a = -1.5708 + t * 0.9 + d.span(-0.25, 0.25);
      const l = q[2] * d.span(0.22, 0.42);
      const bx = cx + t * q[2];
      const by = cy + q[2] * 0.08 * (1 - t * t);
      p.line(g, [bx, by, bx + cos(a) * l, by + sin(a) * l * 0.9], Math.max(0.014, 1 / h), mix(hex(0x123f42), hex(0x4b9a7c), d.roll() * d.roll()));
    }
  }
}

/// The blue-green mountains, with mist between them, in steps to run one after another.
export function hills(g) {
  const d = new Dice(77),
    base = SHORE + 6,
    p = new Page();
  const peaks = [[-60, 330, 330, 0.2], [210, 300, 440, 0], [470, 270, 290, 0.5], [700, 220, 170, 0.8], [1470, 240, 190, 0.8], [1700, 290, 320, 0.4], [1940, 330, 470, 0.1], [2220, 300, 340, 0.3]];
  const pines = [[330, 146, 62, -1], [404, 176, 48, 1], [236, 250, 44, -1], [596, 296, 46, 1], [60, 252, 50, 1], [2060, 118, 64, 1], [2150, 160, 46, -1], [1836, 268, 48, 1], [1970, 226, 44, -1], [2360, 246, 50, -1]];
  return [
    ...peaks.map(([x, w, h, cool]) => () => mountain(g, d, x, base, w, h, cool)),
    () => pines.forEach((q) => pine(g, d, ...q)),
    () => {
      // a thread of falling water
      for (let i = 0; i < 7; i++) p.line(g, [2106 + i * 2.6, 236, 2108 + i * 2.6, 330, 2104 + i * 3.4, 430, 2106 + i * 4.2, 548], 2.4, hex(0xfffaf0).fade(0.6));
      for (const [x, y, w, h] of [[300, 520, 520, 40], [820, 548, 420, 34], [1560, 548, 420, 32], [2120, 520, 480, 44], [150, 400, 260, 24], [1960, 410, 260, 24]]) g.glow(x, y, w, hex(0xfde9c6).fade(0.85), h);
    },
  ];
}

function roof(g, p, w, h, y) {
  const o = p.all([
    -w,
    y - 26,
    -w * 0.86,
    y - 14,
    -w * 0.62,
    y - h * 0.36,
    -w * 0.42,
    y - h * 0.78,
    -w * 0.33,
    y - h,
    w * 0.33,
    y - h,
    w * 0.42,
    y - h * 0.78,
    w * 0.62,
    y - h * 0.36,
    w * 0.86,
    y - 14,
    w,
    y - 26,
    w * 0.86,
    y + 6,
    w * 0.45,
    y + 10,
    0,
    y + 11,
    -w * 0.45,
    y + 10,
    -w * 0.86,
    y + 6,
  ]);
  g.wash(o, hex(0x1c6478), hex(0x2f9c8c), p.at(0, y - h).y, p.at(0, y).y);
  g.within(o);
  for (let i = 0; i < 33; i++) {
    const t = i / 16 - 1;
    p.line(g, [t * w * 0.33, y - h, t * w * 0.5, y - h * 0.5, t * w * 0.94, y + 8], 2.6, ink().fade(0.4));
    p.line(g, [t * w * 0.33 + 3, y - h, t * w * 0.5 + 3.4, y - h * 0.5, t * w * 0.94 + 5, y + 8], 1.5, hex(0xa6ead4).fade(0.36));
  }
  g.open();
  for (let i = 0; i < 30; i++) {
    const t = i / 14.5 - 1;
    p.dot(g, t * w * 0.84, y + 7 - Math.abs(t * t * t) * 9, 3, hex(0xe2b050));
  }
  p.line(g, [-w, y - 27, -w * 0.8, y - 2, -w * 0.4, y + 11, 0, y + 12, w * 0.4, y + 11, w * 0.8, y - 2, w, y - 27], 4.6, ink().fade(0.9));
  p.line(g, [-w * 0.98, y - 27, -w * 0.8, y - 5, -w * 0.4, y + 8, 0, y + 9, w * 0.4, y + 8, w * 0.8, y - 5, w * 0.98, y - 27], 1.4, hex(0xf1c667));
  p.even(g, [-w * 0.36, y - h + 1, 0, y - h - 3, w * 0.36, y - h + 1], 8, ink());
  p.even(g, [-w * 0.35, y - h - 1, 0, y - h - 5, w * 0.35, y - h - 1], 2, hex(0xe2b050));
  for (const s of [-1, 1]) {
    p.line(g, [s * w * 0.35, y - h + 2, s * w * 0.39, y - h - 14, s * w * 0.35, y - h - 22], 5, ink());
    p.line(g, [s * w * 0.35, y - h + 1, s * w * 0.5, y - h * 0.56, s * w * 0.76, y - h * 0.16, s * w, y - 27], 5, ink().fade(0.92));
    p.line(g, [s * w * 0.35, y - h - 1, s * w * 0.5, y - h * 0.58, s * w * 0.76, y - h * 0.19, s * w * 0.99, y - 30], 1.4, hex(0xf1c667));
  }
}
/// A round paper lantern.
function lantern(g, x, y, k) {
  const p = new Page(x, y, k);
  p.glow(g, 0, 0, 58, hex(0xff9a4a).fade(0.55));
  p.even(g, [0, -34, 0, -18], 1.2, ink());
  const o = p.shape([-9, -15, -20, -7, -22, 2, -17, 11, -9, 16, 9, 16, 17, 11, 22, 2, 20, -7, 9, -15]);
  g.wash(o, hex(0xf7543a), hex(0xd22c2a), p.at(0, -16).y, p.at(0, 16).y);
  p.glow(g, 0, 2, 17, hex(0xffd382).fade(0.95));
  for (let i = 0; i < 5; i++) {
    const q = i - 2;
    p.line(g, [q * 4, -15, q * 10.2, 1, q * 4, 16], 0.9, hex(0x8d1b22).fade(0.7));
  }
  p.box(g, -10, -18, 20, 4, hex(0xe2b050));
  p.box(g, -10, 15, 20, 4, hex(0xe2b050));
  for (let i = 0; i < 5; i++) {
    const q = i - 2;
    p.line(g, [q * 1.6, 19, q * 2, 40], 1.3, hex(0xd2362f));
  }
}

/// The pavilion, two roofs high, lit from inside.
export function hall(g) {
  const p = new Page(1184, 646, 0.98);
  const red = hex(0xb42a2c);
  const deep = hex(0x7c1d2c);
  const gold = hex(0xe2b050);
  for (const x of [-214, -140, -66, 66, 140, 214]) {
    p.even(g, [x, 0, x, 26], 11, deep);
  }
  p.glow(g, 0, -90, 330, hex(0xffc06a).fade(0.42));
  // lower room
  g.wash(p.all([-190, -150, 190, -150, 190, -8, -190, -8]), hex(0xf39a4c), hex(0xffdf9c), p.at(0, -150).y, p.at(0, -8).y);
  // lattice screens each side of a moon gate
  for (const s of [-1, 1]) {
    for (let i = 0; i < 2; i++) {
      const x = s * (86 + i * 54);
      p.box(g, x - 23, -132, 46, 124, deep.fade(0.35));
      for (let q = 0; q < 6; q++) {
        const v = q * 9;
        p.even(g, [x - 22 + v, -132, x - 22 + v, -8], 1.7, deep);
        p.even(g, [x - 23, -130 + v * 2.5, x + 23, -130 + v * 2.5], 1.7, deep);
      }
    }
  }
  const gate = p.at(0, -72);
  g.fill(oval(gate.x, gate.y, 62, 62), deep);
  g.fill(oval(gate.x, gate.y, 55, 55), gold);
  g.fill(oval(gate.x, gate.y, 52, 52), hex(0xffe9b4));
  g.glow(gate.x, gate.y, 60, hex(0xfffbe6).fade(0.8));
  // columns, beams, floor
  for (const x of [-190, -112, -60, 60, 112, 190]) {
    p.even(g, [x, -156, x, -4], 10, red);
    p.even(g, [x - 2.6, -156, x - 2.6, -4], 2, hex(0xe86a52).fade(0.7));
  }
  p.box(g, -204, -168, 408, 20, hex(0x1f6f78));
  for (let i = 0; i < 17; i++) {
    const x = -192 + i * 24;
    p.dot(g, x, -158, 5, gold);
    p.dot(g, x, -158, 2.6, red);
  }
  p.even(g, [-204, -148, 204, -148], 2.6, gold);
  p.box(g, -232, -10, 464, 14, hex(0x8f3a30));
  p.even(g, [-234, -10, 234, -10], 3, hex(0xd9774e));
  p.even(g, [-234, 5, 234, 5], 3, ink().fade(0.8));
  for (const s of [-1, 1]) {
    for (let i = 0; i < 4; i++) {
      const x = s * (72 + i * 50);
      p.even(g, [x, -44, x, -10], 4.4, red);
      p.dot(g, x, -46, 3.6, gold);
    }
    p.even(g, [s * 70, -38, s * 226, -38], 3.4, red);
    p.even(g, [s * 70, -24, s * 226, -24], 2.4, red);
  }
  roof(g, p, 286, 92, -162);
  // upper room
  g.wash(p.all([-92, -312, 92, -312, 92, -248, -92, -248]), hex(0xf39a4c), hex(0xffd68c), p.at(0, -312).y, p.at(0, -248).y);
  for (let i = 0; i < 19; i++) {
    const x = -90 + i * 10;
    p.even(g, [x, -308, x, -250], 1.5, deep);
  }
  for (let i = 0; i < 4; i++) {
    p.even(g, [-92, -302 + i * 14, 92, -302 + i * 14], 1.5, deep);
  }
  for (const x of [-92, -46, 46, 92]) {
    p.even(g, [x, -316, x, -250], 7.6, red);
  }
  p.box(g, -112, -262, 224, 5, red);
  for (let i = 0; i < 15; i++) {
    p.even(g, [-108 + i * 15.4, -262, -108 + i * 15.4, -248], 2.4, red);
  }
  p.box(g, -102, -326, 204, 14, hex(0x1f6f78));
  for (let i = 0; i < 9; i++) {
    p.dot(g, -92 + i * 23, -319, 3.8, gold);
  }
  roof(g, p, 176, 84, -322);
  p.dot(g, 0, -420, 9, gold);
  p.even(g, [0, -412, 0, -404], 8, gold);
  g.fill(p.shape([-6, -424, 0, -446, 6, -424, 0, -418]), gold);
  // red silk swagged under the eaves
  for (const q of [
    [-190, -95],
    [-95, 0],
    [0, 95],
    [95, 190],
  ]) {
    const m = (q[0] + q[1]) * 0.5;
    g.wash(p.shape([q[0], -150, m, -142, q[1], -150, q[1] - 12, -138, m, -116, q[0] + 12, -138]), hex(0xe0463a), hex(0xa31c2a), p.at(0, -150).y, p.at(0, -116).y);
    p.line(g, [q[0] + 8, -144, m, -127, q[1] - 8, -144], 1.6, hex(0xff9a78).fade(0.7));
  }
  for (const x of [-268, 268]) {
    lantern(g, p.x + x * p.s, p.y - 146 * p.s, 0.95);
  }
  for (const x of [-164, 164]) {
    lantern(g, p.x + x * p.s, p.y - 306 * p.s, 0.7);
  }
}

/// Height of the bridge at `x`. It turns nine times, so it steps toward you and away.
export function deck(x) {
  const t = (x + 420) / 172;
  const i = Math.floor(t);
  const f = t - i;
  const a = i % 2 === 0 ? -9 : 9;
  return DECK - 26 + lerp(a, -a, step(0.86, 1, f));
}
export function bridge(g) {
  const p = new Page();
  const wood = hex(0x9a4334);
  const pale = hex(0xd98a5c);
  const red = hex(0xb42a2c);
  const gold = hex(0xe2b050);
  const back = [];
  const front = [];
  let x = -20;
  while (x <= WIDE + 20) {
    back.push(x);
    back.push(deck(x) - 20);
    front.push(x);
    front.push(deck(x) + 20);
    x += 6;
  }
  // posts in the water
  x = 20;
  while (x < WIDE) {
    p.even(g, [x, deck(x) + 20, x, DECK + 46], 9, hex(0x5c2630));
    x += 86;
  }
  // the far rail
  x = 6;
  while (x < WIDE) {
    const y = deck(x) - 20;
    p.even(g, [x, y - 74, x, y + 2], 7, red);
    p.even(g, [x - 1.8, y - 74, x - 1.8, y + 2], 1.4, hex(0xef7a5e).fade(0.7));
    p.dot(g, x, y - 79, 5.6, gold);
    x += 57.33;
  }
  for (const q of [-66, -44, -10]) {
    const r = [];
    for (let i = 0; i < back.length / 2; i++) {
      r.push(p.at(back[i * 2], back[i * 2 + 1] + q));
    }
    g.trace(r, { w: 4.4, press: 0.001, dry: 0.05, tail: 0.8 }, red);
  }
  x = 6;
  while (x < WIDE) {
    for (let i = 1; i < 6; i++) {
      const v = x + i * 9.55;
      p.even(g, [v, deck(v) - 64, v, deck(v) - 31], 1.8, hex(0x8f1f2c));
    }
    x += 57.33;
  }
  // planks
  const o = [];
  for (let i = 0; i < back.length / 2; i++) {
    o.push(p.at(back[i * 2], back[i * 2 + 1]));
  }
  for (let i = 0; i < front.length / 2; i++) {
    const j = front.length / 2 - 1 - i;
    o.push(p.at(front[j * 2], front[j * 2 + 1]));
  }
  g.wash(o, wood, pale, DECK - 54, DECK + 4);
  g.within(o);
  const d = new Dice(9);
  x = -10;
  while (x < WIDE) {
    p.line(g, [x - 3, deck(x) - 22, x + 3, deck(x) + 22], d.span(1, 2), ink().fade(d.span(0.3, 0.6)));
    x += d.span(9, 15);
  }
  g.open();
  // front edge
  const e = [];
  for (let i = 0; i < front.length / 2; i++) {
    e.push(p.at(front[i * 2], front[i * 2 + 1] + 6));
  }
  g.trace(e, { w: 12, press: 0.001, dry: 0, tail: 0.88 }, hex(0x742a30));
  const e2 = [];
  for (const q of e) {
    e2.push(pt(q.x, q.y - 6.4));
  }
  g.trace(e2, { w: 2, press: 0.001, dry: 0.2, tail: 0.6 }, hex(0xf4b47c));
  shores(g);
}

/// A plum tree in flower at one end, and a rock with a pine at the other.
function shores(g) {
  const d = new Dice(31);
  const p = new Page();
  const bark = hex(0x3a2230);
  rock(g, d, -70, 900, 210, 180, 4, 0.6);
  rock(g, d, 60, 906, 150, 96, 3, 0.8);
  p.line(g, [40, 780, 74, 690, 60, 600, 118, 520, 126, 420], 30, bark);
  p.line(g, [66, 640, 130, 590, 200, 580, 268, 536], 14, bark);
  p.line(g, [100, 540, 60, 480, 10, 450], 15, bark);
  p.line(g, [122, 470, 186, 430, 240, 436, 300, 400], 9, bark);
  p.line(g, [124, 440, 110, 370, 140, 310], 8, bark);
  p.line(g, [190, 582, 220, 620, 262, 630], 6, bark);
  const limbs = [
    [130, 590, 268, 536],
    [60, 480, 0, 446],
    [150, 446, 300, 400],
    [118, 420, 140, 306],
    [190, 582, 264, 632],
    [80, 560, 126, 420],
    [220, 560, 286, 520],
  ];
  for (let i = 0; i < 150; i++) {
    const l = limbs[Math.floor(d.roll() * 7)];
    const t = d.roll();
    const bx = lerp(l[0], l[2], t) + d.span(-20, 20);
    const by = lerp(l[1], l[3], t) + d.span(-18, 18);
    const br = d.span(4, 9);
    blossom(g, d, bx, by, br);
  }
  rock(g, d, 2210, 904, 170, 130, 4, 0.5);
  rock(g, d, 2290, 910, 190, 210, 5, 0.3);
  pine(g, d, 2330, 720, 300, -1);
}
function blossom(g, d, x, y, r) {
  const p = new Page(x, y, r);
  const a0 = d.span(0, 6.28);
  const c = mix(hex(0xfff1ea), hex(0xf0788a), d.roll());
  for (let k = 0; k < 5; k++) {
    const a = a0 + k * 1.2566;
    p.dot(g, cos(a) * 0.62, sin(a) * 0.62, 0.52, c);
  }
  p.dot(g, 0, 0, 0.3, hex(0xc33a4e));
  for (let k = 0; k < 5; k++) {
    const a = a0 + 0.6 + k * 1.2566;
    p.dot(g, cos(a) * 0.4, sin(a) * 0.4, 0.09, hex(0xf5c95a));
  }
}

/// The lake, already holding the reflections of everything that stands still.
export function lake(g, hills, hall, bridge) {
  const p = new Page();
  g.blend(
    p.all([0, SHORE - 4, WIDE, SHORE - 4, WIDE, HIGH, 0, HIGH]),
    0,
    SHORE,
    0,
    HIGH,
    Array.from({ length: 13 }, (_, i) => [i / 12, mix(sky(SHORE - (i / 12) * 470), hex(0x23486a), 0.16 + (i / 12) * 0.42)]),
  );
  g.mirror(hills, SHORE, 400, 0.62);
  const d = new Dice(3);
  g.mirror(hall, 646 + 24, 440, 0.72);
  // long brushed ripples
  for (let i = 0; i < 260; i++) {
    const t = d.roll() * d.roll();
    const y = SHORE + 6 + t * 424;
    const l = lerp(50, 300, t) * d.span(0.5, 1.3);
    const x = d.span(-60, WIDE);
    const c = d.roll() < 0.5 ? hex(0xffe3b4) : hex(0x1f3d66);
    p.line(g, [x, y, x + l * 0.3, y + d.span(-2, 2), x + l * 0.66, y + d.span(-2, 2), x + l, y], lerp(1, 2.6, t), c.fade(d.span(0.1, 0.34)));
  }
  g.mirror(bridge, DECK + 24, 150, 0.6);
}
