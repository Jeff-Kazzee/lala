# What Lala does, and how to prove it

One file for each feature, seen from the person who uses it. Read the file, then run its commands one by one, or all of them:

```sh
drive follow send-work
```

`follow` opens a fresh window, runs every command under *Driving it* in order, and stops at the first one that doesn't work. The window then stays open for a look.

## Features

- [Follow a change of plan](tide-clock.md): compare the plans, reopen a saved question and inspect both checks.
- [Send work out](send-work.md): say what you want, a crew does it, someone else checks it, you decide.
- [Permissions](permissions.md): the four modes, the judge, and the list of what is always allowed.
- [Look at the work and keep it](keep-work.md): files, changes, the terminal, bringing work into your branch, pushing it.
- [Sessions](sessions.md): find, settle, go back, delete.
- [First start](first-start.md): the opening, a missing Pi, the first project.
- [Setup](setup.md): models, skills, servers, crews and memory, in Pi's own files and Lala's.
- [Lala in a terminal](terminal.md): the same thing as a command.

Not in the map yet: drag and drop of panes, pictures in a message, schedules, hooks, plugins, issues and pull requests, usage, and a narrow window. `dev/test-window` covers most of those.

## Before every recipe

- Each file starts with its own `drive start`. Never use a window another run started.
- `doctor` must say `ok`.
- The project is Tide Clock: one commit on `main`, and a remote that is a folder in the container.

## The pretend model

It reads your message for these words. Everything else gets a plain, correct piece of work: a file `hello.txt` that says hello and the number of the round.

| Say | Then |
|-|-|
| `case-<anything>` | keeps this session's count apart from the others. Put a different one in each session |
| `slow` | the builder runs `sleep 47` the first time, so you can watch or stop it |
| `fail once` | the checker says no in the first round |
| `always fail` | the checker always says no, until the limit for rounds |
| `meddle` | the checker changes a file, which must count as a no |
| `does <a command>` | the builder runs exactly this command. It can't have a `>` in it |
| `push` | the builder tries `git push origin HEAD` |
| `you may push` | the judge lets that push go. Without it the judge says no |
| `ask first` | the lead asks "Tea or coffee?" instead of sending anyone |
| `count` at the start | the lead says how many messages it remembers |

In Plan it always writes the plan "Make hello.txt".

## Conventions

- Commands are literal. Keep the quotes, and use single quotes around a `$`.
- Every file has the same four parts: *Sub-features*, *How to get to it*, *Driving it with drive*, *Gotchas*.
- A step counts when its `wait`, `gone` or `in` came back with exit 0. A press alone proves nothing.
- If something can't be reached, write down the command you tried and what was missing. Don't call it checked because another way worked.
