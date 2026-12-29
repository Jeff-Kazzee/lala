# Follow a change of plan

In a seeded test window, the real lead loop uses a scripted model. Each crew has one worker and one fresh checker. The first reads the project name, the second writes a fictional tide card. UTC is an example, never a prediction. Each reviewer reads the actual file. No account or public service is involved.

A session with plan-1.md shows links beside the conversation. The first and last two numbered plans, decisions and the last two round files stay close. Files has the rest. These notes can be edited. The links alone cannot tell you whether a round passed.

## Driving it

- `drive start seeded`, `drive press "New session" ".left .foot"`, `drive wait "New session" "#title"`, `drive type "#m" "Make a tide card" --enter`.
- Wait for the choice and check the first review. `drive wait "Include the time zone?" ".ask"`, `drive wait "Run 1, round 1" ".trail"`, `drive press "Run 1, round 1" ".trail"`, `drive wait "Passed. 1 of 1" "#body"`, `drive in lala sh -ec 'cat sessions/make-a-tide-card-*/plan-1.md && test ! -e work/$(basename sessions/make-a-tide-card-*)/tide.txt'`.
- Close and reopen. `drive reopen`, `drive wait "Dedicated to" "#wedding"`, `drive gone "Dedicated to" "#wedding"`, `drive wait "Include the time zone?" ".ask"`, `drive press "Plan 1" ".trail"`, `drive wait "Original plan" "#body"`, `drive shot paused`.
- Approve the change only. `drive press "Use UTC" ".ask"`, `drive wait "Accept what Build did?" ".ask"`, `drive wait "Run 2, round 1" ".trail"`, `drive press "Run 2, round 1" ".trail"`, `drive wait "High tide at 08:20 UTC" "#body"`, `drive shot review`.
- Accept the checked work. `drive press "Accept it" ".ask"`, `drive wait "Simulated model cost" "#log"`, `drive press "Decisions" ".trail"`, `drive wait "one zone" "#body"`, `drive shot finished`. Check both branches. `drive in project sh -ec 'test ! -e tide.txt && test $(git rev-list --count main) = 1 && git show $(git branch --list "lala/*" --format="%(refname:short)"):tide.txt | grep -Fx "High tide at 08:20 UTC"'`.
- Check night and a small window. `drive press "Night" ".paint"`, `drive shot night`, `drive size 680 800`, `drive click "#m"`, `drive key tab shift`, `drive shot narrow`, `drive size 1280 840`.
- Try a simulated connection. `drive press "Connections" ".trail"`, `drive wait "Preview Gmail" "#body"`, `drive press "New session" ".left .foot"`, `drive wait "New session" "#title"`, `drive type "#m" "Preview Gmail" --enter`, `drive wait "Read message headers" ".ask"`, `drive press "Connect demo" ".ask"`, `drive wait "Run a test?" ".ask"`, `drive press "Test demo" ".ask"`, `drive wait "one example" ".ask"`, `drive press "Disconnect demo" ".ask"`, `drive wait "Revoke the grant?" ".ask"`, `drive press "Revoke demo" ".ask"`, `drive wait "demo grant revoked" "#log"`.
- `drive doctor`, `drive stop`.

## Gotchas

Preview Calendar, Preview Drive and Preview GitHub follow the same script. They illustrate the questions and mock results only. They have no connection to Setup or Pi's account store. Use a fresh session for each preview.
