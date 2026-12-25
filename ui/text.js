// Turns text written by agents and people into HTML. Everything is escaped first, so nothing in it can run.
export const E = (s) => String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);

const CODE = /`([^`]+)`/g;
const LINK = /`([^`]+)`|\[([^\]\n]+)\]\(([^)\s]+)\)|(https:\/\/[^\s<>)"'`]*[^\s<>)"'`.,;:!?])/g;
const NOTE = /(?:evidence\/)?[A-Za-z0-9][\w.-]*\.md\b/g;

/// One line. Names of notes and links to them become buttons, and https links open in the browser. Other links show their address.
export function inline(s, notes = new Set()) {
  const kept = [];
  const hold = (html) => `\u0001${kept.push(html) - 1}\u0002`;
  const note = (n, label = E(n)) => hold(`<button class="link" data-f="${E(n)}">${label}</button>`);
  const web = (url, label) => hold(`<button class="link" data-url="${E(url)}" title="${E(url)}">${label}</button>`);
  const link = (text, to) => {
    const label = E(text).replace(CODE, "<code>$1</code>"), plain = text.replace(CODE, "$1");
    return to.startsWith("https://") ? web(to, label) : notes.has(to) ? note(to, plain === to ? E(to) : label) : plain === to ? to : `${plain} (${to})`;
  };
  let t = String(s).replace(/[\u0001\u0002]/g, "");
  t = t.replace(LINK, (_, code, text, to, bare) => (bare ? web(bare, E(bare.replace(/^https:\/\/(github\.com\/)?/, ""))) : text ? link(text, to) : notes.has(code) ? note(code) : hold(`<code>${E(code)}</code>`)));
  t = t.replace(NOTE, (n) => (notes.has(n) ? note(n) : n));
  t = E(t).replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>").replace(/(^|[\s(])\*([^*\s][^*]*)\*(?=$|[\s.,;:!?)])/g, "$1<em>$2</em>");
  return t.replace(/\u0001(\d+)\u0002/g, (_, n) => kept[n]);
}

const box = (x) => `<svg viewBox="0 0 17 17" role="img" aria-label="${x ? "done" : "not done"}"><rect x="1.5" y="1.5" width="14" height="14" rx="3" fill="none" stroke="currentColor" stroke-opacity=".5" stroke-width="1.5"/>${x ? '<path d="M4 9l3 3 6-7" fill="none" stroke="var(--jade)" stroke-width="2.4" stroke-linecap="round"/>' : ""}</svg>`;

/// The Markdown agents write: headings, lists, checklists, quotes, tables and code.
export function md(text, notes) {
  const say = (s) => inline(s, notes), out = [];
  let list = "", para = [], quote = [], table = [], code = null;
  const cells = (l) => l.trim().replace(/^\||\|$/g, "").split(/(?<!\\)\|/).map((c) => say(c.trim().replace(/\\\|/g, "|")));
  const end = () => {
    if (para.length) out.push(`<p>${say(para.join(" "))}</p>`);
    if (quote.length) out.push(`<blockquote>${say(quote.join(" "))}</blockquote>`);
    if (table.length > 1 && /^[\s|:-]+$/.test(table[1])) {
      const [head, , ...rows] = table;
      out.push(`<table><thead><tr>${cells(head).map((c) => `<th>${c}</th>`).join("")}</tr></thead><tbody>${rows.map((r) => `<tr>${cells(r).map((c) => `<td>${c}</td>`).join("")}</tr>`).join("")}</tbody></table>`);
    } else for (const l of table) out.push(`<p>${say(l)}</p>`);
    if (list) out.push(`</${list}>`);
    list = "";
    para = []; quote = []; table = [];
  };
  for (const l of String(text).replace(/\r/g, "").replace(/<!--[^]*?-->/g, "").split("\n")) {
    if (code) {
      if (l.trim().startsWith("```")) { out.push(`<pre>${E(code.join("\n"))}</pre>`); code = null; } else code.push(l);
      continue;
    }
    let m;
    if (l.trim().startsWith("```")) { end(); code = []; }
    else if (!l.trim()) end();
    else if ((m = l.match(/^(#{1,6})\s+(.*)/))) { end(); const h = m[1].length > 1 ? 2 : 1; out.push(`<h${h}>${say(m[2])}</h${h}>`); }
    else if (/^\s*([-*_])(\s*\1){2,}\s*$/.test(l)) end();
    else if ((m = l.match(/^\s*(?:[-*+]|(\d+)[.)])\s+(.*)/))) {
      const kind = m[1] ? "ol" : "ul";
      if (list !== kind) { end(); list = kind; out.push(m[1] && m[1] !== "1" ? `<ol start="${m[1]}">` : `<${kind}>`); }
      const c = m[2].match(/^\[([ xX])\]\s+(.*)/);
      out.push(c ? `<li class="c">${box(c[1] !== " ")}${say(c[2])}</li>` : `<li>${say(m[2])}</li>`);
    } else if ((m = l.match(/^>\s?(.*)/))) { if (!quote.length) end(); quote.push(m[1]); }
    else if (l.trim().startsWith("|")) { if (!table.length) end(); table.push(l); }
    else if (list && /^\s+\S/.test(l)) out.push(out.pop().replace(/<\/li>$/, ` ${say(l.trim())}</li>`));
    else { if (list || quote.length || table.length) end(); para.push(l); }
  }
  if (code) out.push(`<pre>${E(code.join("\n"))}</pre>`);
  end();
  return out.join("");
}

export function diff(text) {
  const lines = text.split("\n").filter((l) => !/^(diff |index |--- |\+\+\+ |old mode|new mode|new file|deleted file|similarity|\\ )/.test(l));
  const more = lines.length - 4000;
  return `<pre class="diff">${lines.slice(0, 4000).map((l) => (l.startsWith("@@") ? `<span class="at">${E(l.replace(/^@@ -\d+(?:,\d+)? \+(\d+).*?@@ ?/, "Line $1  "))}</span>` : `<span class="${l[0] === "+" ? "add" : l[0] === "-" ? "cut" : ""}">${E(l) || " "}</span>`)).join("")}</pre>${more > 0 ? `<p class="meta">${more} more lines are not shown.</p>` : ""}`;
}
