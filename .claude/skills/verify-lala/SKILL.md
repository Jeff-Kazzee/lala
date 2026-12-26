---
name: verify-lala
description: Open Lala's real window and use it like a person would, with real Pi, a pretend model and a throwaway project, then keep pictures and a list of every step as proof. Use it to prove a change works, to reproduce a bug, or before asking for a merge or a release. Also covers `lala` in a terminal.
---

# Verify Lala

`dev/test` and `dev/test-window` say whether the known promises still hold. This skill is for looking at the thing itself: open the window, do what a person would do, see what happens, and keep the proof.

Everything goes through one script. Run it from the repository. It needs Docker and git, nothing else.

```sh
alias drive=.claude/skills/verify-lala/scripts/drive   # or type the whole path
drive help
```

## Launch

```sh
docker build -t lala-dev dev   # once
drive start                    # or: drive start new, drive start no-pi
```

`start` builds the app and the `lala` command from this checkout, uncommitted changes included, and opens the window on a virtual screen in a container of its own. It comes back when the window can be used, and it prints what `doctor` says. The first build takes minutes, later ones seconds.

| World | What is there |
|-|-|
| `seeded` | A git project called Tide Clock, one older session, a skill, a command, pretend GitHub and usage |
| `new` | Pi works, Lala has never been opened, no project |
| `no-pi` | The same, and Pi isn't installed |

The container has no network, no sign-ins and none of your folders except this checkout. Your own `~/Lala` and `~/.pi` are never touched.

## Doctor

```sh
drive doctor
```

It changes nothing. Run it first whenever something looks odd. It fails when the app isn't running, uses a folder that isn't this run's own, was built from other source than what is in the checkout now, has lost its model, or has errors on the page. `problems` says which. `hiccups` counts answers WebKit's driver lost and the script asked for again. That is the driver, but mention the number in your report.

## Drive

```sh
drive look ".ask"                      # what can be seen and pressed there
drive press "Accept it" ".ask"         # by the words on the control
drive type "#m" "Make hello.txt" --enter
drive wait "Build finished in" "#log"  # waits up to a minute and takes a picture
drive in project git log --oneline     # what is really on disk
```

- Look before you press. `look` prints the words and the controls, with an id where there is one.
- Press by words, and add a selector when the words are there twice. Selectors that stay: `.left` inbox, `.chat`, `.right` files, `#log` conversation, `.ask` a question, `.ens` the crew at work, `#water` the boats, `#m` the message box, `.opt` a menu entry, `.dlg` a dialog, `#setup-nav`, `#setup-main`, `#toast`.
- Wait for words, never for time.
- [`features/`](features/README.md) has a recipe for each feature. `drive follow <feature>` runs one from start to end.

The model is pretend. It answers from words in your message, listed in [`features/README.md`](features/README.md). So a run proves what Lala does with an answer. It says nothing about how good a real model's answers are.

## Evidence

Everything lands in `.cache/verify/<run>/`: a numbered picture for each `wait` and `shot`, a picture of every failure, `steps.jsonl` with each command and what came back, `build.log`, and `app.log` after `stop`. Git ignores the folder.

A proof is good enough when:

- It used the way a person gets there. `drive` has no shortcut into the app, so don't add one.
- It shows the action and what came of it, not only the last screen.
- It checks the other side too: the file, the commit, the setting. "Saved." on the screen is not a saved file. Use `drive in`.
- You opened the pictures and looked at them, by day and by night if the look changed (`drive press "Night" ".paint"`).
- The same steps fail on the code from before, if you fixed a bug.

Report the source `doctor` printed, the commands, what you saw, and what you didn't check. "Couldn't check" is a fine answer. A guess is not.

## Cleanup

```sh
drive stop        # this window
drive stop all    # every window of this checkout
```

`stop` removes the container and everything in it, and keeps the evidence. Run it after a failed try too. It only touches windows this checkout started.

Several windows can be open at once. `start` prints a name, and `LALA_RUN=<name> drive ...` picks one. Don't start one in a checkout someone else is changing: use a worktree.

## Gotchas

- **The window dies in the middle of a recipe.** The container has no graphics card, so WebKit draws in software, and its drawing worker crashes now and then (`SkiaGPUWorker ... swrast_dri.so` in the kernel log, nine times on 2026-12-25, see issue #1). Lala loads the page again by itself, but WebKit's driver can't go on with the new one, so `drive` says that the window doesn't answer. `drive reopen` brings Lala back with everything it kept. Run the recipe again, and put the crash in your report. A second crash at the same step is not chance: look into it.
- **`press` says something is in front.** It already tried for 15 seconds. Look at the picture: it is usually the opening or a dialog.

## What this can't show

It is Linux with WebKit. Windows and macOS draw the page with other engines and install in other ways, so a pass here says nothing about them. The *first start* workflow installs and opens Lala on Windows, and *builds* makes all three installers. It also can't show a real sign-in, a real push to GitHub, or notifications.

## Helpers

- `scripts/drive` runs on your side: build, start, stop, follow.
- `scripts/drive.mjs` runs in the container and uses the window through WebDriver.
- `scripts/world.mjs` makes the throwaway project, Pi's folder and the pretend programs.

When a feature changes, change its file in `features/` in the same pull request, and run `drive follow` on it. With pstack installed, `/maintain-verification-skill` checks the whole skill against the app.
