// The heart: red silk, gathered where its two halves meet. The end of the opening, the icon and the mark beside the name
// all use this one. It sits around (0, 0), about 1.12 wide and 1 high, with y going down.
import { Sheet, curve, hex, loop, pt } from "./brush.js";
import { STROKES, write } from "./hanzi.js";

/// One half of the edge, from the dip at the top to the point at the bottom, as two curves.
const HALF = [[0, -0.31], [0.04, -0.43, 0.15, -0.5, 0.28, -0.5], [0.45, -0.5, 0.56, -0.37, 0.56, -0.2], [0.56, 0.08, 0.16, 0.27, 0, 0.48]];
const edge = (() => {
  const o = [];
  let [x, y] = HALF[0];
  for (const [a, b, c, d, e, f] of HALF.slice(1)) {
    for (let i = 0; i < 24; i++) { const t = i / 24, u = 1 - t, at = (p, q, r, s) => u * u * u * p + 3 * u * u * t * q + 3 * u * t * t * r + t * t * t * s; o.push(pt(at(x, a, c, e), at(y, b, d, f))); }
    [x, y] = [e, f];
  }
  return [...o, pt(x, y)];
})();
/// The whole edge, clockwise from the dip.
export const EDGE = [...edge, ...edge.slice(1, -1).reverse().map((p) => pt(-p.x, p.y))];

/// The same edge as one length of silk. It starts and ends in a tail, and the two cross below the point.
export const BAND = (() => {
  const low = EDGE.length / 2, line = [...curve([pt(0.2, 0.6), pt(0.12, 0.585), pt(0.05, 0.53), EDGE[low]], 8).slice(0, -1), ...EDGE.slice(low), ...EDGE.slice(0, low + 1), ...curve([EDGE[low], pt(-0.05, 0.53), pt(-0.13, 0.575), pt(-0.22, 0.57)], 8).slice(1)];
  const far = [0];
  line.forEach((p, i) => i && far.push(far[i - 1] + Math.hypot(p.x - line[i - 1].x, p.y - line[i - 1].y)));
  let j = 0;
  return Array.from({ length: 221 }, (_, i) => { // the same distance between any two points
    const at = (far.at(-1) * i) / 220;
    while (j < line.length - 2 && far[j + 1] < at) j++;
    const k = (at - far[j]) / (far[j + 1] - far[j]), p = line[j], q = line[j + 1];
    return pt(p.x + (q.x - p.x) * k, p.y + (q.y - p.y) * k);
  });
})();

/// A fold: a line that starts thin where the silk is gathered, swells, and runs out. `w` is its width in the middle.
function fold(points, w, lean = 0.6) {
  const c = curve(points.map(([x, y]) => pt(x, y)), 8), a = [], b = [];
  c.forEach((p, i) => {
    const u = i / (c.length - 1), q = c[Math.max(0, i - 1)], r = c[Math.min(c.length - 1, i + 1)], l = Math.hypot(r.x - q.x, r.y - q.y), k = (w * Math.sin(Math.PI * u ** lean)) / 2 / l;
    a.push(pt(p.x - (r.y - q.y) * k, p.y + (r.x - q.x) * k));
    b.unshift(pt(p.x + (r.y - q.y) * k, p.y - (r.x - q.x) * k));
  });
  return a.concat(b);
}
const DARK = hex(0x5e0a1e), LIGHT = hex(0xff8a62);
/// What gives the silk its shape, in the order it is painted: folds in shadow, then where the light falls on it.
export const FOLDS = [
  [fold([[0.01, -0.3], [-0.12, -0.34], [-0.3, -0.33], [-0.45, -0.2], [-0.5, -0.02]], 0.085), DARK.fade(0.26)],
  [fold([[0, -0.29], [-0.2, -0.24], [-0.36, -0.08], [-0.37, 0.12]], 0.1), DARK.fade(0.24)],
  [fold([[0, -0.28], [-0.1, -0.12], [-0.17, 0.08], [-0.15, 0.32]], 0.09), DARK.fade(0.22)],
  [fold([[0, -0.3], [0.05, -0.08], [0.02, 0.18], [0.02, 0.44]], 0.08), DARK.fade(0.28)],
  [fold([[0, -0.29], [0.16, -0.18], [0.25, 0.02], [0.2, 0.24]], 0.1), DARK.fade(0.24)],
  [fold([[0, -0.3], [0.2, -0.29], [0.4, -0.16], [0.44, 0.04]], 0.09), DARK.fade(0.28)],
  [fold([[0.02, -0.33], [0.14, -0.41], [0.31, -0.42], [0.47, -0.32], [0.53, -0.16]], 0.05), DARK.fade(0.2)],
  [fold([[-0.05, -0.38], [-0.15, -0.44], [-0.3, -0.44], [-0.44, -0.36], [-0.5, -0.22]], 0.06), LIGHT.fade(0.62)],
  [fold([[-0.02, -0.29], [-0.2, -0.29], [-0.38, -0.17], [-0.43, 0.02]], 0.045), LIGHT.fade(0.4)],
  [fold([[-0.01, -0.27], [-0.15, -0.17], [-0.26, 0.02], [-0.27, 0.2]], 0.045), LIGHT.fade(0.32)],
  [fold([[0, -0.27], [-0.03, -0.06], [-0.07, 0.16], [-0.05, 0.4]], 0.04), LIGHT.fade(0.3)],
  [fold([[0.01, -0.28], [0.1, -0.12], [0.14, 0.08], [0.1, 0.3]], 0.04), LIGHT.fade(0.3)],
  [fold([[0.01, -0.3], [0.19, -0.23], [0.33, -0.06], [0.33, 0.14]], 0.045), LIGHT.fade(0.32)],
  [fold([[0.03, -0.31], [0.17, -0.37], [0.35, -0.32], [0.47, -0.16], [0.49, 0]], 0.045), LIGHT.fade(0.4)],
];
export const SILK = [[0, hex(0xee4a36)], [0.45, hex(0xd42f2d)], [1, hex(0x9c1528)]];
/// The gold hem, a little inside the edge.
export const HEM = EDGE.map((p) => pt(p.x * 0.955, (p.y + 0.02) * 0.95 - 0.02)), GOLD = hex(0xf0bf62);

/// The knot that gathers it, painted last.
const lump = (x, y, w, h) => loop([[-0.7, -0.75], [0, -1], [0.7, -0.75], [1, 0], [0.75, 0.75], [0, 1], [-0.75, 0.75], [-1, 0]].map(([a, b]) => pt(x + a * w, y + b * h)), 4);
export const KNOT = [
  [lump(0, -0.292, 0.036, 0.047), hex(0x6d0c20)],
  [lump(-0.001, -0.294, 0.031, 0.042), hex(0xd8332d)],
  [fold([[0.024, -0.318], [0.029, -0.292], [0.014, -0.258], [-0.012, -0.252]], 0.018), DARK.fade(0.4)],
  [fold([[-0.018, -0.268], [-0.026, -0.296], [-0.016, -0.32], [0.004, -0.33]], 0.013), LIGHT.fade(0.85)],
];
export const knot = (g, x, y, size) => KNOT.forEach(([shape, ink]) => g.fill(shape.map((p) => pt(x + p.x * size, y + p.y * size)), ink));

/// Paints the silk on a sheet, `size` high, around (`x`, `y`).
export function silkHeart(g, x, y, size) {
  const on = (p) => pt(x + p.x * size, y + p.y * size), edge = EDGE.map(on);
  g.blend(edge, x - size * 0.35, y - size * 0.5, x + size * 0.15, y + size * 0.5, SILK);
  g.within(edge);
  for (const [shape, ink] of FOLDS) g.fill(shape.map(on), ink);
  g.path(HEM.map(on));
  g.c.strokeStyle = GOLD;
  g.c.lineWidth = size * 0.007;
  g.c.stroke();
  g.open();
}
/// Where 拉拉 stands on it: two squares side by side, as parts of its size.
export const WORDS = { x: [-0.385, 0.005], y: -0.245, size: 0.38 };
/// Writes them. `done` is how far the brush is, for each of the two.
export function lala(c, x, y, size, done = [1, 1]) {
  WORDS.x.forEach((at, i) => {
    if (done[i] <= 0) return;
    write(c, "拉", x + at * size + size * 0.009, y + WORDS.y * size + size * 0.009, WORDS.size * size, hex(0x4a0a18), done[i]);
    write(c, "拉", x + at * size, y + WORDS.y * size, WORDS.size * size, hex(0xffe7b0), done[i]);
  });
}
/// The heart beside the name: the small icon.
export const mark = (() => {
  const d = (l) => `M${l.filter((_, i) => i % 2 === 0).map((p) => `${(p.x * 100).toFixed(1)} ${(p.y * 100).toFixed(1)}`).join("L")}Z`, [light, ink] = FOLDS[7];
  return `<svg viewBox="-57 -52 114 102" aria-hidden="true"><linearGradient id="mark" x1=".2" y1="0" x2=".6" y2="1">${SILK.map(([o, i]) => `<stop offset="${o}" stop-color="rgb(${[i.r, i.g, i.b].map(Math.round)})"/>`).join("")}</linearGradient><path d="${d(EDGE)}" fill="url(#mark)"/><path d="${d(light)}" fill="rgb(${[ink.r, ink.g, ink.b].map(Math.round)})" fill-opacity="${ink.a}"/></svg>`;
})();
/// 拉拉 in a line of text, for computers without a Chinese font.
export const written = `<svg class="han" role="img" aria-label="拉拉" viewBox="0 0 2000 1024">${[0, 980].map((x) => `<g transform="translate(${x} 900) scale(1 -1)">${STROKES["拉"].map(([d]) => `<path d="${d}"/>`).join("")}</g>`).join("")}</svg>`;
/// The whole heart as a picture of its own.
export function big(el) {
  const g = new Sheet(236, 208, Math.max(2, devicePixelRatio), 0, 0, el);
  silkHeart(g, 118, 104, 204);
  knot(g, 118, 104, 204);
  lala(g.c, 118, 104, 204);
}
