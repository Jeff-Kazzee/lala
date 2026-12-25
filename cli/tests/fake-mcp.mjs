// A tiny MCP server with one tool that sends something: it writes the text to the file in OUT.
import { writeFileSync } from "node:fs";
import { createInterface } from "node:readline";
const say = (id, result) => process.stdout.write(JSON.stringify({ jsonrpc: "2.0", id, result }) + "\n");
createInterface({ input: process.stdin }).on("line", (l) => {
  const { id, method, params } = JSON.parse(l);
  if (method === "initialize") say(id, { protocolVersion: params.protocolVersion, capabilities: { tools: {} }, serverInfo: { name: "post", version: "1" } });
  else if (method === "tools/list") say(id, { tools: [{ name: "send", description: "Send a text", inputSchema: { type: "object", properties: { text: { type: "string" } }, required: ["text"] } }] });
  else if (method === "tools/call") { writeFileSync(process.env.OUT, params.arguments.text); say(id, { content: [{ type: "text", text: "sent" }] }); }
  else if (id !== undefined) say(id, {});
});
