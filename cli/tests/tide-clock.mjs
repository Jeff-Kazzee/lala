// Only the fake provider imports this exercise. The project, tide and connections are fictional.
const note = (file, text) => ["write_note", { file, text }];
const ask = (question, why, yes, no) => ["ask_user", { question, why, yes, no }];
const card = "High tide at 08:20 UTC";
const change = "You approved UTC in plan 2 because 08:20 alone has no time zone.";
const scopes = {
  Gmail: "Read message headers. No bodies or sending.",
  Calendar: "Read events. No edits or invitations.",
  Drive: "Read file names. No file contents or changes.",
  GitHub: "Read issues in one repository. No comments or writes.",
};

// Each step is a real saved lead question. Even the test result is local text.
function connection(said, step) {
  const name = Object.keys(scopes).find((n) => said.startsWith("Preview " + n) || said.startsWith("You asked: Demo " + n + " "));
  if (!name) return;
  const next = (q, why, yes, no = "Stop preview") => step ? "This is a simulation. No account is involved." : ask("Demo " + name + " " + q, why, yes, no);
  if (said.startsWith("Preview ")) return next("connection?", scopes[name], "Connect demo");
  if (said.includes("The user chose: Connect demo")) return next("connected. Run a test?", scopes[name], "Test demo", "Disconnect demo");
  if (said.includes("The user chose: Test demo")) return next("test returned one example. Disconnect?", "Local access will stop. The sample grant remains until revoked.", "Disconnect demo", "Revoke demo");
  if (said.includes("The user chose: Disconnect demo")) return next("disconnected. Revoke the grant?", "The demo can no longer read anything.", "Revoke demo", "Leave disconnected");
  if (said.includes("The user chose: Revoke demo")) return name + " demo grant revoked. No account was used.";
  return "Preview stopped. No real access was granted.";
}

export function tideClock({ has, said, step, all, result }) {
  if (has("start_ensemble")) {
    const preview = connection(said, step);
    if (preview) return preview;
    if (said === all && said.startsWith("Make a tide card")) return [
      note("goal.md", "# Tide Clock\n\nMake a one-line card for the sample high tide. Keep it in this session."),
      note("plan-1.md", "# Original plan\n\nScout checks the project name. Builder writes High tide at 08:20 in tide.txt. A separate checker reads it."),
      note("connections.md", "# Connection previews\n\nSimulated, read only. No sign-in or network. In a new session type Preview followed by the service name.\n\n" + Object.entries(scopes).map(([n, scope]) => "- Preview " + n + " · " + scope).join("\n")),
      ["start_ensemble", { ensemble: "research", task: "Tide Clock survey. Confirm the name in README.md. Read only." }],
    ][step] ?? "Scout is checking the project name. Builder will wait for the result.";
    if (said.startsWith("Research finished in ") && said.includes("Tide Clock survey")) return step
      ? "Skeptic checked Scout’s source. Builder is paused. This demo costs $0 in model fees."
      : ask("Include the time zone?", "Plan 1 says 08:20. Without a zone, readers have to guess. Plan 2 would say 08:20 UTC.", "Use UTC", "Keep paused");
    if (said.startsWith("You asked: Include the time zone?")) {
      if (!said.includes("The user chose: Use UTC")) return step ? "Builder stayed paused." : note("decisions.md", "You kept the work paused. Plan 1 is unchanged.");
      return [
        note("plan-2.md", "# Revised plan\n\n" + change + " Builder writes only tide.txt. Checker must read the time and zone."),
        note("decisions.md", change + " The result still needs a check."),
        ["start_ensemble", { ensemble: "build", task: "Tide Clock card. Write only tide.txt with the line High tide at 08:20 UTC." }],
      ][step] ?? "Builder has the revised plan. Checker will read the card separately.";
    }
    if (said.startsWith("Build finished in ") && said.includes("Tide Clock card")) return step
      ? "### High tide at 08:20 UTC\n\n" + change + "\n\n- Scout confirmed Tide Clock. Skeptic checked the source.\n- Builder added the zone. Checker read the saved line.\n\nOne explicit zone instead of none. Reader comprehension is unmeasured. Simulated model cost $0."
      : note("decisions.md", change + "\n\nThe accepted card names one zone, up from zero. See evidence/build-2-round-1.md. No reader study was run.");
    // Never fall through to the default hello.txt exercise after a refusal.
    if (all.startsWith("Make a tide card") || all.startsWith("Preview ")) return "This demo has no more steps. Start a new session to try again.";
    return;
  }
  const survey = all.includes("Tide Clock survey."), build = all.includes("Tide Clock card.");
  if (!survey && !build) return;
  const path = survey ? "README.md" : "tide.txt";
  if (has("hand_over") && build) return step ? ["hand_over", { summary: "Tide Clock card. Added the time and zone to tide.txt." }] : ["write", { path, content: card + "\n" }];
  if (!step) return ["read", { path }];
  const ok = result.trim() === (survey ? "# Tide Clock" : card);
  if (has("hand_over")) return ["hand_over", { summary: ok ? "Tide Clock survey. README.md names Tide Clock." : "Project name unconfirmed." }];
  return ["verdict", { pass: ok, checks: [{ name: path, ok, saw: result.trim().slice(0, 100) }], findings: ok ? "" : "The file does not match the task." }];
}
