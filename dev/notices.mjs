// Writes app/THIRD-PARTY.txt: who wrote the parts that ship inside Mazu, and under which licence. Run it in dev/run after
// changing a dependency. With --check it only says if the file is out of date.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const out = "app/THIRD-PARTY.txt", tidy = (t) => t.replace(/\r\n?/g, "\n").replace(/[ \t]+$/gm, "").trim();
const { packages, resolve } = JSON.parse(execFileSync("cargo", ["metadata", "--format-version", "1", "--locked"], { maxBuffer: 1 << 28 }));
const byId = new Map(packages.map((p) => [p.id, p])), deps = new Map(resolve.nodes.map((n) => [n.id, n.deps]));

// Everything the app and the terminal client link to. What only builds or tests them doesn't ship.
const seen = new Set(), todo = packages.filter((p) => ["mazu-app", "mazu-cli"].includes(p.name)).map((p) => p.id);
while (todo.length) {
  const id = todo.pop();
  if (seen.has(id)) continue;
  seen.add(id);
  for (const d of deps.get(id)) if (d.dep_kinds.some((k) => k.kind === null)) todo.push(d.pkg);
}
const used = [...seen].map((id) => byId.get(id)).filter((p) => p.source).sort((a, b) => (a.name + a.version < b.name + b.version ? -1 : 1));

// The same licence text is printed once, with everyone it came from.
const texts = new Map(), bare = [];
for (const p of used) {
  const dir = dirname(p.manifest_path), who = `${p.name} ${p.version}`;
  let files = readdirSync(dir).filter((f) => /^(licen[cs]e|copying|notice|unlicense|copyright)/i.test(f) && !/\.(rs|html|json)$/i.test(f));
  // Where a library lets you choose, Mazu takes it under the MIT licence.
  const mit = files.filter((f) => /mit/i.test(f));
  if (mit.length && /\bMIT\b/.test(p.license ?? "") && !/ AND /.test(p.license)) files = [...mit, ...files.filter((f) => /^(notice|copyright)/i.test(f))];
  const found = files.flatMap((f) => { try { return [tidy(readFileSync(join(dir, f), "utf8"))]; } catch { return []; /* a folder of texts */ } }).filter(Boolean);
  for (const t of new Set(found)) texts.set(t, [...(texts.get(t) ?? []), who]);
  if (!found.length) bare.push(p);
}
const fonts = readdirSync("ui/fonts").filter((f) => f.endsWith(".txt")).map((f) => [f.slice(4, -4).replace(/-/g, " "), tidy(readFileSync(`ui/fonts/${f}`, "utf8"))]);
const line = "=".repeat(80), mpl = used.filter((p) => /MPL/.test(p.license ?? "") && !/ OR |\//.test(p.license));
const text = [
  `Mazu is under this licence. The parts below it were written by others.\n\n${tidy(readFileSync("LICENSE", "utf8"))}`,
  `${used.length} Rust libraries:\n\n` + used.map((p) => `${p.name} ${p.version}, ${p.license ?? "see its text below"}, ${p.repository ?? `https://crates.io/crates/${p.name}`}`).join("\n"),
  `These are under the Mozilla Public License 2.0 and used unchanged. Their source is at https://crates.io/crates/ followed by the name:\n\n` + mpl.map((p) => `${p.name} ${p.version}`).join("\n"),
  `These came without a licence text of their own, only the name of the licence in the list above. Their authors:\n\n` + bare.map((p) => `${p.name} ${p.version}: ${p.authors.map((a) => a.replace(/\s*<[^>]*>/, "")).join(", ") || "its contributors"}`).join("\n"),
  ...fonts.map(([n, t]) => `${line}\nThe font ${n}\n${line}\n\n${t}`),
  ...[...texts].map(([t, who]) => `${line}\n${who.join(", ")}\n${line}\n\n${t}`),
].join("\n\n") + "\n";

if (!process.argv.includes("--check")) {
  writeFileSync(out, text);
  console.log(`${out}: ${used.length} libraries, ${texts.size} texts, ${bare.length} without one, ${Math.round(text.length / 1024)} KB`);
} else if (!existsSync(out) || readFileSync(out, "utf8") !== text) {
  console.error(`${out} is out of date. Run: dev/run node dev/notices.mjs`);
  process.exit(1);
}
