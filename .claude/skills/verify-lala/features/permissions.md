# Permissions

You choose how much Lala asks, for each session. *Ask first* waits for a yes before every change. In *Auto* a model judges the risky steps. *Plan* writes a plan and waits. *YOLO* never asks before a step. Things you always allow go on a list you can read and change.

## Sub-features

- `judge-no` holds a risky step the judge doesn't call safe, and says why.
- `judge-yes` lets a step go that you asked for, and leaves a line in the chat.
- `dont-allow` keeps a step from running.
- `always-allow` puts a command on this project's list.
- `ask-first` holds a plain change to a file.
- `plan` runs nothing before a yes.
- `yolo` asks once if you are sure, then no more.

## How to get to it (user POV)

- Choose the mode in the message box, or type `/plan`.
- Setup, Guardrails has the mode new sessions start with, the judge, and the list.
- Answer a question in the conversation: *Allow once*, *Always allow*, *Don't allow*.

## Driving it with drive

Preconditions: a fresh window with the world `seeded`. New sessions start in Auto.

- **Open.** `drive start seeded` says `ok`.
- **The judge says no.** Nobody asked for a push. `drive press "New session" ".left .foot"`, `drive wait "New session" "#title"`, `drive type "#m" "push it case-no" --enter`, `drive wait "The judge says: You didn't ask for this." ".ask"`, `drive wait "git push origin HEAD" ".ask pre"`.
- **Don't allow.** `drive press "Don't allow" ".ask"`, `drive wait "Accept what Build did?" ".ask"`. Nothing reached the remote: `drive in remote sh -c 'test $(git branch | wc -l) = 1'`.
- **The judge says yes.** Now the message asks for it. `drive press "New session" ".left .foot"`, `drive wait "New session" "#title"`, `drive type "#m" "push it, you may push case-yes" --enter`, `drive wait "The judge let git push origin HEAD go ahead." "#log"`, `drive wait "Accept what Build did?" ".ask"`. The push arrived: `drive in remote sh -c 'test $(git branch | wc -l) = 2'`.
- **Always allow.** `drive press "New session" ".left .foot"`, `drive wait "New session" "#title"`, `drive type "#m" "push it case-always" --enter`, `drive press "Always allow" ".ask"`, `drive wait "Accept what Build did?" ".ask"`. This push arrived too: `drive in remote sh -c 'test $(git branch | wc -l) = 3'`. The rule is in Lala's list for this project only: `drive in lala sh -c 'grep -q "git push origin HEAD" allowed.json && grep -q clock allowed.json'`.
- **Ask first.** `drive press "New session" ".left .foot"`, `drive wait "New session" "#title"`, `drive click "#b-mode"`, `drive press "Ask first" "#pop"`, `drive wait "Ask first" "#b-mode"`, `drive type "#m" "Make hello.txt. case-ask" --enter`, `drive wait "hello.txt" ".ask"`, `drive press "Allow once" ".ask"`, `drive wait "Accept what Build did?" ".ask"`.
- **Plan.** `drive press "New session" ".left .foot"`, `drive wait "New session" "#title"`, `drive click "#b-mode"`, `drive press "Plan" "#pop"`, `drive wait "Plan" "#b-mode"`, `drive type "#m" "Make hello.txt. case-plan" --enter`, `drive wait "Go ahead with this plan?" ".ask"`.
- **YOLO asks once.** `drive click "#open-setup"`, `drive press "Guardrails" "#setup-nav"`, `drive pick "[data-do=mode]" "YOLO"`, `drive wait "Let agents do everything?" ".dlg"`, `drive press "Keep asking" ".dlg"`. A no changes nothing: `drive in lala sh -c '! grep -q full settings.json'`. A yes does: `drive pick "[data-do=mode]" "YOLO"`, `drive press "Turn on YOLO" ".dlg"`, `drive wait "Agents need no permission." "#setup-main"`, `drive in lala grep -q full settings.json`.
- **Take a rule back.** `drive wait "git push origin HEAD" "#setup-main"`, `drive press "Remove" "#setup-main"`, `drive wait "Nothing yet." "#setup-main"`, `drive in lala sh -c '! grep -q push allowed.json'`.
- **Close.** `drive doctor`, `drive stop`.

## Gotchas

- The judge here is the pretend model too. This proves that Lala holds what the judge won't pass. It doesn't prove that a real model judges well.
- The remote is a folder in the container, so a push that goes through really arrives. Look there, not only in the chat.
- YOLO still asks you to accept the work.
- The recipe chooses YOLO twice on purpose. After a "Keep asking", the second choice once did nothing, and the menu said YOLO while Lala still asked.
