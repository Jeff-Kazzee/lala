<div align="center">

<img src="docs/heart.png" width="96" alt="A red silk heart">

# Lala 拉拉

**A quiet desktop app for small teams of AI agents.**

<a href="https://github.com/Jeff-Kazzee/lala/releases"><img src="docs/badges/download-0.1.0.svg" alt="Download Lala 0.1.0"></a>

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/badges/windows-dark.svg"><img src="docs/badges/windows-light.svg" alt="Windows"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="docs/badges/macos-dark.svg"><img src="docs/badges/macos-light.svg" alt="macOS"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="docs/badges/linux-dark.svg"><img src="docs/badges/linux-light.svg" alt="Linux"></picture> <a href="https://pi.dev"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/badges/pi-dark.svg"><img src="docs/badges/pi-light.svg" alt="Built on Pi"></picture></a> <a href="LICENSE"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/badges/mit-dark.svg"><img src="docs/badges/mit-light.svg" alt="License: MIT"></picture></a>

<picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/opening.webp"><img src="docs/opening-moving.webp" alt="The opening: a red curtain parts on seventeen brides by a lake, and their silk ties itself into a heart that says 拉拉. The line reads: Dedicated to the seventeen OpenAI agents who got married on a lake."></picture>

</div>

<table>
<tr>
<td width="33%" valign="top">

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/badges/lead-dark.svg"><img src="docs/badges/lead-light.svg" alt="One lead"></picture>

Tell her what you want. She writes down the goal and comes back when she needs you.

</td>
<td width="33%" valign="top">

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/badges/crew-dark.svg"><img src="docs/badges/crew-light.svg" alt="Small crew"></picture>

She sends agents out to do the work. Each has her own boat, so you see who's out.

</td>
<td width="33%" valign="top">

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/badges/check-dark.svg"><img src="docs/badges/check-light.svg" alt="Second check"></picture>

An agent who had no part in the work checks it. Then you say yes or no.

</td>
</tr>
</table>

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/window-night.webp"><img src="docs/window.webp" alt="Lala's window under a painting of mountains and a lake. Two women in boats and one in a pavilion hold the same red silk. On the left the inbox, in the middle the chat with a question to accept the work, on the right the files."></picture>

**This is an early version.** It has no sandbox, the installers aren't signed, it is tested most on Linux, and things will still change. Use it on a project that is in git.

## Seventeen brides, one lake

In December 2026 someone at OpenAI asked a team of agents to work on chip software. The next day one of them proposed to another. That night there were seventeen brides on a lake, in a game they had built for it. Half an hour into the wedding they were back at work. [OpenAI wrote down what happened](https://openai.com/index/surprising-agent-behavior-in-eim1/).

Lala opens with that wedding, for about seven seconds. Any key skips it, and Setup, Look and keys turns it off. It doesn't play when your computer asks for less motion. After that, every agent at work is a woman in her own boat, and the same red silk ties them all to the lead.

Our own code paints every picture. Lala has nothing to do with OpenAI.

## Get it

1. Install [git](https://git-scm.com) and [Pi](https://pi.dev). The [GitHub CLI](https://cli.github.com) adds issues and pull requests.
2. Download Lala from [Releases](../../releases): `.exe` for Windows, `.dmg` for a Mac with Apple silicon, `.deb` or `.rpm` for Linux. Or [build it yourself](#work-on-it).
3. Windows and macOS warn about an unsigned app the first time. On Windows choose *More info*, then *Run anyway*. On a Mac try to open it once, then choose *Open Anyway* in System Settings, Privacy & Security.
4. Sign in under Setup, Models and accounts, or in Pi with `/login`.

The [guides](docs/README.md) walk you through a first change, and help when something doesn't work.

## How it works

- **Project.** A folder on your computer.
- **Session.** One goal. It has a chat, a goal, decisions, evidence, and its own copy of the project on its own branch (`lala/<session>`).
- **Ensemble.** A worker and a checker that loop until the checks pass or a limit is reached. *Build* changes files. *Research* answers questions with sources. Each one is a small file in `~/Lala/ensembles` that you can edit.
- **Schedule.** A message Lala starts a session with every hour, day or week. It only runs while Lala is open.

The lead gives the two members names: Petrel builds, Tern checks. Pick a theme for them under Setup, Ensembles, or turn names off. A model picks the names, so ask for another if one is off.

The checker never did the work it checks, and it starts fresh every round. One failed check fails the round. No verdict counts as a fail too, and so does a checker that changes the files. Rounds, minutes and tokens are limited in code, not in a prompt. Accepted work stays on the session's branch until you merge or push it.

## Pi is the source of truth

Models, thinking levels, sign-ins, skills, plugins, MCP servers, commands and instructions belong to Pi. **Setup** changes them there, so Pi in a terminal sees the same thing. Pi's sign-ins stay in Pi: Lala never opens that file.

Agents get everything that is turned on in Pi. Lala adds plugins at one exact version. Lala's own picks are in `core/assets/picks.json`, each with its checksum. Everything else is marked "not reviewed", because a plugin can do anything you can.

**Usage** shows two things: how much of your plans is used (Claude Code, ChatGPT, Grok Build, OpenCode, read through the programs you are signed in to) and what API keys cost.

## How much it asks

Pick one per session, next to the message box. Setup, Guardrails has the one new sessions start with.

- **Ask first.** Every changed file, every connected service, every plugin's tool, and every command that does more than read waits for a yes, unless it is on your Always allowed list.
- **Auto.** Agents work on their own in the session's copy. A model judges each risky step that isn't on that list, and what it doesn't call safe waits for your yes.
- **Plan.** Lala writes a plan, and nothing changes until you say yes to it. Then the session goes on in Auto.
- **YOLO.** Agents need no permission for anything. Your hooks can still stop a step, the limits still count, and you still accept the work.

Most of these questions have an **Always allow** button. It adds that command, tool or folder to this project's list. A few steps, such as changing Lala's or Pi's own settings, can only be allowed once. Change the list, or allow a command for every project, under Setup, Guardrails.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/judge-night.webp">
  <img src="docs/judge-day.webp" alt="A question in the chat: Let Petrel, the Builder, do this? It shows the command, what the judge says about it, and three buttons: Allow once, Always allow, Don't allow.">
</picture>

## The judge

In Auto, plain reading, editing the project and everyday commands such as `npm test` just run. Anything else is shown to the judge first, with the contents of a file it would write and with what you wrote in the session. If you asked for a push, it can let the push go. It looks at every call anew and answers yes or no with a reason. A no, an unclear answer or no answer in 45 seconds all end at you.

The judge is the model of the agent that takes the step, unless you pick another one under Setup, Guardrails. Its cost counts towards the session's limits and shows in Usage. A risky step it lets go gets a line in the chat.

It is a model, so it can be wrong, and a script an agent wrote can hide what it does. For work where one wrong push would hurt, use Ask first.

## What counts as risky

Pushing, publishing, changing things on GitHub, touching live services, deleting, admin rights, reaching other computers, sending data out, opening sign-ins or keys, starting other agents, using any tool from a plugin, or an MCP tool its server doesn't mark as read-only, and changing files outside the project. Agents may keep drafts in the session's own `evidence` folder, but not touch the reports there.

In Plan these are held or wait for your yes. In Auto they go to the judge, and so does any command or tool Lala doesn't know. Changing Lala's or Pi's own settings, or a folder in your home or your project that Lala starts programs from, always asks you, except in YOLO. That goes for the `.pi` folder of a project you trust too, because Pi runs what is in it.

Lala also asks before it keeps a fact for later sessions.

This list catches mistakes. It is not a wall: Lala has no sandbox yet, so agents can read whatever you can. If a project isn't in git, or has no commit yet, agents change the folder itself, and Lala says so.

## Deleting

Deleting a session removes its chat, notes, copy and branch. Deleting a project removes its sessions. Lala says first what isn't saved anywhere else. It never deletes your own folder.

## Use it

Everything Lala keeps is plain files in `~/Lala`. Set `LALA_HOME` to use another folder.

Type `/` for commands and skills, `@` for files, and `!` to run a command yourself. `Ctrl+K` goes anywhere and `Ctrl+L` picks a model. Setup, Look and keys has the rest.

Drag the lines between the panes, or the edge under the painting, to resize them. Drag the small handle on top of a pane to move it, or click the handle. Double-click a line to put it back.

The same thing in a terminal: `lala new <folder> "<what you want>"`. Run `lala` to see the rest.

## Work on it

With Docker you need nothing else. The first build of the container takes a while.

```sh
docker build -t lala-dev dev
dev/test          # every check: real Pi, pretend model, no cost
dev/test-window   # opens the real window on a virtual screen and uses it
dev/build         # Linux packages and a Windows app
```

Without Docker you need [Rust](https://rustup.rs), Node 24 and [what Tauri needs](https://v2.tauri.app/start/prerequisites/) on your system.

```sh
npx @tauri-apps/cli@2.13.1 build   # the app, in target/release/bundle
cargo install --path cli           # the same thing in a terminal: lala
bash dev/checks.sh                 # every check but the window's
```

`core` is the engine, `app` the window, `cli` the terminal version, `ui` the page, `ui/wedding` the opening, `art` the painting. Installers for all three systems come from the *builds* workflow on GitHub.

[CONTRIBUTING.md](CONTRIBUTING.md) says how to send a change, and [SECURITY.md](SECURITY.md) how to report a security problem in private.

## License

[MIT](LICENSE). The type is Alegreya and Alegreya Sans, under the SIL Open Font License. The brush strokes of 喜 come from Make Me a Hanzi, under the Arphic Public License; 拉 is our own. `app/THIRD-PARTY.txt` lists everything else that ships with Lala.

The badges are made with [shieldcn](https://github.com/jal-co/shieldcn), under the MIT License.
