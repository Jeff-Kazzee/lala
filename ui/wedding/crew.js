// The women at work: small pictures of them for the boats at the top of the window.
import { Sheet } from "./brush.js";
import { LOOKS, Rig, paint, scarf } from "./women.js";

/// Who does what. The first look, with the crown, is the lead's. Everyone else takes the next one that is free.
const PARTS = new Map([["Builder", 1], ["Checker", 2], ["Scout", 3], ["Skeptic", 4]]);
export function part(role, taken) {
  const own = PARTS.get(role);
  if (own && !taken.includes(own)) return own;
  for (let n = 5; n < LOOKS.length; n++) if (!taken.includes(n)) return n;
  return own ?? 5;
}

const done = new Map();
/// One woman as an SVG image, `s` times her size, with her feet at (`x`, `y`). She faces right, or left with `dir` -1.
export function her(look, x, y, s, dir = 1) {
  const key = look + " " + dir;
  if (!done.has(key)) {
    const g = new Sheet(250, 312, 0.6, -125, -296), r = new Rig(0, 0, 1, dir);
    scarf(g, r, LOOKS[look], 0.2);
    paint(g, r, LOOKS[look], [1, 2, 0, 3, 1, 4, 0, 2]);
    done.set(key, g.el.toDataURL());
  }
  return `<image href="${done.get(key)}" x="${x - 125 * s}" y="${y - 296 * s}" width="${250 * s}" height="${312 * s}"/>`;
}
/// Where her hand is, for the silk.
export const hand = (x, y, s, dir = 1) => [x + 47 * s * dir, y - 141 * s];
