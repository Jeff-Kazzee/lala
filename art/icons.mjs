// Draws the icon and writes every file of it in app/icons. Run it after changing ui/wedding/heart.js or 拉: dev/run node art/icons.mjs
// It is the same heart as at the end of the opening. Up to 64 pixels it stands alone, because 拉拉 can't be read there.
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { EDGE, FOLDS, GOLD, HEM, KNOT, SILK, WORDS } from "../ui/wedding/heart.js";
import { STROKES } from "../ui/wedding/hanzi.js";

const SIZE = 880, X = 512, Y = 522, n = (v) => +v.toFixed(1), here = (f) => new URL(f, import.meta.url).pathname.replace(/^\/([A-Z]:)/, "$1");
const at = (p) => `${n(X + p.x * SIZE)} ${n(Y + p.y * SIZE)}`, line = (l) => `M${l.map(at).join("L")}Z`;
const colour = (i) => "#" + [i.r, i.g, i.b].map((v) => Math.round(v).toString(16).padStart(2, "0")).join("");
const paint = (l) => l.map(([shape, ink]) => `<path d="${line(shape)}" fill="${colour(ink)}"${ink.a < 1 ? ` fill-opacity="${n(ink.a * 10) / 10}"` : ""}/>`).join("\n");
const written = (left, ink, off = 0) => {
  const k = (WORDS.size * SIZE) / 1024;
  return `<g transform="translate(${n(X + left * SIZE + off)} ${n(Y + WORDS.y * SIZE + k * 900 + off)}) scale(${k.toFixed(4)} ${(-k).toFixed(4)})" fill="${ink}">${STROKES["拉"].map(([d]) => `<path d="${d}"/>`).join("")}</g>`;
};
const icon = (inside) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">
<!-- Drawn by art/icons.mjs -->
<linearGradient id="silk" gradientUnits="userSpaceOnUse" x1="${n(X - SIZE * 0.35)}" y1="${n(Y - SIZE * 0.5)}" x2="${n(X + SIZE * 0.15)}" y2="${n(Y + SIZE * 0.5)}">${SILK.map(([o, i]) => `<stop offset="${o}" stop-color="${colour(i)}"/>`).join("")}</linearGradient>
<clipPath id="edge"><path d="${line(EDGE)}"/></clipPath>
<path d="${line(EDGE)}" fill="url(#silk)"/>
<g clip-path="url(#edge)">
${inside}
</g></svg>
`;
const shine = FOLDS.find(([, i]) => i.a > 0.6);
writeFileSync(here("icon-small.svg"), icon(paint([[shine[0].map((p) => ({ x: p.x, y: p.y + 0.02 })), shine[1]]])));
writeFileSync(here("icon.svg"), icon([
  paint(FOLDS), `<path d="${line(HEM)}" fill="none" stroke="${colour(GOLD)}" stroke-width="${n(SIZE * 0.007)}"/>`, paint(KNOT),
  ...WORDS.x.flatMap((x) => [written(x, "#4a0a18", 8), written(x, "#ffe7b0")]),
].join("\n")));

// ---- the files the installers want
const dir = mkdtempSync(join(tmpdir(), "icons-")), png = {};
for (const [svg, sizes] of [["icon-small.svg", [16, 24, 32, 48, 64]], ["icon.svg", [128, 256, 512]]]) {
  execFileSync("cargo", ["tauri", "icon", here(svg), "-o", dir, "-p", sizes.join(",")], { stdio: ["ignore", "ignore", "inherit"], cwd: here("..") });
  for (const s of sizes) png[s] = readFileSync(join(dir, `${s}x${s}.png`));
}
rmSync(dir, { recursive: true });
const icons = (f) => here("../app/icons/" + f);
for (const [f, s] of [["16x16", 16], ["32x32", 32], ["48x48", 48], ["64x64", 64], ["128x128", 128], ["128x128@2x", 256], ["icon", 512]]) writeFileSync(icons(f + ".png"), png[s]);

// Windows: a list of pictures. The window itself takes the first one.
const ico = [32, 16, 24, 48, 64, 256], head = Buffer.alloc(6 + 16 * ico.length);
head.writeUInt16LE(1, 2);
head.writeUInt16LE(ico.length, 4);
let from = head.length;
ico.forEach((s, i) => {
  const e = 6 + 16 * i;
  head[e] = head[e + 1] = s % 256; // 0 is 256
  head.writeUInt16LE(1, e + 4);
  head.writeUInt16LE(32, e + 6);
  head.writeUInt32LE(png[s].length, e + 8);
  head.writeUInt32LE(from, e + 12);
  from += png[s].length;
});
writeFileSync(icons("icon.ico"), Buffer.concat([head, ...ico.map((s) => png[s])]));

// macOS: blocks with a name and a length. ic11 and ic12 are 16 and 32 for sharp screens.
const block = (name, b) => { const h = Buffer.alloc(8); h.write(name, "latin1"); h.writeUInt32BE(b.length + 8, 4); return Buffer.concat([h, b]); };
writeFileSync(icons("icon.icns"), block("icns", Buffer.concat([["ic11", 32], ["ic12", 64], ["ic07", 128], ["ic08", 256], ["ic09", 512]].map(([name, s]) => block(name, png[s])))));
