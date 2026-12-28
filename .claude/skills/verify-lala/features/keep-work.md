# Look at the work and keep it

You see what the agents changed, read any file, use a terminal in the session's copy, and decide what happens with accepted work: bring it into your branch, or push it.

## Sub-features

- `files` lists notes and changed files, and opens them.
- `edit` changes a file by hand.
- `terminal` runs your own commands in the session's copy.
- `changes` shows the difference and what isn't in your branch yet.
- `bring-in` puts the commits into your own branch, after a yes.
- `push` and `pr` send the session's branch after a separate yes. The pretend GitHub CLI records which branch it received.
- `ignored` stops all of that while the history holds a file Git ignores, until you know about it.

## How to get to it (user POV)

- *Files*, *Changes* and *Terminal* on the right side of a session.
- `Ctrl` and the backtick key open and close the terminal.
- *See changes* and *Changes* after work was accepted.

## Driving it with drive

Preconditions: a fresh window with the world `seeded`.

- **Open.** `drive start seeded` says `ok`.
- **Have some work.** `drive press "New session" ".left .foot"`, `drive wait "New session" "#title"`, `drive type "#m" "Make hello.txt. case-keep" --enter`, `drive wait "Accept what Build did?" ".ask"`, `drive press "Accept it" ".ask"`, `drive wait "Build finished in" "#log"`.
- **See the changes.** `drive click "#r-changes"`, `drive wait "1 commit not in main yet" "#body"`, `drive wait "hello 1" "#body"`.
- **A single-branch fetch.** `drive in project git config remote.origin.fetch +refs/heads/main:refs/remotes/origin/main`, `drive press "Open a pull request" "#body"`, `drive wait "Open a pull request" ".dlg"`, `drive press "Cancel" ".dlg"`. Nothing went out. `drive in remote sh -ec 'test ! -e ../pr-heads && test $(git branch | wc -l) = 1'`.
- **Open the PR.** `drive press "Open a pull request" "#body"`, `drive wait "Open a pull request" ".dlg"`, `drive press "Open it" ".dlg"`, `drive wait "Opened the pull request." "#toast"`. Check that Git saved the upstream, kept the user's fetch setting and sent the right branch before calling the pretend GitHub CLI. `drive in project sh -ec 'b=$(cat ../pr-heads); test "$(git config branch.$b.remote)" = origin; test "$(git config branch.$b.merge)" = refs/heads/$b; test "$(git config remote.origin.fetch)" = +refs/heads/main:refs/remotes/origin/main'`, `drive in remote sh -ec 'git show $(cat ../pr-heads):hello.txt | grep -q "hello 1"'`.
- **Use the terminal.** It opens in the session's copy, not in your folder. `drive click "#r-term"`, `drive click "#term-screen"`, `drive type "#term-keys" 'git branch --show-current; echo tide $((40+2))' --enter`, `drive wait "tide 42" "#term-screen"`, `drive wait "lala/" "#term-screen"`.
- **Change your mind.** `drive click "#r-changes"`, `drive press "Bring into main" "#body"`, `drive press "Cancel" ".dlg"`, `drive in project test ! -e hello.txt`.
- **Bring it in.** `drive press "Bring into main" "#body"`, `drive press "Bring into main" ".dlg"`, `drive wait "The work is in main now." "#toast"`, `drive in project grep -q "hello 1" hello.txt`. Nothing was pushed: `drive in remote sh -c 'test $(git rev-list --count main) = 1'`.
- **A file Git ignores.** The crew commits `.env` by force and deletes it again. The key is made up. `drive in project sh -c "echo .env | tee .gitignore; git add .gitignore; git commit -q -m ignore"`, `drive press "New session" ".left .foot"`, `drive wait "New session" "#title"`, `drive type "#m" "does <echo TOKEN=fictional-0000 | tee .env && git add -f .env && git commit -q -m one && git rm -q .env && git commit -q -m two> case-env" --enter`, `drive wait "Look first: this work holds .env, which Git ignores." ".ask"`, `drive press "Not yet" ".ask"`, `drive wait "I left it as it is" "#log"`.
- **It can't leave by a button either.** The list of changes doesn't show the file, because it is gone. `drive click "#r-changes"`, `drive wait "2 commits not in main yet" "#body"`, `drive press "Bring into main" "#body"`, `drive press "Bring into main" ".dlg"`, `drive wait "Answer the question in the chat" "#toast"`, `drive wait "Keep files Git ignores in this work?" ".ask"`. Your branch is clean: `drive in project sh -c '! git log -p main | grep -q TOKEN'`.
- **Keep it locally.** `drive press "Keep them" ".ask"`, `drive gone "Keep files Git ignores" ".ask"`, `drive press "Push" "#body"`, `drive wait "this push shares .env" ".dlg"`, `drive press "Cancel" ".dlg"`, `drive in remote sh -ec '! git log --all -p -- .env | grep -q TOKEN'`.
- **Check at night too.** `drive press "Night" ".paint"`, `drive press "Open a pull request" "#body"`, `drive wait "this push shares .env" ".dlg"`, `drive press "Cancel" ".dlg"`, `drive in remote sh -ec 'test $(wc -l < ../pr-heads) = 1 && test -z "$(git rev-list --all -- .env)"'`.
- **A separate yes to share.** Simulate a locked Git config so the upstream cannot be saved. `drive in project touch .git/config.lock`, `drive press "Open a pull request" "#body"`, `drive wait "this push shares .env" ".dlg"`, `drive press "Push and open" ".dlg"`, `drive wait "Opened the pull request." "#toast"`, `drive wait "The push succeeded, but Git couldn't set the upstream branch." "#log"`, `drive in project mv .git/config.lock ../test-lock`, `drive in remote sh -ec 'test $(wc -l < ../pr-heads) = 2; git log -p $(tail -1 ../pr-heads) -- .env | grep -q TOKEN'`.
- **Push again.** `drive press "Day" ".paint"`, `drive press "Push" "#body"`, `drive wait "this push shares .env" ".dlg"`, `drive press "Push this history" ".dlg"`, `drive wait "Pushed." "#toast"`, `drive in project sh -ec 'b=$(tail -1 ../pr-heads); test "$(git config branch.$b.merge)" = refs/heads/$b'`.
- **Bring it in locally.** `drive press "Bring into main" "#body"`, `drive press "Bring into main" ".dlg"`, `drive wait "The work is in main now." "#toast"`, `drive in project sh -c 'git log -p main | grep -q TOKEN'`.
- **Close.** `drive doctor`, `drive stop`.

## Gotchas

- The changes come from git a moment after the work ends. Wait for the words.
- *Push* goes to the remote called origin. Here that is a folder, so it says nothing about GitHub or a sign-in.
