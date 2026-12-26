# Lala in a terminal

`lala` does the same as the window, with the same rules, for people who like a terminal or work on a server.

## Sub-features

- `check` says whether Pi, git and gh are ready.
- `new` talks to the lead about a folder and shows what happens.
- `ask` puts a question to you, and keeps it when there is nobody to answer.
- `list` shows the sessions and their state.

## How to get to it (user POV)

- Type `lala` in a terminal.

## Driving it with drive

Preconditions: a fresh window with the world `seeded`. The command has a Lala folder of its own here, because the window keeps its folder locked.

- **Open.** `drive start seeded` says `ok`.
- **Is everything there?** `drive in project lala check` prints `ok` for pi, git and gh.
- **Send work.** `drive in project lala new . "Make hello.txt. case-cli"` prints the session, what each agent does, and "Accept what Build did?". Nobody can answer here, so it says the question is saved.
- **Find it again.** `drive in project sh -c 'lala list | grep "needs .*Make hello.txt"'`.
- **Wrong words.** An unknown command explains itself and fails: `drive in project sh -c '! lala dance'`.
- **Close.** `drive doctor`, `drive stop`.

## Gotchas

- `drive in` types nothing, so a question stays open. To answer y, a or n, use `drive in project sh -c 'echo y | lala open <session>'`.
