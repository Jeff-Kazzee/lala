# How a session works

Use one **session** per goal. Open **Inbox** to return to it. Choose **New session** for a different goal, even in the same project.

## Where agents work

A **project** is a folder. Pick a folder inside a Git repository and Lala uses the whole repository.

The lead starts in your folder. It can read the project, ask questions and write session notes. Look in **Files → Notes** for `goal.md` and `decisions.md`. The lead gives the crew a task. The crew doesn't get the whole chat.

When the first crew starts, Lala asks Git for a separate working folder on a branch called `lala/<session>`. It starts at the current commit. Commit your own edits first if the crew needs them. Later runs in the same session use the same files. Agents can commit in this copy. Such a commit goes on the session's branch and leaves your own branch as it is. Yours gets the work when you bring it in.

**Without Git or a first commit, the crew works directly in your folder.** Rejecting work won't restore those files. A `git commit` there goes straight into your own history, so it waits for your yes, except in YOLO or if you always allowed it.

## What a round checks

1. The worker tries the task and hands over a summary.
2. A separate checker starts with fresh memory. It gets the task, the summary, this round's report if there is one, and access to the files. It gives a verdict and says what it checked.
3. Lala writes the result under **Files → Notes**. Look for `evidence/round-1.md` on the first run. If the work fails, the worker gets the findings and tries again. It remembers earlier rounds in this run.

A failed check, a missing verdict, an empty list of checks or a change Lala detects in the project during checking fails the round. Avoid editing the copy while the checker works. The comparison uses Git and can miss changes, including ignored files.

**See evidence** opens the round's record. Read each check. One failed check fails the round, even if the checker says the work passed. The worker is told which check failed. The evidence records what agents reported. Verify important results yourself.

## When the crew finishes

- **Build** asks **Accept what Build did?** Choose **Accept it** to have Lala commit pending changes in the copy. Review all of **Changes** first. This includes edits you made there too. [Merge separately](get-started.md#check-the-work-and-bring-it-home).
- **Not yet** ends that run and leaves the files as they are. Send the lead a correction, such as “Keep the first paragraph and change only the title.”
- **Research** asks for a report with sources. Each round's report gets its own file, such as `evidence/report-round-1.md`. It finishes without asking. Its agents have a shell and can change files. Lala doesn't commit what is pending in the copy after Research. It says in the chat that the changes aren't saved. Review them in **Changes**.

**Files Git ignores.** Deleting a file leaves earlier versions readable in Git. Before accepting, saving or sharing session work, Lala checks the pending snapshot and every new commit since the session's starting commit, including merged history. It names each ignored file and counts different versions. A path already tracked at the start can still be edited normally. A file Git ignores that stays outside Git can stay on disk.

Lala remembers the ignore rules it sees at the start of a crew and at each check, including private and global Git exclusions. It also checks committed `.gitignore` changes. It can't recover an old private rule that disappeared before Lala ever saw it, or identify a secret by its contents.

**Not yet** leaves the work in place. Ask the crew to remove sensitive files from the history. Replace any exposed keys. **Keep them** and **Accept it** cover the named versions locally. A different version needs a new answer. **Commit**, **Bring into**, **Push** and **Open a pull request** wait for that decision. Press the button again afterward. Sharing ignored history always needs a separate yes in the confirmation for that push or pull request. If Lala can't check the history, fix the problem and retry. [Agent pushes](permissions.md#what-can-an-agent-push) have their own permission check.

**Edits after staging.** Accept and Commit save the files as they are on disk. If the staged version differs from both the last commit and the final files, Lala keeps it locally and puts a Git command in chat to [read it again](files.md#back-up). A rejected commit leaves the previous staging in place. If a Git hook changes a commit, Lala tells you the commit exists and asks you to review it.

When a crew finishes, the lead can report back or send more work if the goal still needs it.

To share the branch before merging, open **Changes**. **Push** sends the branch to the project's `origin` remote. **Open a pull request** pushes first, then uses the GitHub CLI. Check where `origin` points before sharing. A narrow fetch setting can keep the branch out of the local list of remote branches. Lala sets its upstream after a successful push and keeps your fetch settings.

## Limits

Each run starts with its own budget. A token is a small piece of text the model reads or writes.

| Default crew | Rounds | Working time | New tokens |
| --- | ---: | ---: | ---: |
| Build | 4 | 120 minutes | 2,000,000 |
| Research | 3 | 60 minutes | 1,000,000 |

The worker and checker share the budget. Time spent waiting for your tool answers is excluded. New input, cache writes, output and the judge's new tokens count. Cache reads don't. Lala counts usage as Pi reports it, so a reply can take you over the limit.

- **Let it go on** adds two rounds if they're used up. For exhausted time or tokens, it grants half the corresponding amount in the [crew file](crews.md).
- **Stop here** keeps the unfinished files for you to inspect.

The lead has its own limit of 30 minutes and 1,000,000 new tokens per turn. If it says it took too long, send “go on”. [Provider limits and the memory meter](troubleshooting.md#my-plan-is-full) are separate.

## Stop, close or settle

**Stop** interrupts the agents in this session. It leaves changes in place. Tell the lead what to do next.

Quitting Lala stops the processes. When you reopen it, Lala tries to resume interrupted work and pending messages. A tool or plugin prompt ends with its process and may come up again. Saved questions such as whether to accept work stay in the session. Check what already ran before repeating an action.

**Settle** puts an idle session in **Setup → Archive**. Answer open questions first. Lala can remove a clean working copy to save space. The branch stays. A copy that still holds unsaved files stays too, also files Git ignores, such as `.env`. A folder Git ignores as a whole, such as `node_modules`, goes with the copy. Choose **Bring back** from the session menu or write another message to continue.

## Schedule a message

In **Setup → Schedules**, click **Add a schedule**. Pick the project, enter the message and set **How often** and **At**. Click **Save**.

Times are local. Choose every day, Monday to Friday, one day each week or every hour. For hourly runs, only the minutes matter.

Each run starts a new session with the defaults for new sessions. The desktop app must be open. If you miss several runs, Lala starts one when it reopens. Use the switch to pause the schedule or **Open the last one** to see the result.

[All guides](README.md) · [Permissions](permissions.md) · [Files](files.md)
