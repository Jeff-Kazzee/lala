# Send work out

You tell Lala what you want. She writes down the goal and sends a crew: one builds, another checks. You see who is out, you can stop them, and nothing counts as done until you say yes.

## Sub-features

- `new-session` starts a session from a message.
- `crew-out` shows the crew, the step they are at, and a boat for each of them.
- `stop` ends the work and keeps what was done so far.
- `send-back` sends the same crew again with what you said.
- `not-yet` leaves the work as it is, unsaved.
- `accept` saves the work on the session's own branch, never in your folder.
- `second-round` lets the checker say no, and the builder try again.

## How to get to it (user POV)

- Choose *New session* at the bottom of the inbox, or *+* beside a project. Write in the message box and press Enter or *Send*.
- Write in the message box of a session that is already there.
- Choose *Stop* above the conversation.
- Answer the question in the conversation. The inbox shows it under *Needs you* too.

## Driving it with drive

Preconditions: a fresh window with the world `seeded`.

- **Open.** `drive start seeded` says `ok`.
- **Start a session.** Choose *New session*, say what you want. `drive press "New session" ".left .foot"`, `drive wait "New session" "#title"`, `drive type "#m" "Make hello.txt. slow case-send" --enter`.
- **See the crew.** `drive wait "Petrel is running sleep 47" ".ens"` shows the step and who is busy. `drive wait "Tern" "#water"` shows her boat.
- **Stop them.** `drive press "Stop" ".chat header"`, `drive wait "Build stopped." "#log"`. Your folder has no new file: `drive in project test ! -e hello.txt`.
- **Send it back.** `drive type "#m" "Change it, please" --enter`, `drive wait "The one check passed." ".ask"`. The inbox says so too: `drive wait "Accept what Build did?" "#inbox"`.
- **Read before you decide.** `drive press "hello.txt" "#files"`, `drive wait "hello 1" "#body"`.
- **Not yet.** `drive press "Not yet" ".ask"`, `drive wait "I left it as it is" "#log"`. Nothing was saved: `drive in project sh -c 'test $(git rev-list --count --branches) = 1'`.
- **A second round.** In a new session the checker says no once. `drive press "New session" ".left .foot"`, `drive wait "New session" "#title"`, `drive type "#m" "Make hello.txt. It should fail once. case-twice" --enter`, `drive wait "Accept what Build did?" ".ask"`, `drive press "hello.txt" "#files"`, `drive wait "hello 2" "#body"`.
- **Accept.** `drive press "Accept it" ".ask"`, `drive wait "Build finished in" "#log"`. The work is a commit on the session's branch: `drive in project sh -c 'git log --branches="lala/*" --format=%s | grep "Make hello.txt"'`. Your own folder and branch are as they were: `drive in project sh -c 'test ! -e hello.txt && test $(git rev-list --count main) = 1'`.
- **Edit after staging.** `drive press "New session" ".left .foot"`, `drive wait "New session" "#title"`, `drive type "#m" "does <git add hello.txt && echo final | tee hello.txt> case-stage" --enter`, `drive wait "Accept what Build did?" ".ask"`, `drive in lala sh -ec 'cd work/does-git-add-hello-*; test "$(git status --short)" = "AM hello.txt"; git show :hello.txt | grep -qx "hello 1"'`, `drive press "Accept it" ".ask"`, `drive wait "Build finished in" "#log"`, `drive wait "Earlier staged files" "#log"`. Check that the final edit is on the branch, the index is clean and the earlier version is still recoverable. `drive in lala sh -ec 'cd work/does-git-add-hello-*; test -z "$(git status --short)"; git show HEAD:hello.txt | grep -qx final; r=$(git for-each-ref --format="%(refname)" "refs/lala/*/staged/*"); git show "$r:hello.txt" | grep -qx "hello 1"'`.
- **Close.** `drive doctor` finds no errors on the page. `drive stop` keeps the evidence.

## Gotchas

- Count commits with `--branches`, not `--all`. Lala keeps a copy of the files for *Go back to here* in commits that no branch points to.
- The names Petrel and Tern come from the pretend model. A real one picks its own.
- `slow` sleeps only the first time for each `case-` word. Use a new word to see it again.
- "Accept what Build did?" is in the conversation and in the inbox. Say which one you press.
