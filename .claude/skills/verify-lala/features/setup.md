# Setup

Models, skills, servers, commands and instructions belong to Pi, and Setup changes them in Pi's own files. Crews, permissions and memory belong to Lala.

## Sub-features

- `model` picks the model new sessions use, for Pi in a terminal too.
- `skill` turns a skill off and on.
- `server` adds an MCP server.
- `command` changes the text of one of Pi's commands.
- `crew-model` gives one member of a crew a model of her own.
- `memory` keeps a fact for every session.

## How to get to it (user POV)

- *Setup* at the top right, or `Ctrl` and the comma key.
- The model's name in the message box, or `Ctrl+L`.

## Driving it with drive

Preconditions: a fresh window with the world `seeded`. Pi's folder is `pi`, Lala's is `lala`.

- **Open.** `drive start seeded` says `ok`.
- **Model.** On the new-session screen the choice is Pi's own default. `drive press "New session" ".left .foot"`, `drive wait "New session" "#title"`, `drive click "#b-model"`, `drive press "Fake Two" "#pop"`, `drive wait "is now Pi's default" "#toast"`, `drive in pi grep -q fake-2 settings.json`.
- **Skill.** `drive click "#open-setup"`, `drive press "Skills" "#setup-nav"`, `drive wait "release-notes" "#setup-main"`, `drive click "#setup-main .sw"`, `drive wait "release-notes" "#setup-main"`, `drive in pi sh -c 'for i in 1 2 3 4 5; do grep -q "\-skills/release-notes" settings.json && exit 0; sleep 1; done; exit 1'`.
- **Server.** `drive press "MCP servers" "#setup-nav"`, `drive press "Add a server" "#setup-main"`, `drive type "#fld-name" "docs"`, `drive type "#fld-target" "http://127.0.0.1:1/mcp" --enter`, `drive wait "docs" "#setup-main article"`, `drive in pi grep -q "127.0.0.1:1/mcp" mcp.json`.
- **Memory.** `drive press "Memory" "#setup-nav"`, `drive type "#edit" "- The user likes the sea"`, `drive press "Save" "#setup-main"`, `drive wait "Saved." "#setup-main"`, `drive in lala sh -c 'grep -rq "likes the sea" --include=*.md .'`.
- **Back to work.** `drive click "#setup-done"`, `drive wait "Fake Two" "#b-model"`.
- **Close.** `drive doctor`, `drive stop`.

## Gotchas

- Pi writes its files a moment after the switch moves.
- The server doesn't exist. This proves that Lala writes it down for Pi, not that a server answers.
