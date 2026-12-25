// Loaded into every Pi agent Mazu starts. It adds the few tools a role needs, tells Mazu what this Pi is signed
// in to, runs the user's hooks, and holds risky actions until the user answers. Everything goes to Mazu's Rust core through Pi's dialogs.
import { exec } from "node:child_process";
import { existsSync, readFileSync, realpathSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { Type } from "typebox";

const role = process.env.MAZU_ROLE ?? "", mode = process.env.MAZU_MODE ?? "auto";
const asksFirst: [RegExp, string][] = [
  [/\bgit(\s+-{1,2}\S+(\s+[^-\s]\S*)?)*\s+push\b/i, "sends code to a remote"],
  [/\b(npm|pnpm|yarn|bun|cargo|gem|twine|poetry|uv)\b[^|;&\n]*\bpublish\b/i, "publishes a package"],
  [/\bgh\s+(pr|issue|release|repo|workflow|run|gist|secret|auth)\b(?!\s+(list|view|status|diff|checks)\b)/i, "changes something on GitHub"],
  [/\bgh\s+api\b[^|;\n]*\s(-X|--method|-f|-F|--field|--raw-field|--input)\b/i, "changes something on GitHub"],
  [/\b(vercel|wrangler|netlify|flyctl|fly|firebase|terraform|kubectl|heroku)\b/i, "touches a live service"],
  [/\brm\s+(-[a-z]*\s+)*-[a-z]*[rf]/i, "deletes files"],
  [/\b(rmdir|rd|del|erase)\s+\/[sqf]/i, "deletes files"],
  [/\bRemove-Item\b/i, "deletes files"],
  [/\bfind\b[^|;\n]*\s-delete\b/i, "deletes files"],
  [/\bgit\s+(reset\s+--hard|clean\b|checkout\s+--|restore\b|branch\s+-D)/i, "throws away work"],
  [/\b(sudo|doas|runas)\b/i, "uses admin rights"],
  [/\b(ssh|scp|rsync|sftp)\b/i, "reaches another computer"],
  [/(^|[;&|(]\s*)(pi|claude|codex|grok|opencode|gemini|aider)\s+(?!(-v|--version|-h|--help)\b)/i, "starts another agent, which Mazu can't watch"],
  [/\bcurl\b[^|;\n]*(\s-X\s*(POST|PUT|PATCH|DELETE)|\s(-d|--data\S*|-F|--form|-T|--upload-file)\b)/i, "sends data out"],
];

// In "ask" mode only commands that plainly read go ahead: one known program, nothing chained or redirected.
const reads = /^\s*(ls|dir|pwd|cat|type|head|tail|wc|rg|grep|which|where|echo|git\s+(status|diff|log|show|blame|ls-files|rev-parse)|gh\s+(issue|pr|run|release)\s+(list|view|status|diff|checks))\b[^|;&<>`$(){\r\n]*$/i;
// Even git and rg can write a file or start a program, by an option or by a file that is named like one.
const plainly = (c: string) => reads.test(c) && !/\s--(ou|ext|textc|hostname|pre[\s=])/i.test(c.replace(/["'\\^]/g, ""))
  && !(/^\s*(git|rg)\b/i.test(c) && /[*?[]/.test(c.replace(/"[^"]*"|'[^']*'/g, "_")));

const real = (p: string): string => (existsSync(p) ? realpathSync(p) : resolve(real(dirname(p)), relative(dirname(p), p)));
const outside = (cwd: string, p: string) => {
  const r = relative(real(cwd), real(resolve(cwd, p)));
  return r === ".." || r.startsWith("../") || r.startsWith("..\\") || isAbsolute(r);
};

// Where Mazu and Pi keep their own settings. Only the user changes those, whatever the mode and the list say.
const homes = [process.env.MAZU_HOOKS ? dirname(process.env.MAZU_HOOKS) : "", process.env.PI_CODING_AGENT_DIR || join(homedir(), ".pi", "agent")].filter(Boolean);
const ours = (p: string) => homes.some((h) => !outside(h, p)) && !/^(sessions|work)([\\/]|$)/.test(relative(real(homes[0]), real(p)));
const oursIn = /\b(allowed|hooks)\.json\b|\.pi[\\/]+agent\b/i;

// What "Always allow" offers for a command: its first two words, or the exact command when that would allow too much.
const wraps = /^(sh|bash|zsh|fish|dash|cmd|powershell|pwsh|env|xargs|eval|exec|time|nohup|npx|bunx|rm|mv|cp|dd|kill|chmod|chown)(\.exe)?$/i;
const offer = (c: string) => {
  const m = c.match(/^([\w./-]+)\s+([a-z][\w:.@/-]*)(?=\s|$)/i);
  return m && !/[|;&<>`$(){}\r\n]/.test(c) && !wraps.test(m[1].split("/").at(-1)!) ? `${m[1]} ${m[2]} *` : c;
};

/// What stands in the way of a call. `kind` and `text` are what the list is asked about, `rule` is what it would get.
type Held = { why: string; what: string; kind?: string; text?: string; rule?: string; hit?: RegExp };

export default function (pi: any) {
  const tool = (name: string, description: string, parameters: any, ends = false) =>
    pi.registerTool({
      name, label: name, description, parameters,
      async execute(_id: string, p: any, _signal: any, _update: any, ctx: any) {
        const text = (await ctx.ui.input(`mazu:${name}`, JSON.stringify(p))) ?? "Stopped.";
        return { content: [{ type: "text", text }], details: {}, ...(ends ? { terminate: true } : {}) };
      },
    });

  if (role === "lead" && mode === "plan") {
    tool("propose_plan", "Show the user your plan and ask for a yes. Nobody changes anything before that.", Type.Object({
      plan: Type.String({ description: "The whole plan in Markdown: the goal, the steps, what will change, and how it will be checked" }),
    }), true);
  } else if (role === "lead") {
    tool("start_ensemble", "Send an ensemble to do work. It runs on its own and you are told when it is finished.", Type.Object({
      ensemble: Type.String({ description: "The ensemble's id, for example build or research" }),
      task: Type.String({ description: "Everything the ensemble needs: the goal, what done looks like, limits, and files to read. It can't see this chat." }),
    }));
  }
  if (role === "lead") {
    tool("remember", "Keep one fact for every future session: a preference, a decision or a lesson that will still be true. Never a secret, and nothing the project's files already say. The user says yes or no to it.", Type.Object({
      fact: Type.String({ description: "One plain sentence" }),
    }));
    tool("ask_user", "Ask the user to decide between two things. The answer arrives later as a message.", Type.Object({
      question: Type.String({ description: "One short question" }),
      why: Type.String({ description: "One or two plain sentences: what you know and what each choice means" }),
      yes: Type.String({ description: "The choice you recommend, as a short button label" }),
      no: Type.String({ description: "The other choice, as a short button label" }),
    }));
    tool("write_note", "Replace a note in the session folder. Use goal.md for what done looks like and decisions.md for each choice and its reason.", Type.Object({
      file: Type.String({ description: "goal.md, decisions.md, or a new .md name" }),
      text: Type.String({ description: "The whole file, in Markdown" }),
    }));
  }
  if (role === "worker") {
    tool("hand_over", "Hand your finished work to the checker. Call this once, at the end.", Type.Object({
      summary: Type.String({ description: "Two or three short, plain sentences for the user: what is different now, how to try it, and anything you could not do. The checker reads the changes itself, so leave the details out." }),
      report: Type.Optional(Type.String({ description: "For research: the full report in Markdown, with a source for every claim" })),
    }), true);
  }
  if (role === "checker") {
    tool("verdict", "Give your verdict. Call this once, at the end.", Type.Object({
      pass: Type.Boolean({ description: "true only if every check that matters passed" }),
      checks: Type.Array(Type.Object({
        name: Type.String({ description: "What was checked" }),
        ok: Type.Boolean(),
        saw: Type.String({ description: "What you ran or read, and what it showed" }),
      }), { minItems: 1 }),
      findings: Type.String({ description: "What must change, most important first. Empty if it passed." }),
    }), true);
  }

  pi.on("session_start", (_e: any, ctx: any) => {
    const wanted = (process.env.MAZU_TOOLS ?? "").split(",").filter(Boolean), known = new Set(pi.getAllTools().map((t: any) => t.name));
    pi.setActiveTools([...new Set([...pi.getActiveTools(), ...wanted])].filter((n) => known.has(n)));
    const reg = ctx.modelRegistry, plans = new Set<string>();
    for (const m of reg.getAvailable()) if (reg.isUsingOAuth?.(m) && reg.getProvider?.(m.provider)?.auth?.oauth?.isSubscription !== false) plans.add(m.provider);
    ctx.ui.setStatus("mazu:facts", JSON.stringify({ plans: [...plans] }));
  });

  // The ChatGPT plan says how much of it is used with every answer.
  pi.on("provider_stream_event", (e: any, ctx: any) => {
    if (e.data?.type === "codex.rate_limits") ctx.ui.setStatus("mazu:limits", JSON.stringify(e.data));
  });

  // The user's own commands, from hooks.json. One before a tool can stop it by failing.
  let hooks: any[] = [];
  try { hooks = JSON.parse(readFileSync(process.env.MAZU_HOOKS ?? "", "utf8")).filter((h: any) => !h.off); } catch { /* none written */ }
  const run = (on: string, cwd: string, tool = "", input: unknown = {}) => Promise.all(hooks.filter((h) => h.on === on && (!h.match || new RegExp(`^(?:${h.match})$`).test(tool))).map((h) =>
    new Promise<string>((done) => exec(h.run, { cwd, timeout: 60_000, windowsHide: true, env: { ...process.env, MAZU_EVENT: on, MAZU_TOOL: tool, MAZU_INPUT: JSON.stringify(input).slice(0, 30_000) } }, (err, _out, bad) => done(err ? `${h.run} said no. ${bad.trim().slice(0, 600)}` : "")))));
  if (hooks.length && role) {
    pi.on("agent_start", (_e: any, ctx: any) => void run("start", ctx.cwd));
    pi.on("agent_end", (_e: any, ctx: any) => run("end", ctx.cwd).then(() => undefined));
    pi.on("tool_result", (e: any, ctx: any) => run("after", ctx.cwd, e.toolName, e.input).then(() => undefined));
  }

  /// Why this call has to wait, or nothing when it may go. A string says it can't happen at all.
  const check = (e: any, cwd: string): Held | string | undefined => {
    if (e.toolName === "bash" || e.toolName === "powershell") {
      const what = String(e.input.command ?? ""), text = what.trim(), run = { what, text, kind: "run" };
      if (oursIn.test(what) && !plainly(what)) return { why: "touches Mazu's or Pi's own settings", what };
      const hit = asksFirst.find(([r]) => r.test(what));
      if (hit) return { ...run, why: hit[1], rule: text, hit: hit[0] };
      return mode === "ask" && !plainly(what) ? { ...run, why: "runs a command", rule: offer(text) } : undefined;
    }
    // Another service's tool. Reading is free when the service says a tool only reads, but that is only its word for it.
    const far = e.toolName.startsWith("mcp__") ? e.toolName.slice(5).replace("__", ": ") : e.toolName === "mcp" && e.input.tool ? String(e.input.tool) : "";
    const looks = !!pi.getAllTools().find((t: any) => t.name === e.toolName)?.annotations?.readOnlyHint;
    const helper = /^(sub_?agents?|tasks?|agents?|delegate|spawn)(_|$)/i.test(e.toolName);
    if (role === "lead" && mode === "plan" && ((far && !looks) || helper)) return "This session is in plan mode, so nothing may change yet. Put this step in the plan instead.";
    if (far && (mode === "ask" || mode === "plan" || !looks)) {
      return { why: "uses a connected service", what: `${far}\n${JSON.stringify(e.toolName === "mcp" ? (e.input.args ?? {}) : e.input, null, 1)}`, kind: "tool", text: far, rule: far };
    }
    if (helper) return { why: "starts another agent, which Mazu can't watch", what: `${e.toolName}\n${JSON.stringify(e.input, null, 1)}`, kind: "tool", text: e.toolName, rule: e.toolName };
    if (e.toolName === "write" || e.toolName === "edit") {
      const what = String(e.input.path ?? "");
      if (outside(cwd, what)) {
        const at = real(resolve(cwd, what)), text = dirname(at);
        if (ours(at)) return { why: "changes Mazu's or Pi's own settings", what };
        return { why: "changes a file outside this project", what, kind: "folder", text, rule: text === dirname(text) || text === homedir() ? undefined : text };
      }
      if (mode === "ask") return { why: "changes a file", what, kind: "folder", text: ".", rule: "." };
    }
  };

  pi.on("tool_call", async (e: any, ctx: any) => {
    const no = (await run("before", ctx.cwd, e.toolName, e.input)).find(Boolean);
    if (no) return { block: true, reason: no };
    if (mode === "full") return;
    const h = check(e, ctx.cwd ?? process.cwd());
    if (!h) return;
    if (typeof h === "string") return { block: true, reason: h };
    if (h.kind) {
      const { rules = [] } = JSON.parse((await ctx.ui.input("mazu:may", JSON.stringify({ kind: h.kind, text: h.text }))) || "{}");
      // "npm run *" doesn't reach as far as "npm run x publish". A rule covers a command on the list above only when it names it.
      if (rules.some((r: string) => !h.hit || r === h.text || h.hit.test(r))) return;
    }
    const ok = await ctx.ui.confirm("mazu:gate", JSON.stringify({ why: h.why, what: h.what, rule: h.rule ? { kind: h.kind, text: h.rule } : null }));
    if (!ok) return { block: true, reason: "The user said no. Don't try another way around it. Carry on without it, or say what is blocked." };
  });
}
