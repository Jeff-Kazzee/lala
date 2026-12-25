// Which commands wait for a yes. Run by dev/test.
import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
let hook;
const cwd = mkdtempSync(join(tmpdir(), "gate-")), home = mkdtempSync(join(tmpdir(), "gate-home-"));
const start = async (mode, hooks, role = "worker") => {
  Object.assign(process.env, { MAZU_MODE: mode, MAZU_ROLE: role, MAZU_HOOKS: hooks ?? join(home, "hooks.json"), PI_CODING_AGENT_DIR: join(home, "pi") });
  const { default: load } = await import(`${pathToFileURL(process.argv[2])}?${mode}${role}${hooks ? 1 : 0}`);
  load({ registerTool() {}, getAllTools: () => [{ name: "mcp__docs__read", annotations: { readOnlyHint: true } }, { name: "mcp__docs__send" }], on: (n, f) => n === "tool_call" && (hook = f) });
};
await start("auto");
mkdirSync(join(cwd, "in"));
symlinkSync(tmpdir(), join(cwd, "link"));
let last; // what the user was asked
const held = async (toolName, input, rules = []) => {
  last = undefined;
  const ui = { input: async (title, what) => (assert.equal(title, "mazu:may"), assert.ok(JSON.parse(what).text), JSON.stringify({ rules })), confirm: async (_t, what) => ((last = JSON.parse(what)), false) };
  const r = await hook({ toolName, input }, { cwd, ui });
  assert.equal(!!last, r?.block === true);
  return !!last;
};
for (const c of ["git push", "git -C x push --force", "cd a && git push origin HEAD", "npm publish", "pnpm -r publish", "gh pr merge 3", "gh pr create", "gh api -X DELETE /x", "gh release create v1", "npx vercel --prod", "wrangler deploy", "rm -rf build", "rm -f x", "rm -r -f x", "Remove-Item x", "del /q x", "find . -name x -delete", "git reset --hard", "git clean -fd", "sudo ls", "ssh box ls", "curl -X POST http://x", "curl http://x -d a=1", "claude -p hi", "cd a && pi --mode json x"])
  assert.equal(await held("bash", { command: c }), true, `should wait: ${c}`);
for (const c of ["git status", "git commit -m 'push the button'", "git diff", "npm test", "npm run build", "gh pr view 3", "gh issue list", "gh api repos/a/b", "ls -la", "rg publish", "cargo test", "curl https://example.com", "cat push.md", "git log --oneline", "pi --version", "cat pi.md"])
  assert.equal(await held("bash", { command: c }), false, `should not wait: ${c}`);
for (const [p, x] of [["a.txt", false], ["in/new/deep.txt", false], [join(cwd, "b.txt"), false], ["../c.txt", true], ["/etc/hosts", true], ["link/d.txt", true]])
  assert.equal(await held("write", { path: p }), x, `write ${p}`);
for (const [n, x] of [["mcp__docs__read", false], ["mcp__docs__send", true], ["subagent", true], ["grep", false], ["web_search", false]])
  assert.equal(await held(n, {}), x, n);

await start("ask");
for (const [c, x] of [["ls -la", false], ["git diff", false], ["rg foo src", false], ["npm test", true], ["ls; rm x", true], ["cat a > b", true], ["echo $(rm x)", true], ["git push", true], ["git log --oneline --pretty=short", false], ["rg \"a.*b\" src", false], ["ls *.js", false],
  ["git diff --output=/tmp/x README.md", true], ["git show --outp=x", true], ["git log --out'p'ut=x", true], ["git diff --{output=x,stat}", true], ["git diff *", true], ["git diff --ext-diff", true], ["rg --pre ./x.sh foo", true], ["rg --pre=./x.sh foo", true], ["echo (rm x)", true], ["ls\rrm x", true]])
  assert.equal(await held("bash", { command: c }), x, `ask first: ${c}`);
assert.equal(await held("write", { path: "a.txt" }), true);
assert.equal(await held("read", { path: "a.txt" }), false);
assert.equal(await held("mcp__docs__read", {}), true, "a service's own word is not enough here");

// What one click allows for good, and what a rule on the list reaches.
for (const [c, rule] of [["npm test -- --watch", "npm test *"], ["cargo build", "cargo build *"], ["python3 tools/x.py a", "python3 tools/x.py *"], ["make", "make"], ["node -e 'x'", "node -e 'x'"], ["sh run.sh", "sh run.sh"], ["/bin/rm notes.txt", "/bin/rm notes.txt"], ["npm test && ls", "npm test && ls"], ["git push origin main", "git push origin main"]]) {
  await held("bash", { command: c });
  assert.deepEqual(last.rule, { kind: "run", text: rule }, c);
}
for (const [c, rules, x] of [["npm test", ["npm test *"], false], ["npm run x publish", ["npm run *"], true], ["git push origin main", ["git push origin main"], false], ["git push origin main", ["git push *"], false], ["git push origin main", ["git *"], true]])
  assert.equal(await held("bash", { command: c }, rules), x, `${c} with ${rules}`);
await held("write", { path: "a.txt" });
assert.deepEqual(last.rule, { kind: "folder", text: "." });
await held("write", { path: "../notes/c.txt" });
assert.equal(last.rule.kind, "folder");
await held("write", { path: "/c.txt" });
assert.equal(last.rule, null, "never a whole disk");
// Nothing on the list reaches Mazu's or Pi's own settings.
for (const [n, i] of [["write", { path: join(home, "allowed.json") }], ["edit", { path: join(home, "pi/settings.json") }], ["bash", { command: "echo [] > ~/Mazu/allowed.json" }], ["bash", { command: "rm ~/.pi/agent/auth.json" }]]) {
  assert.equal(await held(n, i, ["*", "."]), true, JSON.stringify(i));
  assert.equal(last.rule, null, JSON.stringify(i));
}

// Planning changes nothing, so there is nothing to say yes to yet.
await start("plan", undefined, "lead");
for (const n of ["mcp__docs__send", "subagent"]) assert.ok((await hook({ toolName: n, input: {} }, { cwd, ui: {} })).reason.includes("plan mode"), n);
assert.equal(await held("mcp__docs__read", {}), true);
assert.equal(await held("read", { path: "a.txt" }), false);

await start("full");
assert.equal(await held("bash", { command: "git push" }), false);
assert.equal(await held("write", { path: "/etc/hosts" }), false);

// The user's own hooks: one that fails stops the tool, in every mode.
const list = join(cwd, "hooks.json");
writeFileSync(list, JSON.stringify([{ on: "before", match: "bash", run: `node -e "console.error('not today');process.exit(1)"` }, { on: "before", match: "write", run: "exit 1", off: true }]));
await start("full", list);
const no = await hook({ toolName: "bash", input: { command: "ls" } }, { cwd, ui: {} });
assert.ok(no.block && no.reason.includes("not today"), no.reason);
assert.equal(await hook({ toolName: "write", input: { path: "a" } }, { cwd, ui: {} }), undefined);
console.log("gate: all commands and paths behave");
