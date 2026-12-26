// Setup. The first half is Pi's own settings, read and changed through Pi, so Pi in a terminal always agrees.
// The second half is Lala's: ensembles, schedules, hooks, memory, projects and how the window looks.
import { E } from "./text.js";
import { $, ago, ask, busy, call, clock, day, did, invoke, list, put, refill, sw, toast } from "./kit.js";
import { mode as wedding, wed } from "./wedding/opening.js";
import { big, written } from "./wedding/heart.js";
import { V, act, addProject, allowed, inProject, light, look, pick, refreshNow } from "./app.js";
import { back, changed, lay, places } from "./panes.js";
import { at as here, changePi, models, modes, nameOf, pi, readPi, sure } from "./compose.js";

const page = $("#setup"), nav = $("#setup-nav"), main = $("#setup-main");
const sections = [
  ["Pi, here and in a terminal"],
  ["models", "Models and accounts"], ["skills", "Skills"], ["plugins", "Plugins"], ["mcp", "MCP servers"], ["commands", "Commands"], ["rules", "Instructions"], ["behaviour", "Behaviour"],
  ["Lala"],
  ["guard", "Guardrails"], ["ensembles", "Ensembles"], ["schedules", "Schedules"], ["hooks", "Hooks"], ["memory", "Memory"], ["projects", "Projects"], ["archive", "Archive"], ["look", "Look and keys"],
];
let on = "models", again = null, where = "", own = null, found = null, tried = null, text = null, moving = "";
const k = () => pi[where];

export const isOpen = () => !page.hidden;
export function openSetup(section = on) {
  if (page.hidden) where = here();
  if (!inProject(where)) where = "";
  again ??= places();
  page.hidden = false;
  $(".panes").hidden = true;
  document.body.dataset.setup = "";
  go(section);
}
export function closeSetup() {
  page.hidden = true;
  if (on === "why") on = "models"; // only the heart opens that one
  $(".panes").hidden = false;
  delete document.body.dataset.setup;
  lay();
  again?.();
  again = null;
  refreshNow();
  $("#m").focus();
}

async function go(section) {
  if (text && text.now !== text.was && !(await ask({ title: "Leave without saving?", text: `Your changes to ${text.title} aren't saved.`, yes: "Leave", no: "Stay", bad: true }))) return;
  [on, text, tried, found] = [section, null, null, null];
  page.dataset.pane = "main";
  draw();
  main.parentElement.scrollTop = 0;
  if (["rules", "memory"].includes(on)) return openText(on, "");
  if (on === "why") return;
  if (on === "hooks") await readHooks();
  if (sections.findIndex((s) => s[0] === on) > 8) return refreshOwn();
  if (!k()) await readPi(where);
  draw();
  if (k()?.saved) rest = readPi(where, true).then(redraw);
  if (on === "plugins") refreshOwn();
}
/// Lala keeps only a part of what Pi said, so Pi has to say the rest again. This is that reading.
let rest = null;
/// Read Pi after a change. A reading from before the change can't count as the new one.
const readAgain = async () => { await rest; return readPi(where, true); };
async function refreshOwn() {
  own = (await call("own")) ?? own;
  draw();
}
export const redraw = () => isOpen() && !text && draw();

// ---- parts

const head = (title, about, extra = "") => `<header><div><h1>${title}</h1><p>${about}</p></div>${extra}</header>`;
const item = (name, about, tools = "", more = "") => `<article><div><h3>${E(name)}</h3>${about ? `<p>${about}</p>` : ""}${more}</div><div class="tools">${tools}</div></article>`;
const btn = (label, data, bad) => `<button class="link${bad ? " danger" : ""}" ${data} data-k="${E(data)}">${E(label)}</button>`;
const none = (t) => `<p class="note">${t}</p>`;
const scope = () => `<select id="where" aria-label="Show for" data-k="where"><option value="">Everywhere</option>${V.projects.map((p) => `<option value="${E(p.id)}"${p.id === where ? " selected" : ""}>${E(p.name)}</option>`).join("")}</select>`;
/// A project can bring its own skills, plugins and servers. They stay off until the user trusts it.
const trust = () => (!where || !k()?.wants ? "" : k().trusted ? `<p class="note">You trust ${E(inProject(where).name)}, so its own Pi files load. ${btn("Stop trusting it", 'data-do="trust"')}</p>` : `<div class="ask"><h3>${E(inProject(where).name)} brings its own Pi files</h3><p>Skills, plugins or servers inside this project can run programs on your computer. They stay off until you trust it.</p><div>${btn("Trust it", 'data-do="trust" data-on="1"')}</div></div>`);
const from = (r) => [r.scope === "project" ? "This project" : "", r.from && r.from !== "builtin" ? `from ${r.from.replace(/^npm:/, "")}` : r.from === "builtin" ? "part of Pi" : ""].filter(Boolean).join(", ");
const short = (p) => p.replaceAll("\\", "/");
/// Files of the user's own in Pi's folder can be edited here. Files that came with a package can't.
const mineToEdit = (r, tail) => !r.from && short(r.path) === `${short(k().dir)}/${tail}`;

const draws = {
  models: () => {
    const c = k(), yes = c.providers.filter((p) => p.on);
    const how = (p) => [p.plan ? "On your plan" : p.from === "environment" ? `Key from ${p.label || "your environment"}` : "API key", `${c.models.filter((m) => m.provider === p.id).length} models`].join(", ");
    return head("Models and accounts", "Pi's own models and sign-ins. Pi keeps your sign-ins and keys, and a key you type here goes straight to Pi.") + (c.problem ? `<p class="bad">${E(c.problem)}</p>` : "") +
      item("Default model", `Every new session starts with this, and so does Pi in a terminal.`, `<button class="btn quiet" id="set-model" data-do="model" data-k="set-model">${c.model ? E(nameOf(c.model, where) + (c.thinking && c.thinking !== "off" ? `, ${c.thinking}` : "")) : "Pick one"}</button>`) +
      `<h2>Signed in</h2>${yes.map((p) => item(p.name, E(how(p)), p.from === "stored" || p.from === "" ? btn("Sign out", `data-do="logout" data-id="${E(p.id)}"`) : p.from === "models_json_key" || p.from === "models_json_command" ? btn("Edit", `data-do="provider" data-id="${E(p.id)}"`) + btn("Remove", `data-do="provider-off" data-id="${E(p.id)}"`) : "")).join("") || none("Nobody yet. Add an account to begin.")}
      <div class="act"><button class="btn go" id="login" data-do="login" data-k="login">Add an account</button><button class="btn quiet" data-do="provider" data-k="provider">Add your own provider</button></div>`;
  },
  skills: () => {
    const l = k().resources.filter((r) => r.kind === "skills");
    return head("Skills", "What Pi can teach an agent when it needs it. Type / in a session to use one yourself.", scope()) + trust() +
      (l.map((r) => item(r.name, E(r.about), (mineToEdit(r, `skills/${r.name}/SKILL.md`) ? btn("Edit", `data-do="edit" data-kind="skill" data-id="${E(r.name)}"`) : "") + sw(r.on, `data-do="turn" data-kind="skills" data-path="${E(r.path)}"`, r.name), from(r) ? `<small>${E(from(r))}</small>` : "")).join("") || none("No skills yet.")) +
      `<div class="act"><button class="btn quiet" data-do="new" data-kind="skill">Write a skill</button></div>`;
  },
  plugins: () => {
    const c = k(), loose = c.resources.filter((r) => r.kind === "extensions" && (!r.from || r.from === "builtin")), have = new Set(c.packages.map((p) => p.source.replace(/^npm:/, "").replace(/(.)@[^@/]*$/, "$1")));
    const list = found ?? own?.picks ?? [];
    return head("Plugins", "A plugin can do anything you can do on this computer, so read it before you add it.", scope()) + trust() +
      (c.packages.map((p) => item(p.name, E(p.about), btn("Update", `data-do="update" data-id="${E(p.source)}"`) + btn("Remove", `data-do="remove" data-id="${E(p.source)}" data-scope="${p.scope}"`) + (p.scope === "user" ? sw(p.on, `data-do="package" data-id="${E(p.source)}"`, p.name) : ""), `<small>${E([p.version, p.scope === "project" ? "This project" : ""].filter(Boolean).join(", "))}</small>`)).join("") || none("No plugins yet.")) +
      loose.map((r) => item(r.name.replace("builtin:", ""), "", sw(r.on, `data-do="turn" data-kind="extensions" data-path="${E(r.path)}"`, r.name), `<small>${E(from(r) || r.path)}</small>`)).join("") +
      `<h2>Add a plugin</h2><form class="hunt-for" id="plug-find"><input class="find" type="search" name="q" placeholder="Search every Pi plugin on npm" aria-label="Search every Pi plugin on npm" data-k="plug-q"><button class="btn quiet">Search</button></form>` +
      (list.length ? list.map((p) => item(p.name, E(p.about ?? ""), have.has(p.name) ? "<span>Installed</span>" : btn("Add", `data-do="install" data-id="${E(p.name)}" data-version="${E(p.version)}" data-picked="${p.integrity ? 1 : ""}"`), `<small>${p.integrity ? "Picked for Lala, " : ""}${E([p.version, p.by ? `by ${p.by}` : ""].filter(Boolean).join(", "))}${p.integrity ? "" : `, <span class="bad">not reviewed</span> ${btn("Read it", `data-url="https://www.npmjs.com/package/${E(p.name)}"`)}`}</small>`)).join("") : none(found ? "npm has no Pi plugin like that." : "Nothing is picked for Lala yet. Search to find any Pi plugin."));
  },
  mcp: () => {
    const c = k(), adapter = !c.mcpOn && c.packages?.find((p) => p.on && /mcp/.test(p.name));
    const state = (s) => { const t = tried?.find?.((x) => x.name === s.name); return t ? (t.ok ? `<span class="good">Connected, ${t.n} tools</span>` : `<span class="bad">${E(t.why)}</span>`) : ""; };
    return head("MCP servers", "Other services agents can use. In Ask first their calls wait for your yes, in Auto a model judges those that may do more than read, and in YOLO nothing waits. What you always allowed just runs.") +
      (c.mcp === null ? `<p class="bad">Pi's mcp.json has a mistake in it. ${btn("Open it", 'data-do="edit" data-kind="mcp" data-id=""')}</p>` : "") +
      (adapter ? none(`Pi's own MCP part is off, because the plugin ${E(adapter.name)} does this job.`) : "") +
      ((c.mcp ?? []).map((s) => item(s.name, E(s.target ?? "Reading Pi."), (s.web ? btn("Sign in", `data-do="mcp-login" data-id="${E(s.name)}"`) : "") + btn("Remove", `data-do="mcp-remove" data-id="${E(s.name)}"`) + sw(s.on, `data-do="mcp-on" data-id="${E(s.name)}"`, s.name), state(s) ? `<small>${state(s)}</small>` : "")).join("") || none("No servers yet.")) +
      `<div class="act"><button class="btn go" data-do="mcp-add">Add a server</button>${c.mcp?.length ? '<button class="btn quiet" data-do="mcp-try">Try them</button>' : ""}</div>`;
  },
  commands: () => {
    const c = k(), l = c.resources.filter((r) => r.kind === "prompts"), other = c.commands.filter((x) => x.source === "extension");
    return head("Commands", "Texts you use often. Type / and the name in a session. $ARGUMENTS stands for what you type after it.", scope()) + trust() +
      (l.map((r) => item("/" + r.name, E(r.about), (mineToEdit(r, `prompts/${r.name}.md`) ? btn("Edit", `data-do="edit" data-kind="prompt" data-id="${E(r.name)}"`) : "") + sw(r.on, `data-do="turn" data-kind="prompts" data-path="${E(r.path)}"`, r.name), from(r) ? `<small>${E(from(r))}</small>` : "")).join("") || none("No commands of your own yet.")) +
      `<div class="act"><button class="btn quiet" data-do="new" data-kind="prompt">Write a command</button></div>` +
      (other.length ? `<h2>From plugins</h2>${other.map((x) => item("/" + x.name, E(x.about))).join("")}` : "");
  },
  rules: () => head("Instructions", "Every agent reads this, in every project. Pi in a terminal reads it too.") + editor() + (V.projects.length ? `<h2>For one project</h2><p class="note">Each project can have its own AGENTS.md.</p>${V.projects.map((p) => item(p.name, E(p.path), btn("Edit", `data-do="edit" data-kind="project" data-id="${E(p.id)}"`))).join("")}` : ""),
  behaviour: () => {
    const s = k().settings, one = (key, name, about) => item(name, about, sw(s[key], `data-do="set" data-id="${key}"`, name));
    return head("Behaviour", "How Pi itself works, for every agent.") +
      one("compaction", "Tidy memory by itself", "When a session gets long, Pi keeps a summary and forgets the details.") +
      one("retry", "Try again after a hiccup", "When a model is busy or the connection drops.") +
      one("images", "Let models see pictures", "Turn this off to keep every picture on this computer.") +
      (s.warm ? item("Keep sessions warm", "Pi can keep a model's cache alive, when that costs less than filling it again.", `<select data-do="set" data-id="warm" aria-label="Keep sessions warm" data-k="warm">${[["off", "Never"], ["streaming", "While agents work"], ["idle", "And 30 minutes after"]].map(([v, l]) => `<option value="${v}"${v === s.warm ? " selected" : ""}>${l}</option>`).join("")}</select>`) : "") +
      one("analytics", "Send Pi's makers usage statistics", "") +
      `<p class="note">Pi ${E(k().version)}, in ${E(k().dir)}. ${btn("Read Pi again", 'data-do="again"')} ${btn("Update Pi and its plugins", 'data-do="pi-update"')}</p>`;
  },
  guard: () => {
    const s = V.settings;
    return head("Guardrails", "What agents may do before they need your yes. Each session can have its own, next to the message box.") +
      item("New sessions start with", E(modes[s.mode][1]), `<select data-do="mode" aria-label="New sessions start with" data-k="mode">${["ask", "auto", "plan", "full"].map((m) => `<option value="${m}"${m === s.mode ? " selected" : ""}>${modes[m][0]}</option>`).join("")}</select>`) +
      item("The judge", "The model that decides in Auto if a step is safe. A better model judges better, a smaller one answers sooner.", `<button class="link" data-do="judge" data-k="judge">${s.judge ? E(nameOf(s.judge, where)) : "The agent's own model"}</button>`) +
      `<h2>Always allowed</h2>` + ((own?.allowed ?? []).map((r, i) => item(allowed(r), E(r.project ? `In ${inProject(r.project)?.name ?? "a deleted project"}` : "In every project"), btn("Remove", `data-do="forbid" data-id="${i}"`))).join("") || none("Nothing yet. A question from an agent has a button that adds to this list.")) +
      `<div class="act"><button class="btn quiet" data-do="allow">Allow a command</button></div><p class="note">Lala's and Pi's own settings always ask, whatever is on this list. YOLO is the one mode where they don't.</p>`;
  },
  ensembles: () => head("Ensembles", "A worker, a checker and their limits. The checker starts fresh each round, and only a pass ends the loop.") +
    item("Names", "Lala names the members after a theme you like, and is told to keep it friendly. Ask for other names in the chat at any time.", `<select data-do="names" aria-label="What the names are about" data-k="names">${[...themes, ...(themes.some(([v]) => v === V.settings.names) ? [] : [[V.settings.names, V.settings.names]]), ["*", "Your own theme"]].map(([v, l]) => `<option value="${E(v)}"${v === V.settings.names ? " selected" : ""}>${E(l)}</option>`).join("")}</select>`) +
    (own?.ensembles.map((e) => e.problem ? item(e.id, `<span class="bad">${E(e.problem)}</span>`, btn("Edit", `data-do="edit" data-kind="ensemble" data-id="${E(e.id)}"`)) : item(e.name, E(e.about), btn("Edit", `data-do="edit" data-kind="ensemble" data-id="${E(e.id)}"`),
      `<p class="crew">${[["", e.worker, "works"], ["1", e.checker, "checks"]].map(([c, m, does]) => `<span>${E(m.name)} ${does} with <button class="link" id="mem-${E(e.id)}-${c || 0}" data-do="member" data-id="${E(e.id)}" data-checker="${c}" data-k="mem-${E(e.id)}-${c || 0}">${m.model ? E(nameOf(m.model) + (m.thinking ? `, ${m.thinking}` : "")) : "the session's model"}</button></span>`).join("")}</p><small>Up to ${e.rounds} rounds, ${e.minutes} minutes and ${(e.tokens / 1e6).toFixed(1).replace(".0", "")}M tokens. ${e.asks ? "Asks you at the end." : "Finishes by itself."}</small>`)).join("") ?? "") +
    `<div class="act"><button class="btn quiet" data-do="new" data-kind="ensemble">Make an ensemble</button></div>`,
  schedules: () => head("Schedules", "A message that starts a session by itself. It runs while Lala is open. One you missed runs once when you open Lala again.") +
    (own?.schedules.map((s) => item(s.text.split("\n")[0], E(`${inProject(s.project)?.name ?? "A deleted project"}, ${rhythm(s)}`), btn("Edit", `data-do="schedule" data-id="${E(s.id)}"`) + btn("Delete", `data-do="schedule-off" data-id="${E(s.id)}"`) + sw(s.on, `data-do="schedule-on" data-id="${E(s.id)}"`, s.text), `<small>${s.on ? `Next ${E(day(s.next).toLowerCase())}, ${E(clock(s.next))}. ` : ""}${s.last ? (V.sessions.some((x) => x.id === s.last) ? btn("Open the last one", `data-s="${E(s.last)}"`) : `Last time: ${E(s.last)}`) : ""}</small>`)).join("") || none("No schedules yet.")) +
    `<div class="act"><button class="btn go" data-do="schedule"${V.projects.length ? "" : " disabled"}>Add a schedule</button></div>`,
  hooks: () => {
    const l = hooks();
    return head("Hooks", "Your own commands that run around an agent's work. One that fails before a tool stops that tool.") +
      (l.map((h, i) => item(h.run, E(`${{ start: "When an agent starts", end: "When an agent stops", before: "Before", after: "After" }[h.on]}${h.on === "before" || h.on === "after" ? ` ${h.match || "every tool"}` : ""}`), btn("Delete", `data-do="hook-off" data-id="${i}"`) + sw(!h.off, `data-do="hook-on" data-id="${i}"`, h.run))).join("") || none("No hooks yet.")) +
      `<div class="act"><button class="btn quiet" data-do="hook">Add a hook</button></div>`;
  },
  memory: () => head("Memory", "What Lala keeps for every future session. Agents add a line when they learn something that will stay true.") + editor(),
  projects: () => head("Projects", "Folders Lala may work in. Deleting one here never touches the folder.") +
    V.projects.map((p) => item(p.name, E(p.path), btn("Rename", `data-do="p-rename" data-id="${E(p.id)}"`) + btn("Delete", `data-do="p-delete" data-id="${E(p.id)}"`, true), `<small>${[p.git_error ? `Git could not be read: ${p.git_error}` : p.git ? "" : p.unborn ? "No commit yet, so agents change it directly" : "Not in git, so agents change it directly", p.repo ?? "", p.trusted ? "Trusted" : ""].filter(Boolean).map(E).join(", ")}</small>`)).join("") +
    `<div class="act"><button class="btn go" data-do="p-add">Add a project</button></div>`,
  archive: () => {
    const l = V.sessions.filter((s) => s.settled), left = own?.copies.filter((c) => c.settled && c.title) ?? [];
    return head("Archive", "Sessions you settled. Writing in one brings it back.") +
      (left.length ? `<h2>Still taking up space</h2>${left.map((c) => item(c.title, `Its copy of the project has ${[c.loose || !c.astray ? `${c.loose} ${c.loose === 1 ? "file" : "files"} nobody committed` : "", c.astray ? `${c.astray} ${c.astray === 1 ? "commit" : "commits"} the session's branch doesn't have` : ""].filter(Boolean).join(" and ")}.`, btn("Remove the copy", `data-do="copy-off" data-id="${E(c.id)}"`, true))).join("")}<h2>All</h2>` : "") +
      (l.map((s) => item(s.title, E(`${inProject(s.project)?.name ?? ""}, ${ago(s.updated)}${ago(s.updated) === "now" ? "" : " ago"}`), btn("Open", `data-s="${E(s.id)}"`) + btn("Delete", `data-do="s-delete" data-id="${E(s.id)}"`, true))).join("") || none("Nothing settled yet."));
  },
  look: () => {
    const s = V.settings, mac = navigator.platform.startsWith("Mac"), key = (t) => t.split(" ").map((x) => `<kbd>${E(mac ? x.replace("Ctrl", "⌘").replace("Alt", "⌥") : x)}</kbd>`).join("");
    return head("Look and keys", "") +
      item("Light", "", `<select data-do="light" aria-label="Light" data-k="light">${[["", "Like the computer"], ["day", "Day"], ["night", "Night"]].map(([v, l]) => `<option value="${v}"${v === look() ? " selected" : ""}>${l}</option>`).join("")}</select>`) +
      item("The wedding", "Plays for about seven seconds when Lala opens. Any key skips it.", btn("Play it", 'data-do="wed"') + sw(wedding() !== "off", 'data-do="wedding"', "Play the wedding when Lala opens")) +
      item("Panes", "Drag the lines between them to resize. Drag the small handle on top of one to move it, or click it.", changed() ? btn("Put them back", 'data-do="panes"') : "") +
      item("Tell me when something needs me", "A notice from your computer, only while Lala is in the background.", sw(s.notify, 'data-do="notify"', "Tell me when something needs me")) +
      `<h2>Keys</h2><dl class="keys">${[["Go anywhere", "Ctrl K"], ["New session", "Ctrl N"], ["Pick a model", "Ctrl L"], ["Next thinking level", "Alt T"], ["Next mode", "Alt M"], ["Next or previous session", "Alt ↓ ↑"], ["Files, changes, terminal", "Alt 1 2 3"], ["Terminal", "Ctrl `"], ["Hide the right side", "Ctrl B"], ["Settle", "Ctrl E"], ["Setup", "Ctrl ,"], ["Bigger or smaller", "Ctrl + −"], ["New line", "Shift Enter"]].map(([t, x]) => `<dt>${t}</dt><dd>${key(x)}</dd>`).join("")}</dl>
      <p class="note">Lala keeps everything in ${E(own?.home ?? "")} and reports to nobody. ${btn("What leaves this computer", 'data-url="https://github.com/Jeff-Kazzee/lala/blob/HEAD/PRIVACY.md"')}</p>`;
  },
  why: () => `<div class="why"><canvas aria-hidden="true"></canvas><h1>Why Lala</h1>
      <p>Lala (${written}) is Chinese slang for lesbian. This app is a small celebration of gay culture, in China and everywhere.</p>
      ${btn("Chinese Rainbow Network", 'data-url="https://chineserainbownetwork.org/en"')}</div>`,
};

function draw() {
  put(nav, sections.map(([id, name]) => (name ? `<button class="row" data-section="${id}" data-k="sec ${id}" aria-current="${id === on}"><span>${name}</span></button>` : `<h2>${id}</h2>`)).join(""));
  if (text?.alone) return put(main, `<header><div><h1>${E(text.title)}</h1><p>${E(text.path)}</p></div>${text.fresh ? "" : ["prompt", "skill", "ensemble"].includes(text.kind) ? btn("Delete", 'data-do="text-delete"', true) : ""}</header>${editor()}`);
  const first = sections.findIndex((s) => s[0] === on) < 8, wait = first && !["rules", "why"].includes(on) && (!k() || (on === "plugins" && !k().packages));
  put(main, wait ? none("Reading Pi. This takes a few seconds the first time.") : draws[on]());
  if (on === "why") big(main.querySelector("canvas"));
  main.toggleAttribute("aria-busy", !!moving);
}

// ---- text files

const editor = () => (text ? `<textarea class="edit" id="edit" aria-label="${E(text.title)}" spellcheck="false">${E(text.was)}</textarea><div class="act"><button class="btn go" data-do="save">Save</button>${text.alone ? '<button class="btn quiet" data-do="leave">Back</button>' : ""}<span class="meta" id="saved" role="status"></span></div>` : none("Reading."));
async function openText(kind, name, o = {}) {
  const t = await call("text", { kind, name });
  if (!t) return;
  text = { kind, name, was: o.fresh ?? t.text, real: t.text, now: o.fresh ?? t.text, path: t.path, title: o.title ?? name, ...o };
  draw();
  $("#edit")?.addEventListener("input", (e) => { text.now = e.target.value; $("#saved").textContent = ""; });
}
async function saveText() {
  if (!(await did("save_text", { kind: text.kind, name: text.name, was: text.real, text: text.now }))) return;
  text.real = text.was = text.now;
  text.fresh = undefined;
  $("#saved").textContent = "Saved.";
  if (!["memory", "hooks"].includes(text.kind)) readAgain();
}
const blank = {
  skill: (n) => `---\nname: ${n}\ndescription: Say when an agent should use this.\n---\n\nSay what to do, step by step.\n`,
  prompt: () => "---\ndescription: Say what this does.\n---\n\n$ARGUMENTS\n",
};

let hookText = "";
const hooks = () => { try { return JSON.parse(hookText || "[]"); } catch { return []; } };
async function saveHooks(l) {
  const t = JSON.stringify(l, null, 2) + "\n";
  if (await did("save_text", { kind: "hooks", name: "", was: hookText, text: t })) hookText = t;
  draw();
}
const days = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const rhythm = (s) => ({ hour: `every hour at ${s.at.slice(2)}`, day: `every day at ${s.at}`, weekday: `Monday to Friday at ${s.at}`, week: `every ${days[s.day]} at ${s.at}` })[s.every];

// ---- what the buttons do

/// Do something in Pi that takes a while, with what it says on the way.
async function slowly(title, step) {
  waiting = busy(title, () => invoke("desk_stop"));
  const v = await changePi(step, where);
  waiting?.close();
  waiting = null;
  draw();
  return v;
}
let waiting = null;
/// Pi asks or tells something while Setup waits for it: a sign-in page, a code, a key.
export async function deskEvent({ what, id, body }) {
  if (what === "progress") waiting?.say(String(body));
  else if (what === "open") waiting?.say(body.text, body.url);
  else if (what === "form") {
    const f = body.options?.length ? { name: "v", label: body.title, options: body.options.map((o) => [o, o]) } : { name: "v", label: body.title, type: body.secret ? "password" : "text", place: body.hint ?? "" };
    const v = await ask({ title: body.secret ? "Paste the key" : "Pi asks", text: body.text ?? "", fields: body.method === "confirm" ? [] : [f], yes: "Continue" });
    call("desk_answer", { id, yes: !!v, text: v?.v ?? null });
  }
}
/// Show a switch as moved at once. Pi needs a few seconds to agree.
async function move(el, step) {
  moving = "1";
  el.disabled = true;
  const ok = await changePi(step, where);
  moving = "";
  if (!ok) el.checked = !el.checked;
  el.disabled = false;
  draw();
}

const themes = [["sea birds", "Sea birds"], ["stars and constellations", "Stars"], ["sailors and explorers of long ago", "Old sailors"], ["rivers", "Rivers"], ["", "No names, just roles"]];
/// Show a dropdown as it was drawn. It takes a new one: WebKit keeps the user's last choice, and says nothing when it is picked again.
function putBack(el) {
  const fresh = el.cloneNode(true), had = el === document.activeElement;
  el.replaceWith(fresh);
  if (had) fresh.focus({ preventScroll: true });
}
/// Save one of Lala's own settings.
const keepSet = async (x) => { await did("set", { settings: { ...V.settings, ...x } }); await refreshNow(); draw(); };

const does = {
  model: (_, el) => models(el, { p: where, on: k().model, thinking: () => k().thinking, think: (t) => changePi({ do: "model", model: k().model, thinking: t }, where).then(() => { draw(); refill(); }), done: (key) => slowly("Changing Pi's default model", { do: "model", model: key }) }),
  login: (_, el) => {
    const l = k().providers.flatMap((p) => [p.oauth && { id: p.id, label: p.name, hint: "with your plan or account", group: "Sign in", key: false }, p.key && { id: p.id, label: p.name, hint: "with an API key", group: "API key", key: true }]).filter(Boolean).sort((a, b) => a.key - b.key || a.label.localeCompare(b.label));
    list(el, { label: "Providers", search: "Find a provider", items: l, wide: 400, up: true, pick: async (x) => { if (await slowly(`Signing in to ${x.label}`, { do: "login", provider: x.id, key: x.key })) toast(`Signed in to ${x.label}.`); } });
  },
  logout: async (d) => { const p = k().providers.find((p) => p.id === d.id); if (await ask({ title: `Sign out of ${p.name}?`, text: "Pi in a terminal is signed out too.", yes: "Sign out" })) slowly(`Signing out of ${p.name}`, { do: "logout", provider: d.id }); },
  provider: async (d) => {
    const t = await call("text", { kind: "models", name: "" }), old = d.id ? JSON.parse(t.text || "{}").providers?.[d.id] ?? {} : {};
    const v = await ask({
      title: d.id ? `Change ${d.id}` : "Add your own provider", text: "Any service or program that speaks one of these. Pi keeps it in models.json.", yes: "Save",
      fields: [...(d.id ? [] : [{ name: "id", label: "Short name", place: "local", need: true }]), { name: "url", label: "Address", type: "url", value: old.baseUrl, place: "http://localhost:11434/v1", need: true },
        { name: "api", label: "It speaks", value: old.api, options: [["openai-completions", "OpenAI Chat Completions"], ["openai-responses", "OpenAI Responses"], ["anthropic-messages", "Anthropic Messages"], ["google-generative-ai", "Google Generative AI"]] },
        { name: "key", label: "API key", type: "password", hint: d.id ? "Leave it empty to keep the one you have." : "Leave it empty if it needs none." }, { name: "models", label: "Model names", type: "long", rows: 3, value: old.models?.map((m) => m.id).join("\n"), hint: "One on each line.", need: true }],
    });
    if (v) slowly("Saving", { do: "provider", id: d.id ?? v.id.trim(), name: old.name, url: v.url.trim(), api: v.api, key: v.key, models: v.models.split(/[\n,]/).map((m) => m.trim()).filter(Boolean) });
  },
  "provider-off": async (d) => { if (await ask({ title: `Remove ${d.id}?`, text: "Its address, key and models are taken out of Pi's models.json.", yes: "Remove", bad: true })) slowly("Removing it", { do: "provider", id: d.id, off: true }); },
  turn: (d, el) => move(el, { do: "turn", kind: d.kind, path: d.path, on: el.checked }),
  package: (d, el) => move(el, { do: "package-on", source: d.id, on: el.checked }),
  "mcp-on": (d, el) => move(el, { do: "mcp-on", name: d.id, on: el.checked }),
  set: (d, el) => move(el, { do: "set", key: d.id, value: el.type === "checkbox" ? el.checked : el.value }),
  trust: (d) => slowly(d.on ? "Trusting it" : "Taking the trust back", { do: "trust", on: !!d.on }).then(refreshNow),
  update: (d) => slowly("Updating it", { do: "update", source: d.id }),
  remove: async (d) => { if (await ask({ title: `Remove ${d.id.replace(/^npm:/, "")}?`, text: "Pi in a terminal loses it too.", yes: "Remove", bad: true })) slowly("Removing it", { do: "remove", source: d.id, scope: d.scope }); },
  install: async (d) => {
    const what = `${d.id} ${d.version}`;
    if (await ask({ title: `Add ${d.id}?`, text: d.picked ? `Version ${d.version}, the exact files that were picked. Every agent and Pi in a terminal will load it.` : `Nobody reviewed ${what} for you. It can read your files, use your accounts and run programs. Every agent and Pi in a terminal will load it.`, yes: d.picked ? "Add it" : "Add it anyway", bad: !d.picked }))
      if (await slowly(`Adding ${what}`, { do: "install", source: `npm:${d.id}@${d.version}` })) toast(`Added ${what}. New messages use it.`);
  },
  "mcp-add": async () => {
    const v = await ask({ title: "Add a server", yes: "Add it", fields: [{ name: "name", label: "Short name", need: true, place: "docs" }, { name: "target", label: "Web address or command", need: true, place: "https://example.com/mcp", hint: "For a program on this computer, type the command that starts it. It runs as you." }, { name: "extra", label: "Headers or environment", type: "long", rows: 2, hint: "One NAME=value on each line, if it needs any." }] });
    if (v && (await did("add_mcp", { name: v.name.trim(), target: v.target.trim(), extra: v.extra.split("\n").filter((l) => l.trim()) }))) { await readAgain(); draw(); }
  },
  "mcp-remove": async (d) => { if ((await ask({ title: `Remove ${d.id}?`, yes: "Remove", bad: true })) && (await did("remove_mcp", { name: d.id }))) { await readAgain(); draw(); } },
  "mcp-login": async (d) => { const b = busy(`Signing in to ${d.id}`); b.say("Finish signing in in your browser."); if (await did("sign_in_mcp", { name: d.id })) toast(`Signed in to ${d.id}.`); b.close(); },
  "mcp-try": async () => {
    const b = busy("Connecting to your servers"), r = await call("try_mcp");
    b.close();
    if (!r) return;
    const all = Array.isArray(r) ? r : r.servers ?? Object.entries(r).map(([name, v]) => ({ name, ...v }));
    tried = all.map((s) => { const n = s.toolCount ?? (Array.isArray(s.tools) ? s.tools.length : s.tools), why = s.error?.message ?? s.error ?? ""; return { name: s.name, ok: !why && !/fail|error|disconnect/i.test(s.status ?? s.state ?? ""), n: n ?? 0, why: String(why || s.status || s.state || "It didn't answer.") }; });
    draw();
  },
  again: async () => { await readAgain(); draw(); toast("Read Pi again."); },
  "pi-update": () => { closeSetup(); act.terminal("pi update"); },
  edit: (d) => openText(d.kind, d.id ?? "", { alone: true, title: d.kind === "project" ? `Instructions for ${inProject(d.id).name}` : d.id || d.kind + ".json" }),
  new: async (d) => {
    const v = await ask({ title: { skill: "Write a skill", prompt: "Write a command", ensemble: "Make an ensemble" }[d.kind], yes: "Go on", fields: [{ name: "n", label: "Short name", need: true, place: { skill: "release-notes", prompt: "review", ensemble: "docs" }[d.kind] }] });
    if (!v) return;
    const n = v.n.trim().toLowerCase().replace(/\s+/g, "-"), fresh = d.kind === "ensemble" ? (await call("text", { kind: "ensemble", name: "build" }))?.text.replace(/^name = .*$/m, `name = ${JSON.stringify(v.n.trim())}`) : blank[d.kind](n);
    openText(d.kind, n, { alone: true, title: n, fresh });
  },
  save: saveText,
  leave: () => go(on),
  "text-delete": async () => {
    if ((await ask({ title: `Delete ${text.name}?`, text: "The file is gone for good.", yes: "Delete", bad: true })) && (await did("delete_text", { kind: text.kind, name: text.name }))) { text = null; if (on !== "ensembles") await readAgain(); go(on); }
  },
  member: (d, el) => {
    const e = own.ensembles.find((e) => e.id === d.id), m = d.checker ? e.checker : e.worker, base = k() ?? Object.values(pi)[0];
    const save = async (model, thinking) => { if (await did("choose_member", { id: d.id, checker: !!d.checker, choice: { model, thinking } })) await refreshOwn(); };
    models(el, { p: where, on: m.model ?? base?.model, thinking: () => m.thinking ?? base?.thinking, first: m.model ? [{ label: "The session's model", run: () => save(null, null) }] : [], think: (t) => { m.thinking = t; save(m.model ?? base?.model, t); }, done: (key) => save(key, m.thinking) });
  },
  schedule: async (d) => {
    const s = own.schedules.find((s) => s.id === d.id) ?? { project: where || V.projects[0].id, text: "", every: "weekday", at: "09:00", day: 0, on: true, id: "" };
    const v = await ask({
      title: d.id ? "Change this schedule" : "Add a schedule", yes: "Save",
      fields: [{ name: "text", label: "What Lala should do", type: "long", value: s.text, need: true }, { name: "project", label: "Project", value: s.project, options: V.projects.map((p) => [p.id, p.name]) },
        { name: "every", label: "How often", value: s.every === "week" ? `week${s.day}` : s.every, options: [["hour", "Every hour"], ["day", "Every day"], ["weekday", "Monday to Friday"], ...days.map((n, i) => [`week${i}`, `Every ${n}`])] }, { name: "at", label: "At", type: "time", value: s.at, need: true, hint: "For every hour, only the minutes count." }],
    });
    if (v && (await did("save_schedule", { schedule: { ...s, ...v, every: v.every.replace(/\d$/, ""), day: +(v.every.match(/\d$/)?.[0] ?? 0) } }))) refreshOwn();
  },
  "schedule-on": async (d, el) => { await did("save_schedule", { schedule: { ...own.schedules.find((s) => s.id === d.id), on: el.checked } }); refreshOwn(); },
  "schedule-off": async (d) => { if (await ask({ title: "Delete this schedule?", text: "Sessions it already started stay.", yes: "Delete", bad: true })) { await did("delete_schedule", { id: d.id }); refreshOwn(); } },
  hook: async () => {
    const v = await ask({ title: "Add a hook", text: "The command runs in the project's folder. LALA_TOOL and LALA_INPUT tell it what the agent is doing.", yes: "Add it", fields: [{ name: "on", label: "When", options: [["before", "Before a tool runs"], ["after", "After a tool ran"], ["start", "When an agent starts"], ["end", "When an agent stops"]] }, { name: "match", label: "Which tool", place: "write|edit", hint: "Empty means every tool." }, { name: "run", label: "Command", need: true, place: "npm run format" }] });
    if (v) saveHooks([...hooks(), { on: v.on, ...(v.match ? { match: v.match } : {}), run: v.run }]);
  },
  "hook-on": (d, el) => saveHooks(hooks().map((h, i) => (i === +d.id ? { ...h, off: el.checked ? undefined : true } : h))),
  "hook-off": (d) => saveHooks(hooks().filter((_, i) => i !== +d.id)),
  "p-add": async () => { if (await addProject()) draw(); },
  "p-rename": async (d) => { await act.renameProject(d.id); draw(); },
  "p-delete": async (d) => { if (await act.deleteProject(d.id)) { if (where === d.id) where = ""; draw(); } },
  "s-delete": async (d) => { if (await act.remove(d.id)) refreshOwn(); },
  "copy-off": async (d) => { if (await ask({ title: "Remove this copy?", text: "The files nobody committed are gone for good. Commits on the session's branch stay.", yes: "Remove", bad: true })) { await did("drop_copy", { id: d.id }); refreshOwn(); } },
  light: (_, el) => light(el.value),
  wed: () => wed(), // asked for, so it plays even when the computer wants less motion
  wedding: (_, el) => (el.checked ? localStorage.removeItem("wedding") : localStorage.setItem("wedding", "off")),
  panes: () => { back(); draw(); },
  notify: async (_, el) => { keepSet({ notify: el.checked }); },
  mode: async (_, el) => {
    const mode = el.value;
    putBack(el);
    if (mode !== "full" || (await sure("new sessions"))) keepSet({ mode });
  },
  names: async (_, el) => {
    let names = el.value;
    putBack(el);
    if (names === "*") names = (await ask({ title: "What should the names be about?", yes: "Use it", fields: [{ name: "v", label: "Theme", place: "kinds of tea", need: true, hint: "One line, up to 60 letters. A model picks the names, so tell Lala if one is off." }] }))?.v;
    if (names !== undefined) keepSet({ names });
  },
  judge: (_, el) => models(el, { p: where, on: V.settings.judge, first: V.settings.judge ? [{ label: "The agent's own model", run: () => keepSet({ judge: null }) }] : [], done: (judge) => keepSet({ judge }) }),
  allow: async () => {
    const v = await ask({ title: "Allow a command", yes: "Allow it", fields: [{ name: "text", label: "Command", need: true, place: "git push *", hint: "End it with a space and * to allow everything that starts like this. Risky ones have to be named: git * doesn't cover git push." }, { name: "project", label: "Where", options: [["", "In every project"], ...V.projects.map((p) => [p.id, p.name])], value: where }] });
    if (v && (await did("allow", { rule: { kind: "run", text: v.text, project: v.project || null } }))) refreshOwn();
  },
  forbid: async (d) => { if (await did("forbid", { rule: own.allowed[d.id] })) refreshOwn(); },
};

page.addEventListener("click", (e) => {
  const b = e.target.closest("button");
  if (!b) return;
  if (b.id === "setup-done") return closeSetup();
  if (b.id === "setup-list") return void (page.dataset.pane = "nav");
  if (b.dataset.section) return go(b.dataset.section);
  if (b.dataset.s) { closeSetup(); return pick(b.dataset.s); }
  if (b.dataset.url) return call("open_link", { url: b.dataset.url });
  if (b.dataset.do) does[b.dataset.do](b.dataset, b);
});
page.addEventListener("change", (e) => {
  if (e.target.id === "where") { where = e.target.value; go(on); } else if (e.target.dataset.do) does[e.target.dataset.do](e.target.dataset, e.target);
});
page.addEventListener("submit", async (e) => {
  if (e.target.id !== "plug-find") return;
  e.preventDefault();
  const q = new FormData(e.target).get("q").trim();
  found = q ? null : undefined;
  if (!q) { found = null; return draw(); }
  const b = e.target.querySelector("button");
  b.disabled = true;
  found = (await call("find_plugins", { words: q })) ?? [];
  draw();
  const box = $("[data-k=plug-q]");
  if (box) box.value = q;
});
async function readHooks() { hookText = (await call("text", { kind: "hooks", name: "" }))?.text ?? ""; }
