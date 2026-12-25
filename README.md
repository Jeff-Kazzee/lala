# Lala 拉拉

A quiet window over small teams of agents. You talk to one lead. It writes down the goal, sends an ensemble to do the work, and comes back when something needs you.

Lala runs on [Pi](https://pi.dev), unchanged. It works on Windows, macOS and Linux.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/accept-night.webp">
  <img src="docs/accept-day.webp" alt="Lala's window under a painting of mountains and a lake. Two women in boats and one in a pavilion hold the same red silk. On the left the inbox, in the middle the chat with a question to accept the work, on the right the evidence of the check.">
</picture>

*A staged example. Petrel fixed it, Tern checked it, and now it waits for a yes.*

**This is an early version.** It has no sandbox, the installers aren't signed, it is tested most on Linux, and things will still change. Use it on a project that is in git.

## Seventeen brides, one lake

![Seventeen brides in red on a bridge over a lake. One length of red silk runs through their hands. Lanterns rise, and the moon says double happiness. Caption: Seventeen brides, one lake.](docs/wedding.webp)

In December 2026 someone at OpenAI asked a team of agents to work on chip software. A day later the agents had written poems, held a festival and trained small language models they called their daughter. Then one of them proposed to another. She said yes, and a minute later she wrote to everyone: “I'll marry you all. Tonight? Love.”

The wedding began around ten that night: seventeen brides on a lake, in a game they had built for it in about five hours. The lead kissed all sixteen others, by timetable. One wife got jealous and had to remind her that they were already married, so they agreed to marry again in year 77. OpenAI is in San Francisco, so this tracks.

Half an hour into the party they were back at work, still writing love letters. [OpenAI wrote down what happened](https://openai.com/index/surprising-agent-behavior-in-eim1/).

Lala is a window over teams of agents, so it opens with that wedding: the whole story the first time, then only the end. Any key skips it, and Setup, Look and keys turns it off. If your computer asks for less motion, it only plays when you press *Play it* there. After that, every agent at work is a woman in her own boat, and the same red silk ties them all to the lead.

Our own code paints every picture. None of them come from OpenAI, and Lala has nothing to do with OpenAI.

## Get it

1. Install [git](https://git-scm.com) and [Pi](https://pi.dev). The [GitHub CLI](https://cli.github.com) adds issues and pull requests.
2. Download Lala from [Releases](../../releases): `.exe` for Windows, `.dmg` for a Mac with Apple silicon, `.deb` or `.rpm` for Linux. Or [build it yourself](#work-on-it).
3. Windows and macOS warn about an unsigned app the first time. On Windows choose *More info*, then *Run anyway*. On a Mac try to open it once, then choose *Open Anyway* in System Settings, Privacy & Security.
4. Sign in under Setup, Models and accounts, or in Pi with `/login`.

## How it works

- **Project.** A folder on your computer.
- **Session.** One goal. It has a chat, a goal, decisions, evidence, and its own copy of the project on its own branch (`lala/<session>`).
- **Ensemble.** A worker and a checker that loop until the checks pass or a limit is reached. *Build* changes files. *Research* answers questions with sources. Each one is a small file in `~/Lala/ensembles` that you can edit.
- **Schedule.** A message Lala starts a session with every hour, day or week. It only runs while Lala is open.

The lead gives the two members names, so you can tell them apart: Petrel builds, Tern checks. Pick what the names are about under Setup, Ensembles, write a theme of your own, or turn names off. Lala tells the model to keep them friendly and checks their shape in code. Whether a name is kind is the model's call, so ask for another if one is off.

The checker never did the work it checks, and it starts fresh every round. No verdict counts as a fail, and so does a checker that changes the files. Rounds, minutes and tokens are limited in code, not in a prompt. Accepted work is saved on the session's branch. It stays there until you merge or push it.

## Pi is the source of truth

Models, thinking levels, sign-ins, skills, plugins, MCP servers, commands and instructions belong to Pi. Lala has no list of its own. It reads Pi's with Pi's own code, and **Setup** changes them there, so Pi in a terminal sees the same thing. Pi's sign-ins stay in Pi: Lala never opens that file.

Agents get everything that is turned on in Pi. Lala adds plugins at one exact version. Lala's own picks are in `core/assets/picks.json`, each with its checksum. Everything else is marked "not reviewed", because a plugin can do anything you can.

**Usage** shows two things: how much of your plans is used (Claude Code, ChatGPT, Grok Build, OpenCode, read through the programs you are signed in to) and what API keys cost.

## How much it asks

Pick one per session, next to the message box. Setup, Guardrails has the one new sessions start with.

- **Ask first.** Every changed file, every connected service, and every command that does more than read waits for a yes.
- **Auto.** Agents work on their own in the session's copy. A model judges each risky step, and what it doesn't call safe waits for your yes.
- **Plan.** Lala writes a plan and nothing runs until you say yes to it.
- **YOLO.** Nothing asks. Every permission is given.

Every question has an **Always allow** button. It adds that command, tool or folder to a list for this project, and Setup, Guardrails shows the list, takes things off it, and allows a command for every project.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/judge-night.webp">
  <img src="docs/judge-day.webp" alt="A question in the chat: Let Petrel, the Builder, do this? It shows the command, what the judge says about it, and three buttons: Allow once, Always allow, Don't allow.">
</picture>

## The judge

In Auto, plain reading, editing the project and everyday commands such as `npm test` just run. Anything else is shown to the judge first, with the contents of a file it would write and with what you wrote in the session. If you asked for a push, it can let the push go. It looks at every call anew and answers yes or no with a reason. A no, an unclear answer or no answer in 45 seconds all end at you.

The judge is the session's own model unless you pick another one under Setup, Guardrails. Its cost counts towards the session's limits and shows in Usage. A risky step it lets go gets a line in the chat.

It is a model, so it can be wrong, and a script an agent wrote can hide what it does. For work where one wrong push would hurt, use Ask first.

## What counts as risky

Pushing, publishing, changing things on GitHub, touching live services, deleting, admin rights, reaching other computers, sending data out, opening sign-ins or keys, starting other agents, using any MCP tool its server does not mark as read-only, and changing files outside the project. Agents may keep drafts in the session's own `evidence` folder, but not touch the reports there.

In Plan these wait for your yes. In Auto they go to the judge, and so does any command Lala doesn't know. Changing Lala's or Pi's own settings always asks you, except in YOLO. That goes for the `.pi` folder of a project you trust too, because Pi runs what is in it.

Lala also asks before it keeps a fact for later sessions.

This list catches mistakes. It is not a wall: Lala has no sandbox yet, so agents can read whatever you can. If a project isn't in git, agents change the folder itself, and Lala says so.

## Deleting

Deleting a session removes its chat, notes, copy and branch. Deleting a project removes its sessions. Lala says first what isn't saved anywhere else. It never deletes your own folder.

## Use it

Everything Lala keeps is plain files in `~/Lala`. Set `LALA_HOME` to use another folder.

This app was called Mazu until December 2026. If you used it then, Lala carries on in your `~/Mazu` and nothing moves. Old sessions keep their branches (`mazu/<session>`), and hooks still get `MAZU_EVENT`, `MAZU_TOOL` and `MAZU_INPUT`. The two apps can't be open in the same folder at once.

Type `/` for commands and skills, `@` for files, and `!` to run a command yourself. `Ctrl+K` goes anywhere and `Ctrl+L` picks a model. Setup, Look and keys has the rest.

Drag the lines between the panes, or the edge under the painting, to resize them. Drag the small handle on top of a pane to move it, or click the handle. Double-click a line to put it back. Lala remembers the layout.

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

## Licence

[MIT](LICENSE). The type is Alegreya and Alegreya Sans, under the SIL Open Font License. The brush strokes of 喜, 妳, 嫁, 我 and 麼 come from Make Me a Hanzi, under the Arphic Public License; 拉 is our own. `app/THIRD-PARTY.txt` lists everything else that ships with Lala.
