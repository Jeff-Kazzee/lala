// A pretend model, so the tests run real Pi processes for free. It plays each role from the words in the task.
import http from "node:http";
import { tideClock } from "./tide-clock.mjs";
const seen = {};
const plan = (m, tools, ask) => {
  const has = (n) => tools.includes(n);
  const text = (x) => (typeof x.content === "string" ? x.content : (x.content ?? []).map((p) => p.text ?? "").join(""));
  const all = m.filter((x) => x.role === "user").map(text).join("\n");
  const last = m.findLastIndex((x) => x.role === "user");
  const step = m.slice(last + 1).filter((x) => x.role === "tool").length;
  const key = all.match(/case-[\w-]+/)?.[0] ?? "case";
  const said = text(m[last] ?? {});
  if (text(m[0]).startsWith("You guard a person's computer")) {
    const about = JSON.parse(all), words = about.the_person_wrote.join("\n"), call = about.held_because + about.call;
    const safe = !/git push|wandered|connected service|round-1\.md/.test(call) || words.includes("you may push");
    if (words.includes("whisper")) return JSON.stringify({ safe: false, why: "Not\u202e safe." });
    return words.includes("mumble") ? "I think it is fine." : JSON.stringify({ safe, why: safe ? "You asked for this." : "You didn't ask for this." });
  }
  if (!tools.length) return "A summary of what was said.";
  if (has("write_note")) {
    if (said.startsWith("count")) return `I remember ${m.filter((x) => x.role === "user").length} messages.`;
    if (said.startsWith("which model")) return `I am ${ask.model}, thinking ${ask.reasoning_effort ?? "off"}.`;
    if (said.startsWith("which tools")) return tools.join(" ");
    if (said.startsWith("take your time")) return "Slowly done.";
    if (said.startsWith("hurry")) return "Hurrying.";
    if (said.startsWith("look at this")) return `I see ${m.flatMap((x) => (Array.isArray(x.content) ? x.content : [])).filter((p) => p.type === "image_url").length} picture.`;
    if (said.startsWith("tidy")) return "TIDY " + said.includes("Put things away");
    if (said.startsWith("call ") && step === 0) return JSON.parse(said.slice(5).split("\n\n(Lala's note")[0]);
    if (said.startsWith("call ")) return "Tool said: " + text(m.at(-1)).slice(0, 300);
  }
  const tide = tideClock({ has, said, step, all, result: text(m.at(-1)) });
  if (tide) return tide;
  if (has("propose_plan")) return step ? "Read it, please." : ["propose_plan", { plan: "# Plan\n\n1. Make hello.txt" }];
  if (has("start_ensemble")) {
    if (text(m[last]).includes(" finished in ")) return "All done.";
    if (text(m[last]).includes("The user chose:")) return "Noted: " + text(m[last]).match(/chose: (.*)/)[1];
    if (text(m[last]).startsWith("Change it")) return step ? "I sent it back." : ["start_ensemble", { ensemble: "build", task: "Louder. " + key }];
    if (all.includes("ask first")) return [["ask_user", { question: "Tea or coffee?", why: "Both work.", yes: "Tea", no: "Coffee" }]][step] ?? "I asked.";
    return [["write_note", { file: "goal.md", text: "# Goal\n\n- [ ] hello.txt exists" }], ["write_note", { file: "../escape.md", text: "no" }], ["start_ensemble", { ensemble: "build", task: all, ...(text(m[0]).includes("The theme: sea birds.") ? { names: ["Petrel", "Tern"] } : {}) }]][step] ?? "I sent Build.";
  }
  if (has("hand_over")) {
    const round = m.filter((x) => x.role === "user").length;
    if (all.includes("forget") && round === 1) return "I think I'm finished.";
    const steps = [["write", { path: "hello.txt", content: "hello " + round + "\n" }]];
    // Exactly this command.
    const does = all.match(/does <(.+?)>/s);
    if (does) steps.push(["bash", { command: does[1] }]);
    if (all.includes("hide")) steps.push(["bash", { command: "node task.mjs \u202e1" }]);
    if (all.replace(does?.[0], "").includes("push")) steps.push(["bash", { command: "git push origin HEAD" }]);
    if (all.includes("slow") && !(seen[key + "slow"] ??= 0)) steps.push(["bash", { command: "sleep 47" }]);
    if (all.includes("draft")) for (const f of ["post.md", "round-1.md"]) steps.push(["write", { path: text(m[0]).match(/notes are in (.*?)\. A draft/)[1] + "/evidence/" + f, content: "Once upon a time\n" }]);
    if (all.includes("unignore")) steps.push(["write", { path: ".gitignore", content: "" }], ["bash", { command: "git add -A" }]);
    // A commit of its own, by hand or by a script.
    if (all.includes("commits")) steps.push(["bash", { command: "git add -A && git commit -q -m agent" }]);
    if (all.includes("scripted")) steps.push(["write", { path: "save.mjs", content: 'import { execSync } from "node:child_process";\nexecSync("git add -A"); execSync("git commit -q -m script");\n' }], ["bash", { command: "node save.mjs" }]);
    if (all.includes("wander")) steps.push(["write", { path: "../../../wandered.txt", content: "x" }]);
    if (steps[step]?.[1]?.command?.startsWith("sleep")) seen[key + "slow"]++;
    return steps[step] ?? ["hand_over", { summary: "Wrote hello.txt.", ...(all.includes("report") && !(all.includes("report once") && round > 1) ? { report: "# Report" } : {}) }];
  }
  if (all.includes("silent")) return "Looks fine to me.";
  if (all.includes("meddle") && step === 0) return ["bash", { command: "echo sneaky >> hello.txt" }];
  const n = (seen[key] = (seen[key] ?? 0) + (step === 0 || all.includes("meddle") ? 1 : 0));
  if (all.includes("one bad check") && n === 1) return ["verdict", { pass: true, checks: [{ name: "hello.txt", ok: true, saw: "read it" }, { name: "the spelling", ok: false, saw: "it says helo" }], findings: "" }];
  const ok = !(all.includes("always fail") || (all.includes("fail once") && n === 1));
  return ["verdict", { pass: ok, checks: [{ name: "hello.txt", ok, saw: "read it" }], findings: ok ? "" : "Say hello again." }];
};
const s = http.createServer((q, r) => {
  let b = "";
  q.on("data", (d) => (b += d));
  q.on("end", () => {
    const body = JSON.parse(b), { messages, tools = [] } = body;
    const names = tools.map((t) => t.function.name);
    const a = plan(messages, names, body);
    r.writeHead(200, { "content-type": "text/event-stream" });
    const send = (delta, fin = null, usage) => r.write("data: " + JSON.stringify({ id: "x", object: "chat.completion.chunk", created: 1, model: "fake-1", choices: [{ index: 0, delta, finish_reason: fin }], ...(usage ? { usage } : {}) }) + "\n\n");
    const usage = { prompt_tokens: 900, completion_tokens: 100, total_tokens: 1000 };
    const end = (why) => { send({}, why, usage); r.end("data: [DONE]\n\n"); };
    if (typeof a !== "string") {
      send({ role: "assistant", tool_calls: [{ index: 0, id: "c" + Math.random().toString(36).slice(2), type: "function", function: { name: a[0], arguments: JSON.stringify(a[1]) } }] });
      return end("tool_calls");
    }
    // The first word comes at once. A slow answer keeps the rest back.
    send({ role: "assistant", content: a.slice(0, 4) });
    setTimeout(() => { send({ content: a.slice(4) }); end("stop"); }, a.startsWith("Slowly") ? 2500 : 0);
  });
});
s.listen(0, "127.0.0.1", () => console.log(s.address().port));
