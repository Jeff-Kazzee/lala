// Writes app/THIRD-PARTY.txt: who wrote the parts that ship inside Lala, and under which licence. Run it in dev/run after
// changing a dependency. With --check it only says if the file is out of date.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const out = "app/THIRD-PARTY.txt", tidy = (t) => t.replace(/\r\n?/g, "\n").replace(/[ \t]+$/gm, "").trim();

// Everything the app and the terminal client link to on the systems Lala ships for. What only builds or tests them doesn't ship.
const byId = new Map();
for (const target of ["x86_64-pc-windows-msvc", "aarch64-apple-darwin", "x86_64-unknown-linux-gnu"]) {
  const { packages, resolve } = JSON.parse(execFileSync("cargo", ["metadata", "--format-version", "1", "--locked", "--filter-platform", target], { maxBuffer: 1 << 28 }));
  const all = new Map(packages.map((p) => [p.id, p])), deps = new Map(resolve.nodes.map((n) => [n.id, n.deps]));
  const seen = new Set(), todo = packages.filter((p) => ["lala-app", "lala-cli"].includes(p.name)).map((p) => p.id);
  while (todo.length) {
    const id = todo.pop();
    if (seen.has(id)) continue;
    seen.add(id);
    byId.set(id, all.get(id));
    for (const d of deps.get(id)) if (d.dep_kinds.some((k) => k.kind === null)) todo.push(d.pkg);
  }
}
const used = [...byId.values()].filter((p) => p.source).sort((a, b) => (a.name + a.version < b.name + b.version ? -1 : 1));

// The same licence text is printed once, with everyone it came from.
const texts = new Map(), bare = [];
// Some libraries leave their licence out of the package. Its text is then in dev/licences, under the name of the library or its repository.
const kept = (p) => [p.name, p.repository?.replace(/\/+$|\.git$/g, "").split("/").at(-1)].map((n) => `dev/licences/${n}.txt`).filter((f) => existsSync(f)).slice(0, 1);
for (const p of used) {
  const dir = dirname(p.manifest_path), who = `${p.name} ${p.version}`;
  let files = readdirSync(dir).sort().filter((f) => /^(licen[cs]e|copying|notice|unlicense|copyright)/i.test(f) && !/\.(rs|html|json)$/i.test(f));
  // Where a library lets you choose, Lala takes it under the MIT licence.
  const mit = files.filter((f) => /mit/i.test(f));
  if (mit.length && /\bMIT\b/.test(p.license ?? "") && !/ AND /.test(p.license)) files = [...mit, ...files.filter((f) => /^(notice|copyright)/i.test(f))];
  const read = (f) => { try { return [tidy(readFileSync(f, "utf8"))].filter(Boolean); } catch { return []; /* a folder of texts */ } };
  let found = files.flatMap((f) => read(join(dir, f)));
  if (!found.length) found = kept(p).flatMap(read);
  for (const t of new Set(found)) texts.set(t, [...(texts.get(t) ?? []), who]);
  if (!found.length) bare.push(p.name);
}
if (bare.length) {
  console.error(`No licence text for ${bare.join(", ")}. Put the one from its repository in dev/licences.`);
  process.exit(1);
}
const fonts = readdirSync("ui/fonts").sort().filter((f) => f.endsWith(".txt")).map((f) => [f.slice(4, -4).replace(/-/g, " "), tidy(readFileSync(`ui/fonts/${f}`, "utf8"))]);
const line = "=".repeat(80), mpl = used.filter((p) => /MPL/.test(p.license ?? "") && !/ OR |\//.test(p.license));
const text = [
  `Lala is under this licence. The parts below it were written by others.\n\n${tidy(readFileSync("LICENSE", "utf8"))}`,
  `${used.length} Rust libraries:\n\n` + used.map((p) => `${p.name} ${p.version}, ${p.license ?? "see its text below"}, ${p.repository ?? `https://crates.io/crates/${p.name}`}`).join("\n"),
  `These are under the Mozilla Public License 2.0 and used unchanged. Their source is at https://crates.io/crates/ followed by the name:\n\n` + mpl.map((p) => `${p.name} ${p.version}`).join("\n"),
  `${line}\nThe brush strokes of the Chinese characters 喜, 妳, 嫁, 我 and 麼 in ui/wedding/hanzi.js (拉 is our own), from Make Me a Hanzi (https://github.com/skishore/makemeahanzi),\nwhich took them from Arphic PL KaitiM and UKai\n${line}\n\n${tidy(readFileSync("dev/licences/strokes.txt", "utf8"))}`,
  ...fonts.map(([n, t]) => `${line}\nThe font ${n}\n${line}\n\n${t}`),
  ...[...texts].map(([t, who]) => `${line}\n${who.join(", ")}\n${line}\n\n${t}`),
].join("\n\n") + "\n";

if (!process.argv.includes("--check")) {
  writeFileSync(out, text);
  console.log(`${out}: ${used.length} libraries, ${texts.size} texts, ${Math.round(text.length / 1024)} KB`);
} else if (!existsSync(out) || readFileSync(out, "utf8") !== text) {
  console.error(`${out} is out of date. Run: dev/run node dev/notices.mjs`);
  process.exit(1);
}
