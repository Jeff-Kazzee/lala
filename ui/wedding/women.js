// The women. Each is drawn from the same bones with her own colours, hair and token. Ported from Red Silk.
// Units: feet at (0, 0), about 270 units tall, facing right. `Rig` turns, scales and bows her.
import { Bones, cos, curve, hex, lerp, loop, mix, oval, pt, sin, step } from "./brush.js";

/// The first nine are Red Silk's own. The first of all wears the crown and leads.
export const LOOKS = [
  { coat: 0xb8232b, skirt: 0xe0b24e, trim: 0x1f6f78, scarf: 0xf2d9a0, hair: "Crown", token: "Lantern", weave: "Medal" },
  { coat: 0xa51f33, skirt: 0x2c3c5e, trim: 0xd9a441, scarf: 0x8fb3c9, hair: "High", token: "Brush", weave: "Cloud" },
  { coat: 0xc93a2c, skirt: 0x9fc4bd, trim: 0x21566b, scarf: 0xd8ebe2, hair: "Rings", token: "Mirror", weave: "Flower" },
  { coat: 0xbd2b30, skirt: 0xf1e6d2, trim: 0x2a2733, scarf: 0xf6efe2, hair: "Coil", token: "Feather", weave: "Lattice" },
  { coat: 0x8f1d30, skirt: 0x6d7f7a, trim: 0xc9973f, scarf: 0xa9bdb0, hair: "Fallen", token: "Stone", weave: "Medal" },
  { coat: 0xc2402c, skirt: 0x5d8a57, trim: 0x274f3d, scarf: 0xdce3b4, hair: "High", token: "Cup", weave: "Flower" },
  { coat: 0xb52a3c, skirt: 0xa9b7dc, trim: 0x4a4f8a, scarf: 0xe6e4f5, hair: "Rings", token: "Fan", weave: "Cloud" },
  { coat: 0xd04a2a, skirt: 0xe58a5a, trim: 0x1f6f78, scarf: 0xffd9b8, hair: "Fallen", token: "Carp", weave: "Lattice" },
  { coat: 0xae1f2b, skirt: 0x7b2f5b, trim: 0xe0b24e, scarf: 0xf0b7bd, hair: "Coil", token: "Ball", weave: "Flower" },
  { coat: 0xb8332b, skirt: 0x8c6fa8, trim: 0x2a6f62, scarf: 0xe9dcf2, hair: "Rings", token: "Lantern", weave: "Lattice" },
  { coat: 0x9c1f36, skirt: 0xe7c98f, trim: 0x35508a, scarf: 0xf4e7c8, hair: "Coil", token: "Cup", weave: "Cloud" },
  { coat: 0xc4352f, skirt: 0x4d7f8f, trim: 0xd9a441, scarf: 0xcfe3e6, hair: "High", token: "Fan", weave: "Medal" },
  { coat: 0xad2738, skirt: 0xd7a3a0, trim: 0x274f3d, scarf: 0xf7dcd8, hair: "Fallen", token: "Brush", weave: "Flower" },
  { coat: 0xcb4430, skirt: 0x3f4f77, trim: 0xe0b24e, scarf: 0xb9c8e4, hair: "Rings", token: "Ball", weave: "Medal" },
  { coat: 0x96202f, skirt: 0xb7c98f, trim: 0x7b2f5b, scarf: 0xe6efc6, hair: "High", token: "Feather", weave: "Flower" },
  { coat: 0xbe2e2a, skirt: 0xf0ddc0, trim: 0x21566b, scarf: 0xfff1d8, hair: "Fallen", token: "Mirror", weave: "Cloud" },
  { coat: 0xb02534, skirt: 0x5f8f86, trim: 0xc9973f, scarf: 0xcfe6dc, hair: "Coil", token: "Lantern", weave: "Lattice" },
];

/// Five colours for the five phases: wood, fire, earth, metal, water.
export const FIVE = [0x2f8a86, 0xd8402f, 0xe5b545, 0xf6ecd8, 0x262233];

export class Rig extends Bones {
  constructor(x = 0, y = 0, s = 1, dir = 1, bow = 0) {
    super();
    Object.assign(this, { x, y, s, dir, bow, tail: 0.3 });
  }
  /// Where a point of her body lands. She bends from the waist, more the higher up it is.
  at(x, y0) {
    const y = y0 + 100,
      a = this.bow * lean(y0),
      c = cos(a),
      n = sin(a);
    return pt(this.x + this.dir * (x * c - y * n) * this.s, this.y + (x * n + y * c - 100) * this.s);
  }
}
export const lean = (y) => 0.95 * step(84, 170, -y);

const dark = (i, k) => mix(i, hex(0x2a1022), k);
const light = (i, k) => mix(i, hex(0xffe2b0), k);
const black = hex(0x1a1420), sheen = hex(0x5b5570), gold = hex(0xe2b050), red = hex(0xd2362f), wood = hex(0x5a2f2a), rouge = hex(0xe0604e), line = hex(0x5a2f33);

/// Gold woven into the cloth.
function weave(g, r, kind, x0, y0, x1, y1, gap, size, ink) {
  let row = 0;
  let y = y0;
  while (y < y1) {
    let x = x0 + (row % 2 === 0 ? 0 : gap * 0.5);
    while (x < x1) {
      const d = size * 1.5,
        p = r.at(x, y);
      switch (kind) {
        case "Flower": {
          for (let k = 0; k < 6; k++) {
            const a = k * 1.0472 + 0.3;
            r.dot(g, x + cos(a) * size, y + sin(a) * size, size * 0.42, ink);
          }
          r.dot(g, x, y, size * 0.4, ink);
          break;
        }
        case "Medal": {
          g.trace(oval(p.x, p.y, size * 1.7 * r.s, size * 1.7 * r.s), { w: 0.9 * r.s, press: 0.01, dry: 0, tail: 0.6 }, ink);
          for (let k = 0; k < 4; k++) {
            const a = k * 1.5708 + 0.785;
            r.dot(g, x + cos(a) * size * 0.8, y + sin(a) * size * 0.8, size * 0.5, ink);
          }
          r.dot(g, x, y, size * 0.34, ink);
          break;
        }
        case "Cloud": {
          r.line(g, [x - size * 2, y + size * 0.7, x - size * 0.6, y - size * 0.8, x + size * 0.6, y + size * 0.1, x - size * 0.2, y + size * 0.6], 1.3, ink);
          r.line(g, [x + size * 2.2, y + size * 0.9, x + size * 1.3, y - size * 0.9, x + size * 0.2, y - size * 0.7], 1.3, ink);
          break;
        }
        case "Lattice": {
          r.even(g, [x - d, y, x, y - d * 0.9], 0.8, ink);
          r.even(g, [x, y - d * 0.9, x + d, y], 0.8, ink);
          r.even(g, [x + d, y, x, y + d * 0.9], 0.8, ink);
          r.even(g, [x, y + d * 0.9, x - d, y], 0.8, ink);
          r.dot(g, x, y, size * 0.45, ink);
          break;
        }
      }
      x += gap;
    }
    y += gap * 0.62;
    row += 1;
  }
}

/// A band between two lines, cut into cells and coloured from `code` (0 to 4 in each cell).
function band(g, top, low, code, shade) {
  const n = Math.min(code.length, 64);
  if (n === 0) {
    return;
  }
  const m = top.length - 1;
  const k = low.length - 1;
  for (let i = 0; i < n; i++) {
    const a = i / n;
    const b = (i + 1) / n;
    const q = [];
    for (let j = 0; j < 4; j++) {
      q.push(along(top, lerp(a, b, j / 3) * m));
    }
    for (let j = 0; j < 4; j++) {
      q.push(along(low, lerp(b, a, j / 3) * k));
    }
    g.fill(q, dark(hex(FIVE[code[i] % 5]), shade));
  }
}
function along(p, t) {
  const i = Math.min(Math.floor(t), p.length - 1);
  const j = Math.min(i + 1, p.length - 1);
  const f = t - i;
  return pt(lerp(p[i].x, p[j].x, f), lerp(p[i].y, p[j].y, f));
}

const wide = (w, t) => w * (0.45 + 0.55 * Math.abs(sin(t * 5.3 + 0.7))) * Math.min(1, (1 - t) * 5 + 0.35);
/// A strip of thin cloth that follows a path and turns as it goes.
function cloth(g, p, w, a, b) {
  const c = curve(p, 12);
  const m = c.length - 1;
  const up = [];
  const mid = [];
  const low = [];
  for (let i = 0; i < c.length; i++) {
    const t = i / m;
    const q = c[i === 0 ? 0 : i - 1];
    const n = c[Math.min(i + 1, c.length - 1)];
    const l = Math.max(Math.hypot(n.x - q.x, n.y - q.y), 0.001);
    const nx = (-(n.y - q.y) / l) * wide(w, t) * 0.5;
    const ny = ((n.x - q.x) / l) * wide(w, t) * 0.5;
    up.push(pt(c[i].x + nx, c[i].y + ny));
    mid.push(pt(c[i].x + nx * 0.2, c[i].y + ny * 0.2));
    low.push(pt(c[i].x - nx, c[i].y - ny));
  }
  const all = [];
  for (const q of up) {
    all.push(q);
  }
  for (let i = 0; i < low.length; i++) {
    all.push(low[low.length - 1 - i]);
  }
  const x0 = p[0].x;
  const x1 = p[p.length - 1].x;
  g.blend(
    all,
    x0,
    0,
    x1,
    0,
    Array.from({ length: 13 }, (_, i) => [i / 12, mix(a, b, 0.5 + 0.5 * sin((i / 12) * 8 + p[0].y * 0.012))]),
  );
  const edge = { w: w * 0.07, press: 0.05, dry: 0.2, tail: 0.3 };
  g.trace(up, edge, hex(0xfff8ea).fade(0.75));
  g.trace(low, edge, dark(a, 0.4).fade(0.6));
  g.trace(mid, { w: w * 0.05, dry: 0.6 }, dark(a, 0.5).fade(0.4));
}

/// The scarf behind her, apart from the rest so the wind can move it. `wind` lifts its end.
export function scarf(g, r, look, wind = 0) {
  const ink = hex(look.scarf);
  cloth(g, r.all([4, -168, -22, -176, -40, -150 - wind * 6, -50, -116 - wind * 14, -66, -92 - wind * 26, -90, -84 - wind * 36, -108, -98 - wind * 30]), 15 * r.s, dark(ink, 0.16).fade(0.9), light(ink, 0.3).fade(0.82));
}

/// Long hair down her back.
function tresses(g, r, look) {
  g.fill(r.shape([-2, -238, -12, -232, -17, -206, -22, -176, -24, -140, -20, -112, -16, -104, -13, -118, -10, -150, -6, -186, 0, -212]), black);
  for (let i = 0; i < 5; i++) {
    const k = i;
    r.line(g, [-6 - k * 1.6, -226, -11 - k * 2, -190, -13 - k * 2.2, -150, -15 - k * 0.9, -116], 0.8, hex(0x5b5570).fade(0.75));
  }
}
/// Far sleeve.
function farSleeve(g, r, look) {
  const coat = hex(look.coat), trim = hex(look.trim), gold = hex(0xdca94a);
  const far = r.shape([4, -194, 20, -184, 36, -164, 52, -150, 57, -122, 52, -92, 42, -76, 26, -86, 14, -120, 2, -160]);
  g.wash(far, dark(coat, 0.32), dark(coat, 0.5), r.at(0, -190).y, r.at(0, -76).y);
  r.even(g, [52, -150, 57.5, -122, 52, -92, 42, -76], 3.4, dark(trim, 0.25));
  r.even(g, [49.6, -149, 55, -122, 49.6, -93, 40, -78], 0.9, dark(gold, 0.2));
}
/// Skirt.
function skirts(g, r, look) {
  const skirt = hex(look.skirt);
  const body = r.shape([-10, -146, 12, -146, 20, -110, 30, -60, 40, -14, 43, 0, 24, 5, -8, 7, -40, 6, -30, -40, -18, -100]);
  const top = r.at(0, -146).y;
  const floor = r.at(0, 6).y;
  g.wash(body, light(skirt, 0.18), dark(skirt, 0.3), top, floor);
  g.within(body);
  for (let i = 0; i < 8; i++) {
    const t = i / 7;
    const a = lerp(-8, 11, t);
    const b = lerp(-34, 42, t);
    r.line(g, [a, -144, lerp(a, b, 0.36) - 1, -92, lerp(a, b, 0.75), -40, b, 8], 5.5, dark(skirt, 0.55).fade(0.3));
    r.line(g, [a + 2.2, -144, lerp(a, b, 0.36) + 2.4, -92, lerp(a, b, 0.75) + 4, -40, b + 6, 8], 2.4, light(skirt, 0.6).fade(0.4));
  }
  g.open();
}
/// Coat: one long panel that trails behind, open at the front.
function robe(g, r, look, code) {
  const coat = hex(look.coat), trim = hex(look.trim), gold = hex(0xdca94a);
  const floor = r.at(0, 6).y;
  const long = r.shape([-15, -194, 2, -198, 7, -170, 3, -140, 6, -96, 11, -44, 16, 2, -6, 8, -44, 8, -92, 11, -104, 7, -78, -10, -52, -40, -33, -84, -20, -130, -17, -166]);
  g.wash(long, light(coat, 0.1), dark(coat, 0.22), r.at(0, -196).y, floor);
  g.within(long);
  weave(g, r, look.weave, -96, -178, 20, -14, 23, 3.6, gold.fade(0.55));
  for (let i = 0; i < 9; i++) {
    const t = i / 8;
    const a = lerp(-15, 3, t);
    const b = lerp(-98, 15, t);
    const m = lerp(-32, 7, t);
    r.line(g, [a, -150, m, -86, lerp(m, b, 0.55), -34, b, 8], 7, dark(coat, 0.62).fade(0.34));
    r.line(g, [a + 2, -150, m + 3, -86, lerp(m, b, 0.55) + 5, -34, b + 8, 6], 2.6, light(coat, 0.5).fade(0.36));
  }
  g.open();
  // her hem: two gold lines with her words between them, in the five colours
  const hem_low = curve(r.all([16, 1, -6, 6.4, -44, 6.6, -88, 9.6]), 8);
  const hem_top = curve(r.all([14.6, -11, -6, -6, -40, -7, -74, -7]), 8);
  band(g, hem_top, hem_low, code, 0.04);
  g.trace(hem_low, { w: 1.7 * r.s, press: 0.04, dry: 0, tail: 0.3 }, gold);
  g.trace(hem_top, { w: 1.7 * r.s, press: 0.04, dry: 0, tail: 0.3 }, gold);
  r.even(g, [5, -140, 7, -96, 12, -44, 16, 0], 4.6, trim);
  r.even(g, [2.6, -140, 4.4, -96, 9.4, -44, 13.4, 0], 0.9, gold);
}
/// Neck, then the collar. A collar closes left over right on the living, so this part is never mirrored.
function collar(g, r, look) {
  const coat = hex(look.coat), trim = hex(look.trim), gold = hex(0xdca94a), skin = hex(0xf4d9c4);
  g.fill(r.shape([-1, -222, 9, -220, 9, -206, 13, -196, 0, -186, -9, -198, -3, -206]), dark(skin, 0.06));
  const chest = r.shape([-14, -195, -4, -203, 3, -192, 10, -203, 17, -194, 16, -168, 13, -140, -13, -140, -16, -168]);
  g.wash(chest, light(coat, 0.12), dark(coat, 0.1), r.at(0, -200).y, r.at(0, -140).y);
  const m = 3;
  const v = r.dir;
  r.even(g, [m + -7 * v, -203, m + -1 * v, -188, m + 5 * v, -172], 4.2, hex(0xfaf1e0));
  r.even(g, [m + 8 * v, -204, m + 1 * v, -186, m + -11 * v, -160], 7.6, trim);
  r.even(g, [m + 6 * v, -204, m + -1.2 * v, -186.6, m + -12 * v, -162], 2.6, hex(0xfaf1e0));
  r.even(g, [m + 10.6 * v, -203, m + 4 * v, -184, m + -8 * v, -157], 0.9, gold);
}
/// Sash, knot and jade.
function sash(g, r, look) {
  const coat = hex(look.coat), trim = hex(look.trim), gold = hex(0xdca94a);
  g.fill(r.shape([-15, -152, 0, -149, 14, -152, 14, -137, 0, -134, -14, -137]), trim);
  r.even(g, [-15, -151, 0, -148, 14, -151], 1.1, gold);
  r.even(g, [-14, -138, 0, -135, 14, -138], 1.1, gold);
  r.even(g, [7, -142, 9, -120, 11, -102], 1.3, dark(coat, 0.2));
  const j = r.at(11.4, -97);
  g.stroke(oval(j.x, j.y, 3.6 * r.s, 3.6 * r.s), { w: 2.4 * r.s, press: 0.01, dry: 0, tail: 0.6 }, hex(0x8fd0b4));
  for (let i = 0; i < 5; i++) {
    const q = i - 2;
    r.line(g, [11.6, -93, 12 + q * 0.6, -82, 12.6 + q * 1.2, -72], 0.9, dark(coat, 0.05));
  }
}
/// Near sleeve.
function nearSleeve(g, r, look) {
  const coat = hex(look.coat), trim = hex(look.trim), gold = hex(0xdca94a);
  const near = r.shape([-14, -196, -2, -194, 10, -176, 26, -156, 40, -146, 45, -118, 41, -84, 30, -62, 10, -68, -6, -98, -15, -140, -18, -176]);
  g.wash(near, light(coat, 0.2), dark(coat, 0.12), r.at(0, -194).y, r.at(0, -62).y);
  g.within(near);
  weave(g, r, look.weave, -14, -184, 50, -60, 21, 3.4, gold.fade(0.7));
  for (let i = 0; i < 7; i++) {
    const t = i / 6;
    r.line(g, [lerp(-8, 28, t), lerp(-178, -152, t), lerp(-8, 34, t), -118, lerp(2, 38, t), -62], 5, dark(coat, 0.6).fade(0.3));
    r.line(g, [lerp(-4, 31, t), lerp(-176, -151, t), lerp(-4, 37, t), -118, lerp(6, 41, t), -62], 2, light(coat, 0.6).fade(0.34));
  }
  g.open();
  r.even(g, [40, -147, 45.5, -118, 41, -84, 29, -61], 6.4, trim);
  r.even(g, [36.4, -147, 41.4, -118, 37.2, -86, 26, -64], 1.2, gold);
  r.even(g, [43.4, -146, 49, -118, 44.6, -82, 32, -59.4], 1.2, gold);
  const rim = { w: 0.9 * r.s, press: 0.02, dry: 0.5, tail: 0.2 };
  g.trace(near, rim, dark(coat, 0.7).fade(0.8));
}
/// Hands, where the red silk passes through.
function fingers(g, r, look) {
  const skin = hex(0xf4d9c4);
  g.fill(r.shape([38, -152, 46, -153, 53, -148, 52, -143, 45, -141, 38, -143]), skin);
  for (let i = 0; i < 3; i++) {
    const q = i * 2.4;
    r.line(g, [45, -149.6 + q, 49, -148.6 + q, 52.4, -147.4 + q * 0.8], 0.6, dark(skin, 0.5));
  }
}
/// Paints one woman. `code` is sewn into her hem, in the five colours.
export function paint(g, r, look, code) {
  tresses(g, r, look);
  farSleeve(g, r, look);
  skirts(g, r, look);
  robe(g, r, look, code);
  collar(g, r, look);
  sash(g, r, look);
  token(g, r, look.token);
  nearSleeve(g, r, look);
  fingers(g, r, look);
  head(g, r, look);
}

/// How her hair is put up.
const BUNS = {
  High(g, r) {
    g.fill(r.shape([-10, -250, -15, -264, -11, -281, 0, -287, 8, -279, 8, -264, 6, -252]), black);
    for (let i = 0; i < 5; i++) {
      const k = i;
      r.line(g, [-9 + k * 3.4, -253, -11 + k * 3.8, -268, -5 + k * 1.8, -283], 0.6, sheen.fade(0.8));
    }
  },
  Rings(g, r) {
    for (const c of [-10, 8]) {
      const ring = [];
      for (let i = 0; i < 21; i++) {
        const a = (i / 20) * 6.2831853 + 1.57;
        ring.push(r.at(c + cos(a) * 7.4, -270 + sin(a) * 14));
      }
      g.trace(ring, { w: 6.4 * r.s, press: 0.02, dry: 0.1, tail: 0.6 }, black);
      g.trace(ring, { w: 0.7 * r.s, press: 0.1, dry: 0.4 }, sheen.fade(0.8));
    }
  },
  Fallen(g, r) {
    g.fill(r.shape([-6, -254, -12, -264, -24, -266, -33, -256, -32, -242, -22, -236, -11, -242]), black);
    for (let i = 0; i < 5; i++) {
      const k = i;
      r.line(g, [-8, -254 + k * 2, -18, -261 + k * 3.6, -29 + k * 0.8, -252 + k * 2.8], 0.6, sheen.fade(0.8));
    }
  },
  Coil(g, r) {
    r.even(g, [-6, -250, -17, -262, -9, -278, 6, -276, 7, -264, -3, -262], 11, black);
    r.line(g, [-7, -252, -17, -263, -9, -278, 5, -276, 6, -266], 0.8, sheen.fade(0.9));
    r.line(g, [-3, -252, -13, -262, -7, -274, 3, -273], 0.7, sheen.fade(0.7));
  },
  Crown(g, r) {
    g.fill(r.shape([-10, -250, -13, -262, -4, -271, 8, -270, 13, -260, 10, -251]), black);
  },
};

/// Her face, with hair behind it.
function face(g, r) {
  // ear and earring
  r.dot(g, -4, -229, 3.2, hex(0xefc9b0));
  // hair behind the face
  g.fill(r.shape([-4, -212, -13, -222, -16, -238, -10, -253, 4, -259, 16, -254, 20, -243, 10, -236, 0, -226]), black);
  // face, with the three whites: brow, nose and chin
  const skin = hex(0xf7e0cd), cheeks = r.shape([-5, -237, 0, -247, 9, -249, 17, -242, 18.4, -231, 16, -220, 9.6, -211.6, 3, -214, -3, -223]);
  g.fill(cheeks, skin);
  g.within(cheeks);
  const cheek = r.at(4, -223);
  g.glow(cheek.x, cheek.y, 8.5 * r.s, rouge.fade(0.42));
  const far = r.at(17.6, -224.5);
  g.glow(far.x, far.y, 5 * r.s, rouge.fade(0.38));
  const brow = r.at(10, -243);
  g.glow(brow.x, brow.y, 7 * r.s, hex(0xfffaf2).fade(0.85));
  const nose = r.at(13, -226);
  g.glow(nose.x, nose.y, 3.6 * r.s, hex(0xfffaf2).fade(0.8));
  const chin = r.at(10, -213.6);
  g.glow(chin.x, chin.y, 4 * r.s, hex(0xfffaf2).fade(0.7));
  g.open();
  r.line(g, [18.4, -233, 17.6, -224, 14, -216, 9.6, -211.8, 4, -213.6, -2, -221], 0.7, line.fade(0.75));
}

/// Distant-hill brows, eyes lowered and smiling, and red lips.
function eyes(g, r) {
  r.line(g, [0.8, -237.8, 4.6, -240.4, 9.4, -239.6], 1.25, black.fade(0.72));
  r.line(g, [13.4, -239.6, 15.8, -240.2, 18, -238.4], 1.05, black.fade(0.72));
  g.fill(r.shape([1.6, -231, 4.6, -233, 8.2, -232.6, 9.8, -230.6, 6, -229.7]), hex(0xfffaf4));
  g.fill(r.shape([13, -230.7, 15.4, -232.6, 18, -231.7, 17.2, -230.3, 15, -229.9]), hex(0xfffaf4));
  g.fill(r.shape([4.6, -232.9, 7.8, -232.8, 7.7, -230.6, 6.3, -229.8, 4.9, -230.6]), hex(0x2c1a1c));
  g.fill(r.shape([14.4, -232.4, 17, -232.2, 16.8, -230.5, 15.6, -230, 14.6, -230.7]), hex(0x2c1a1c));
  r.line(g, [-0.8, -231.6, 1.2, -231.2, 4.4, -233.3, 8, -233, 10, -230.8], 1.5, black);
  r.line(g, [12.8, -230.8, 15.4, -233, 18, -232, 18.8, -232.6], 1.3, black);
  r.line(g, [2.2, -234.6, 5.2, -235.6, 8.8, -234.4], 0.45, line.fade(0.6));
  r.line(g, [12.9, -231.6, 14.2, -226.6, 13.6, -225.4, 11.9, -225], 0.6, line.fade(0.65));
  g.fill(r.shape([8.6, -219.9, 10.4, -220.9, 11.6, -220.4, 12.8, -220.9, 14.6, -219.9, 11.6, -219]), hex(0xb9242b));
  g.fill(r.shape([9.4, -219.4, 11.6, -218.9, 13.9, -219.4, 11.8, -216.9]), hex(0xd6403b));
  r.line(g, [7.6, -220.5, 8.8, -219.7, 11.6, -219.1, 14.4, -219.7, 15.3, -220.5], 0.45, hex(0x7d1c26));
}

function head(g, r, look) {
  face(g, r);
  eyes(g, r);
  // flower on her brow
  for (let k = 0; k < 5; k++) {
    const a = k * 1.2566 - 1.57;
    r.dot(g, 11 + cos(a) * 1.5, -243.4 + sin(a) * 1.5, 0.95, hex(0xcf2f2f));
  }
  r.dot(g, 11, -243.4, 0.7, gold);
  // hair over the brow and past the ear
  g.fill(r.shape([-3, -218, -9, -226, -13, -240, -7, -253, 5, -258, 16, -253, 19.6, -243, 19, -238, 15, -246, 7, -248.4, 0, -243, -2.6, -234, -1.6, -225]), black);
  for (let i = 0; i < 5; i++) {
    const k = i;
    r.line(g, [16 - k * 1, -248 - k * 1.2, 6 - k * 1.2, -252 - k * 0.9, -4 - k * 1, -247 + k * 0.6, -7.6 - k * 0.6, -234], 0.55, sheen.fade(0.8));
  }
  BUNS[look.hair](g, r);
  pins(g, r, look);
  // earring
  r.dot(g, -3.6, -224.6, 1.1, gold);
  r.line(g, [-3.6, -224, -3.4, -217], 0.7, gold);
  r.dot(g, -3.4, -215.6, 1.7, hex(0x7cc6a8));
}

/// Gold, pearls and kingfisher blue in her hair.
function pins(g, r, look) {
  const deep = hex(0x9a6a22);
  const blue = hex(0x2b9db8);
  const pearl = hex(0xfff6e6);
  if (look.hair === "Crown") {
    g.fill(r.shape([-14, -252, -17, -266, -9, -276, 2, -283, 13, -276, 20, -264, 18, -251, 8, -256, -4, -257]), deep);
    for (let i = 0; i < 7; i++) {
      const t = i / 6;
      const x = lerp(-13, 17, t);
      const up = -262 - sin(t * 3.1416) * 15;
      g.fill(r.shape([x - 3.4, up + 9, x - 2.6, up, x, up - 8, x + 2.6, up, x + 3.4, up + 9]), i % 2 === 0 ? gold : blue);
      r.dot(g, x, up - 7, 1.7, i === 3 ? red : pearl);
      r.dot(g, x, up + 3, 1.3, i % 2 === 0 ? red : gold);
    }
    r.even(g, [-14, -252, -4, -257, 8, -256, 18, -251], 2.2, gold);
    for (let i = 0; i < 9; i++) {
      const t = i / 8;
      r.dot(g, lerp(-13, 17, t), -253.4 - sin(t * 3.1416) * 3.4, 1.1, pearl);
    }
    for (const x of [-15, 19.6]) {
      for (let i = 0; i < 8; i++) {
        r.dot(g, x + sin(i) * 0.4, -248 + i * 3.6, i === 7 ? 1.9 : 1.05, i === 7 ? red : i % 3 === 2 ? blue : pearl);
      }
    }
    return;
  }
  // a flower at the side, and a step-shaking pin whose beads hang free
  const [fx, fy] = { Fallen: [-12, -251], Rings: [-1, -260], Coil: [-9, -257] }[look.hair] ?? [-10, -256];
  for (let k = 0; k < 6; k++) {
    const a = k * 1.0472;
    r.dot(g, fx + cos(a) * 4, fy + sin(a) * 4, 3, k % 2 === 0 ? red : hex(0xe85a48));
  }
  r.dot(g, fx, fy, 2.2, gold);
  r.even(g, [fx - 13, fy + 1, fx - 4, fy - 1], 1.5, gold);
  r.dot(g, fx - 13.4, fy + 1, 2.4, blue);
  for (let i = 0; i < 6; i++) {
    r.dot(g, fx - 13.4 + sin(i * 0.8) * 0.5, fy + 5 + i * 3.4, i === 5 ? 1.8 : 1, i === 5 ? red : pearl);
  }
  r.even(g, [2, -257, 10, -255, 17, -250], 1.6, gold);
  for (let i = 0; i < 4; i++) {
    r.dot(g, 4 + i * 4, -258.4 + i * 1.7, 1.5, i % 2 === 0 ? blue : pearl);
  }
}

const TOKENS = {
  Lantern(g, r) {
    r.even(g, [50, -160, 62, -196, 78, -200], 1.7, wood);
    const p = r.at(78, -178);
    g.glow(p.x, p.y, 34 * r.s, hex(0xffb45e).fade(0.6));
    r.even(g, [78, -200, 78, -190], 0.7, wood);
    g.wash(r.shape([70, -188, 65, -178, 70, -168, 86, -168, 91, -178, 86, -188]), hex(0xffd27a), hex(0xf0663a), r.at(0, -190).y, r.at(0, -166).y);
    for (let i = 0; i < 4; i++) {
      const q = i - 1.5;
      r.line(g, [78 + q * 3, -188, 78 + q * 6.6, -178, 78 + q * 3, -168], 0.6, wood.fade(0.6));
    }
    r.even(g, [71, -189, 85, -189], 2.4, gold);
    r.even(g, [71, -167, 85, -167], 2.4, gold);
    for (let i = 0; i < 3; i++) {
      const q = i - 1;
      r.line(g, [78 + q, -166, 78 + q * 1.8, -152], 0.8, red);
    }
  },
  Brush(g, r) {
    r.even(g, [54, -150, 61, -176, 66, -196], 2.2, hex(0xb98a4a));
    r.even(g, [65.6, -194, 66.6, -199], 3.4, gold);
    g.fill(r.shape([64.4, -199, 69, -198, 69.8, -206, 69.6, -214, 65.4, -207]), hex(0x15121c));
  },
  Mirror(g, r) {
    r.even(g, [56, -152, 59, -172], 3, gold);
    const p = r.at(60, -186);
    g.fill(oval(p.x, p.y, 14 * r.s, 14 * r.s), hex(0x9a6a22));
    g.fill(oval(p.x, p.y, 11.6 * r.s, 11.6 * r.s), hex(0xcfe6e2));
    g.glow(p.x - 3 * r.s, p.y - 4 * r.s, 9 * r.s, hex(0xffffff));
    for (let k = 0; k < 8; k++) {
      const a = k * 0.7854;
      r.dot(g, 60 + cos(a) * 12.8, -186 + sin(a) * 12.8, 1.1, gold);
    }
  },
  Feather(g, r) {
    r.even(g, [54, -150, 58, -166], 2.4, wood);
    for (let i = 0; i < 9; i++) {
      const a = -2.35 + i * 0.2;
      const cx = cos(a);
      const cy = sin(a);
      g.fill(r.shape([58, -166, 58 + cx * 18 - cy * 3.6, -166 + cy * 18 + cx * 3.6, 58 + cx * 40, -166 + cy * 40, 58 + cx * 18 + cy * 3.6, -166 + cy * 18 - cx * 3.6]), mix(hex(0xfffaf0), hex(0xd9d3d6), (i % 3) * 0.4));
      r.line(g, [58 + cx * 30, -166 + cy * 30, 58 + cx * 40, -166 + cy * 40], 3.6, hex(0x1e1a24));
      r.line(g, [58, -166, 58 + cx * 32, -166 + cy * 32], 0.6, hex(0x8d8590));
    }
    r.dot(g, 58, -166, 3, red);
  },
  Stone(g, r) {
    g.wash(r.shape([50, -160, 54, -172, 52, -184, 59, -196, 66, -190, 65, -180, 73, -174, 71, -160, 60, -157]), hex(0xb9c9c6), hex(0x4c6168), r.at(0, -196).y, r.at(0, -157).y);
    r.dot(g, 60, -183, 2.4, hex(0x33434b));
    r.dot(g, 65, -169, 1.9, hex(0x33434b));
    r.line(g, [55, -164, 57, -176, 58, -190], 1.2, hex(0x33434b).fade(0.7));
    r.line(g, [62, -161, 66, -170, 70, -173], 1.2, hex(0xeef6f2).fade(0.8));
  },
  Cup(g, r) {
    r.even(g, [50, -164, 60, -161.5, 70, -164], 3.2, hex(0x7a3a2c));
    g.wash(r.shape([52, -178, 53, -168, 57, -164, 63, -164, 67, -168, 68, -178, 60, -179.4]), hex(0xf4fbf4), hex(0x9cc7b4), r.at(0, -179).y, r.at(0, -164).y);
    r.even(g, [52.6, -177.6, 60, -176.2, 67.4, -177.6], 1.2, hex(0x7b9a4a));
    for (let i = 0; i < 3; i++) {
      const q = i * 4;
      r.line(g, [56 + q, -182, 53 + q, -190, 58 + q, -198, 55 + q, -207], 1.4, hex(0xffffff).fade(0.55));
    }
  },
  Fan(g, r) {
    r.even(g, [54, -148, 59, -172], 2, wood);
    const p = r.at(62, -190);
    g.fill(oval(p.x, p.y, 18 * r.s, 19 * r.s), wood);
    g.fill(oval(p.x, p.y, 16.6 * r.s, 17.6 * r.s), hex(0xf3ead6));
    for (let i = 0; i < 3; i++) {
      const q = i;
      r.line(g, [50 + q * 4, -184 - q * 6, 55 + q * 4, -189 - q * 6, 60 + q * 3, -185 - q * 5, 66 + q * 2, -189 - q * 5, 72, -185 - q * 5], 2.2, mix(hex(0x6f8fbf), hex(0xbcd0e6), q * 0.4));
    }
    r.dot(g, 68, -200, 3, red);
  },
  Carp(g, r) {
    r.even(g, [50, -158, 60, -192, 72, -200], 1.6, wood);
    r.even(g, [72, -200, 72, -190], 0.7, wood);
    const p = r.at(74, -180);
    g.glow(p.x, p.y, 28 * r.s, hex(0xffa050).fade(0.5));
    g.fill(r.shape([58, -176, 50, -186, 48, -178, 50, -170]), hex(0xe8512f));
    g.wash(r.shape([57, -177, 66, -188, 80, -190, 91, -182, 92, -177, 82, -170, 67, -170]), hex(0xf2622f), hex(0xffd890), r.at(0, -190).y, r.at(0, -169).y);
    for (let i = 0; i < 4; i++) {
      for (let k = 0; k < 2; k++) {
        const q = r.at(66 + i * 4.6, -181 + k * 5);
        g.stroke(oval(q.x, q.y, 2.6 * r.s, 2.6 * r.s).slice(4, 17), { w: 0.8 * r.s, dry: 0 }, hex(0xb7331f));
      }
    }
    g.fill(r.shape([68, -189, 73, -198, 80, -190]), hex(0xe8512f));
    r.dot(g, 87, -181, 2, hex(0xffffff));
    r.dot(g, 87.4, -181, 1.1, hex(0x1a1420));
  },
  Ball(g, r) {
    const p = r.at(62, -182);
    g.fill(oval(p.x, p.y, 14 * r.s, 14 * r.s), hex(0xb01f28));
    for (let k = 0; k < 8; k++) {
      const a = k * 0.7854;
      r.line(g, [62, -182, 62 + cos(a + 0.5) * 9, -182 + sin(a + 0.5) * 9, 62 + cos(a) * 15, -182 + sin(a) * 15], 5, hex(k % 2 === 0 ? 0xd93a34 : 0xc12a2c));
    }
    r.dot(g, 62, -182, 3, gold);
    r.line(g, [60, -169, 55, -150, 60, -130], 3, red);
    r.line(g, [64, -169, 69, -152, 66, -134], 3, hex(0xb01f28));
  },
};

/// What she carries in her far hand, held up in front of her.
function token(g, r, t) {
  const skin = hex(0xf4d9c4);
  TOKENS[t](g, r);
  // the far hand
  g.fill(r.shape([47, -153, 50, -160, 54.6, -161.6, 58.4, -159.6, 58, -154, 54, -150, 48, -149]), skin);
  for (let i = 0; i < 3; i++) {
    const q = i * 2.5;
    r.line(g, [52.6, -159.6 + q, 55.6, -160 + q, 58.4, -158.2 + q], 0.6, dark(skin, 0.5));
  }
}
