// Loaded into every Pi process Mazu starts. It adds the few tools a role needs and holds risky actions
// until the user answers. Every question goes to Mazu's Rust core through Pi's dialog protocol.
import { existsSync, realpathSync } from "node:fs";
import { dirname, isAbsolute, relative, resolve } from "node:path";
import { Type } from "typebox";

const role = process.env.MAZU_ROLE ?? "";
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
  [/\bcurl\b[^|;\n]*(\s-X\s*(POST|PUT|PATCH|DELETE)|\s(-d|--data\S*|-F|--form|-T|--upload-file)\b)/i, "sends data out"],
];

const real = (p: string): string => (existsSync(p) ? realpathSync(p) : resolve(real(dirname(p)), relative(dirname(p), p)));
const outside = (cwd: string, p: string) => {
  const r = relative(real(cwd), real(resolve(cwd, p)));
  return r === ".." || r.startsWith("../") || r.startsWith("..\\") || isAbsolute(r);
};

export default function (pi: any) {
  const tool = (name: string, description: string, parameters: any, ends = false) =>
    pi.registerTool({
      name, label: name, description, parameters,
      async execute(_id: string, p: any, _signal: any, _update: any, ctx: any) {
        const text = (await ctx.ui.input(`mazu:${name}`, JSON.stringify(p))) ?? "Stopped.";
        return { content: [{ type: "text", text }], details: {}, ...(ends ? { terminate: true } : {}) };
      },
    });

  if (role === "lead") {
    tool("start_ensemble", "Send an ensemble to do work. It runs on its own and you are told when it is finished.", Type.Object({
      ensemble: Type.String({ description: "The ensemble's id, for example build or research" }),
      task: Type.String({ description: "Everything the ensemble needs: the goal, what done looks like, limits, and files to read. It can't see this chat." }),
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

  pi.on("tool_call", async (e: any, ctx: any) => {
    const ask = async (why: string, what: string) => {
      const ok = await ctx.ui.confirm("mazu:gate", JSON.stringify({ why, what }));
      if (!ok) return { block: true, reason: "The user said no. Don't try another way around it. Carry on without it, or say what is blocked." };
    };
    if (e.toolName === "bash" || e.toolName === "powershell") {
      const command = String(e.input.command ?? "");
      const hit = asksFirst.find(([r]) => r.test(command));
      if (hit) return ask(hit[1], command);
    }
    if (e.toolName === "write" || e.toolName === "edit") {
      const p = String(e.input.path ?? "");
      if (outside(ctx.cwd ?? process.cwd(), p)) return ask("changes a file outside this project", p);
    }
  });
}
