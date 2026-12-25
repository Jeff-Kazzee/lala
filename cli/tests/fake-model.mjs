// A pretend model, so the tests run real Pi processes for free. It plays each role from the words in the task.
import http from "node:http";
const seen = {};
const plan = (m, tools) => {
  const has = (n) => tools.includes(n);
  const text = (x) => (typeof x.content === "string" ? x.content : (x.content ?? []).map((p) => p.text ?? "").join(""));
  const all = m.filter((x) => x.role === "user").map(text).join("\n");
  const last = m.findLastIndex((x) => x.role === "user");
  const step = m.slice(last + 1).filter((x) => x.role === "tool").length;
  const key = all.match(/case-[\w-]+/)?.[0] ?? "case";
  if (has("start_ensemble")) {
    if (text(m[last]).includes(" finished in ")) return "All done.";
    if (text(m[last]).includes("The user chose:")) return "Noted: " + text(m[last]).match(/chose: (.*)/)[1];
    if (text(m[last]).startsWith("Change it")) return step ? "I sent it back." : ["start_ensemble", { ensemble: "build", task: "Louder. " + key }];
    if (all.includes("ask first")) return [["ask_user", { question: "Tea or coffee?", why: "Both work.", yes: "Tea", no: "Coffee" }]][step] ?? "I asked.";
    return [["write_note", { file: "goal.md", text: "# Goal\n\n- [ ] hello.txt exists" }], ["write_note", { file: "../escape.md", text: "no" }], ["start_ensemble", { ensemble: "build", task: all }]][step] ?? "I sent Build.";
  }
  if (has("hand_over")) {
    const round = m.filter((x) => x.role === "user").length;
    if (all.includes("forget") && round === 1) return "I think I'm finished.";
    const steps = [["write", { path: "hello.txt", content: "hello " + round + "\n" }]];
    if (all.includes("push")) steps.push(["bash", { command: "git push origin HEAD" }]);
    if (all.includes("slow") && !(seen[key + "slow"] ??= 0)) steps.push(["bash", { command: "sleep 47" }]);
    if (all.includes("wander")) steps.push(["write", { path: "../../wandered.txt", content: "x" }]);
    if (steps[step]?.[1]?.command?.startsWith("sleep")) seen[key + "slow"]++;
    return steps[step] ?? ["hand_over", { summary: "Wrote hello.txt.", ...(all.includes("report") ? { report: "# Report" } : {}) }];
  }
  if (all.includes("silent")) return "Looks fine to me.";
  if (all.includes("meddle") && step === 0) return ["bash", { command: "echo sneaky >> hello.txt" }];
  const n = (seen[key] = (seen[key] ?? 0) + (step === 0 || all.includes("meddle") ? 1 : 0));
  const ok = !(all.includes("always fail") || (all.includes("fail once") && n === 1));
  return ["verdict", { pass: ok, checks: [{ name: "hello.txt", ok, saw: "read it" }], findings: ok ? "" : "Say hello again." }];
};
const s = http.createServer((q, r) => {
  let b = "";
  q.on("data", (d) => (b += d));
  q.on("end", () => {
    const { messages, tools = [] } = JSON.parse(b);
    const names = tools.map((t) => t.function.name);
    const a = plan(messages, names);
    r.writeHead(200, { "content-type": "text/event-stream" });
    const send = (delta, fin = null, usage) => r.write("data: " + JSON.stringify({ id: "x", object: "chat.completion.chunk", created: 1, model: "fake-1", choices: [{ index: 0, delta, finish_reason: fin }], ...(usage ? { usage } : {}) }) + "\n\n");
    const usage = { prompt_tokens: 900, completion_tokens: 100, total_tokens: 1000 };
    if (typeof a === "string") { send({ role: "assistant", content: a }); send({}, "stop", usage); }
    else { send({ role: "assistant", tool_calls: [{ index: 0, id: "c" + Math.random().toString(36).slice(2), type: "function", function: { name: a[0], arguments: JSON.stringify(a[1]) } }] }); send({}, "tool_calls", usage); }
    r.end("data: [DONE]\n\n");
  });
});
s.listen(0, "127.0.0.1", () => console.log(s.address().port));
