# Mazu

A quiet window over small teams of agents. You talk to one lead. It writes down the goal, sends an ensemble to do the work, and comes back when something needs you.

Mazu runs on [Pi](https://pi.dev), unchanged. It works on Windows, macOS and Linux.

## How it works

- **Project.** A folder on your computer.
- **Session.** One goal. It has a chat, a goal, decisions, evidence, and its own copy of the project on its own branch (`mazu/<session>`).
- **Ensemble.** A worker and a checker that loop until the checks pass or a limit is reached. *Build* changes files. *Research* answers questions with sources. Each one is a small file in `~/Mazu/ensembles` that you can edit.
- **Plugin.** A Pi extension. Mazu loads only the ones you approve, and only while their files stay exactly the same.

The checker never did the work it checks, and it starts fresh every round. No verdict counts as a fail, and so does a checker that changes the files. Rounds, minutes and tokens are limited in code, not in a prompt. Accepted work is saved on the session's branch. Mazu never pushes it.

## What asks first

Pushing, publishing, changing things on GitHub, touching live services, deleting, admin rights, reaching other computers, sending data out, and changing files outside the project.

This list catches mistakes. It is not a wall: Mazu has no sandbox yet, so agents can read whatever you can. If a project isn't in git, agents change the folder itself, and Mazu says so.

## Use it

You need [Pi](https://pi.dev), signed in (run `pi`, then `/login`), and git. The [GitHub CLI](https://cli.github.com) adds issues and pull requests.

Everything is kept as plain files in `~/Mazu`. Set `MAZU_HOME` to use another folder, or a model for every agent in `~/Mazu/settings.json`:

```json
{ "model": "openai-codex/gpt-6.1-sol" }
```

The same thing in a terminal: `mazu new <folder> "<what you want>"`. Run `mazu` to see the rest.

## Work on it

You need Docker and nothing else. The first build of the container takes a while.

```sh
docker build -t mazu-dev dev
dev/test          # every check: real Pi, pretend model, no cost
dev/test-window   # opens the real window on a virtual screen and uses it
dev/build         # Linux packages and a Windows app
```

`core` is the engine, `app` the window, `cli` the terminal version, `ui` the page, `art` the painting. Installers for all three systems come from the *builds* workflow on GitHub. They are not signed yet, so Windows and macOS warn before the first start.

The type is Alegreya and Alegreya Sans, under the SIL Open Font License.
