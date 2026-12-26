# First start

Lala opens with a short wedding on a lake. If Pi is missing, she says so and gives the one line that installs it. With Pi she asks for the first project.

## Sub-features

- `opening` plays once at the start, ends by itself, and ends at any key.
- `no-pi` says what is missing and what to do.
- `first-project` adds a folder through the system's own window.

## How to get to it (user POV)

- Open Lala on a computer where it never ran.

## Driving it with drive

Preconditions: none. This recipe opens two windows, one after the other.

- **Without Pi.** `drive start no-pi` says `ok` and `"pi": "not installed"`. `drive wait "Pi is missing" ".fresh"`, `drive wait "pi.dev/install" ".fresh pre"`. `drive stop`.
- **With Pi.** `drive start new` says `ok`. `drive wait "Start with a project" ".fresh"`.
- **The opening.** `drive reopen`, `drive wait "Dedicated to the seventeen OpenAI agents who got married on a lake." "#wedding"`, `drive gone "Dedicated to" "#wedding"`. Nobody pressed anything.
- **Add a project.** `drive click "#add"`, `drive folder "/tmp/run/project"`, `drive wait "Which project?" ".fresh"`, `drive wait "project" ".fresh .pick"`, `drive in lala grep -q /tmp/run/project projects.json`.
- **Close.** `drive doctor`, `drive stop`.

## Gotchas

- `start` presses Escape to end the opening. `reopen` lets it play.
- The folder window belongs to the system, not to Lala, so it looks and works differently on Windows and macOS.
- On Linux that window adds a slash to a typed path and then opens the first folder inside. `drive folder` takes the slash away again. If the project is called `.git`, that is what went wrong.
- This doesn't install anything. The *first start* workflow does, on Windows.
