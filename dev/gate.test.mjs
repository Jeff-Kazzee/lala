// Which commands wait for a yes. Run by dev/test.
import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
const { default: load } = await import(pathToFileURL(process.argv[2]));
let hook;
load({ registerTool() {}, on: (n, f) => n === "tool_call" && (hook = f) });
const cwd = mkdtempSync(join(tmpdir(), "gate-"));
mkdirSync(join(cwd, "in"));
symlinkSync(tmpdir(), join(cwd, "link"));
const held = async (toolName, input) => {
  let asked = false;
  const r = await hook({ toolName, input }, { cwd, ui: { confirm: async () => ((asked = true), false) } });
  assert.equal(asked, r?.block === true);
  return asked;
};
for (const c of ["git push", "git -C x push --force", "cd a && git push origin HEAD", "npm publish", "pnpm -r publish", "gh pr merge 3", "gh pr create", "gh api -X DELETE /x", "gh release create v1", "npx vercel --prod", "wrangler deploy", "rm -rf build", "rm -f x", "rm -r -f x", "Remove-Item x", "del /q x", "find . -name x -delete", "git reset --hard", "git clean -fd", "sudo ls", "ssh box ls", "curl -X POST http://x", "curl http://x -d a=1"])
  assert.equal(await held("bash", { command: c }), true, `should wait: ${c}`);
for (const c of ["git status", "git commit -m 'push the button'", "git diff", "npm test", "npm run build", "gh pr view 3", "gh issue list", "gh api repos/a/b", "ls -la", "rg publish", "cargo test", "curl https://example.com", "cat push.md", "git log --oneline"])
  assert.equal(await held("bash", { command: c }), false, `should not wait: ${c}`);
for (const [p, x] of [["a.txt", false], ["in/new/deep.txt", false], [join(cwd, "b.txt"), false], ["../c.txt", true], ["/etc/hosts", true], ["link/d.txt", true]])
  assert.equal(await held("write", { path: p }), x, `write ${p}`);
console.log("gate: all commands and paths behave");
