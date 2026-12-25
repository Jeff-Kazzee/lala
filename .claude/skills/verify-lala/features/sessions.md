# Sessions

A session is one goal with its own chat, notes and copy of the project. You find it again, put it away, go back to an earlier message, or delete it for good.

## Sub-features

- `find` narrows the inbox down while you type.
- `anywhere` jumps to a session with `Ctrl+K`.
- `settle` puts a session away, and *Undo* brings it back.
- `remember` keeps the conversation after the app was closed.
- `go-back` starts again from an earlier message.
- `delete` removes one session, after a yes.
- `delete-project` removes a project from Lala and leaves its folder.

## How to get to it (user POV)

- *Find a session* above the inbox.
- `Ctrl+K` from anywhere.
- *Settle* and the three dots above the conversation.
- *Go back to here* under one of your messages.
- The three dots beside a project.

## Driving it with drive

Preconditions: a fresh window with the world `seeded`. The older session is called Moon phases on the dial.

- **Open.** `drive start seeded` says `ok`.
- **Talk.** `drive press "New session" ".left .foot"`, `drive wait "New session" "#title"`, `drive type "#m" "count this" --enter`, `drive wait "I remember 1 messages." "#log"`, `drive type "#m" "count that" --enter`, `drive wait "I remember 2 messages." "#log"`.
- **Close the app and come back.** `drive reopen`, `drive wait "Dedicated to" "#wedding"`, `drive gone "Dedicated to" "#wedding"`, `drive press "count this" "#inbox"`, `drive wait "I remember 2 messages." "#log"`, `drive type "#m" "count again" --enter`, `drive wait "I remember 3 messages." "#log"`.
- **Find.** `drive type "#hunt-chat" "moon"`, `drive gone "count this" "#inbox"`, `drive wait "Moon phases" "#inbox"`.
- **Go anywhere.** `drive key k ctrl`, `drive type "#pop-find" "moon"`, `drive press "Moon phases on the dial" "#pop"`, `drive wait "Moon phases" "#title"`.
- **Settle and undo.** `drive click "#settle"`, `drive wait "Settled." "#toast"`, `drive click "#undo"`, `drive wait "Moon phases" "#title"`.
- **Delete.** `drive click "#more"`, `drive press "Delete" "#pop"`, `drive wait "gone for good" ".dlg"`, `drive press "Delete" ".dlg"`, `drive wait "Deleted." "#toast"`, `drive in lala test ! -e sessions/tide-1`.
- **Close.** `drive doctor`, `drive stop`.

## Gotchas

- The opening plays when the app opens again, and its line comes a moment after the window. Wait for the line first, then until it is gone.
- "I remember 1 messages" is the pretend model's grammar, not Lala's.
