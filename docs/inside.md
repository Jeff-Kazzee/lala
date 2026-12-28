# Inside Lala

Start from `dev`. Read the [project rules](../AGENTS.md) and [contribution guide](../CONTRIBUTING.md). For a security problem, use the [private reporting route](../SECURITY.md).

## Follow a message

1. [The window](../ui/app.js) sends the message, pictures and starting choices to [Tauri](../app/src/main.rs). The [terminal client](../cli/src/main.rs) calls the same Rust core directly.
2. In [the core](../core/src/lib.rs), `new_with` creates a session. `say_with` records a message and queues it for the lead. `start` keeps one lead turn running at a time.
3. `lead_spec` combines the [lead instructions](../core/assets/lead.md), available crews, memory and session choices. [The Pi client](../core/src/pi.rs) starts Pi in offline [RPC mode](https://docs.earendil.com/pi/latest/rpc). The selected model can still be remote.
4. [Lala's Pi extension](../core/assets/lala.ts) registers tools for each role. Tool requests travel through Pi's extension dialogs. Rust answers them and sends progress back to the window.
5. `start_ensemble` reaches `send_ensemble`. Rust loads the [crew definition](../core/src/ensemble.rs), creates a Git working copy and starts `drive`. Only a project without Git or a first commit goes without a copy. If Git fails, no crew starts. The worker keeps one Pi history per run. The checker gets a new one each round.
6. `member` collects the handoff or verdict. `drive` compares [project fingerprints](../core/src/files.rs), writes evidence and decides whether to retry, ask or finish. `finish` tries to commit pending work and wakes the lead if the session has one.

## Where to make a change

| Concern | Start here |
| --- | --- |
| Limits and acceptance | `limit`, `drive`, `answer_with` in [lib.rs](../core/src/lib.rs). [pi.rs](../core/src/pi.rs) measures time and tokens. [limits.rs](../core/src/limits.rs) reads provider usage. |
| Permissions | [lala.ts](../core/assets/lala.ts) classifies calls, runs hooks and consults the judge. [guard.rs](../core/src/guard.rs) matches saved rules. Rust's `gate` accepts a judge's answer or asks the user. |
| Setup | [setup.js](../ui/setup.js), [desk.rs](../core/src/desk.rs) and a separate Pi process with [setup.ts](../core/assets/setup.ts). Leave Pi itself unchanged. |
| Session files, search and recovery | [store.rs](../core/src/store.rs) and `Lala::open`. Store durable state in files. SQLite holds indexes and caches. |
| Ignored history | `inspect` in [work.rs](../core/src/work.rs) checks pinned tips against the session base. [ignore.rs](../core/src/ignore.rs) keeps observed rules and matches. [push.rs](../core/src/push.rs) resolves supported pushes and sends only the checked commits. Local acceptance filters warnings in `checked` only. Agent pushes inspect the full outgoing history. `prepare_share` and `share` bind the window's one-time confirmation to the action, destination, commits and ignored versions. |
| Git, deletion and snapshots | [work.rs](../core/src/work.rs). The session branch belongs to the project's repository. |
| Schedules | [clock.rs](../core/src/clock.rs). The desktop app starts the clock. |
| Untrusted text | [text.js](../ui/text.js) and the [content security policy](../app/tauri.conf.json). Keep scripts and styles out of inline markup. |

## Test a fix

Add a regression test that fails before the fix. Put new promises about crew behavior in [the crew tests](../cli/tests/ensembles.rs). Keep enforcement in code. A prompt can ask a checker to report, but Rust decides what counts as a pass.

Build the Docker image once using [Work on it](../README.md#work-on-it). From the repository root, run both checks in order.

```sh
dev/test
dev/test-window
```

The first runs the tool checks, checks license notices on Linux, runs Clippy and tests the core and CLI. It installs the [pinned Pi](../dev/pi/package.json). The [test setup](../cli/tests/world/mod.rs) creates temporary folders and points Pi at a [pretend model](../cli/tests/fake-model.mjs). For a retry test, the words `fail once` make the first check fail. Give the case a distinct `case-` tag.

The second builds the desktop app and [drives its window](../dev/window.test.mjs) on a virtual Linux display. Inspect the day and night pictures in `.cache/shots/` after visual changes.

Keep real chats, sign-ins and keys out of fixtures. Open a pull request into `dev`. Say what you tested and include a picture if the window changed.

[All guides](README.md)
