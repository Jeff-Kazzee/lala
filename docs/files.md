# Find, move or remove your files

Open **Setup → Look and keys**. The bottom of the page shows the folder Lala is using. By default it's `~/Lala`. The `~` means your home folder, or your user profile on Windows.

## What's in the folder

| Path | What it holds |
| --- | --- |
| `projects.json` | Project names, locations and a copy of trust decisions. |
| `settings.json`, `allowed.json` | Lala's defaults and saved permissions. |
| `ensembles/` | [Crew files](crews.md). Missing built-in files return when Lala opens. |
| `hooks.json`, `schedules.json`, `memory.md` | Your hooks, schedules and facts kept for the lead. |
| `sessions/<id>/` | One session's records. |
| `work/<id>/` | The session's working copy, if it has one. Git keeps the branch and commits in the project repository. |
| `usage.jsonl` | Usage kept after sessions are deleted. |
| `lala.db` | SQLite search and usage indexes and cached answers. Lala can rebuild the indexes from files. |
| `lala.ts`, `setup.ts` | Copies of Lala's Pi extensions. Lala replaces them at startup. |

Inside a session, `session.json` holds the state and questions. `chat.jsonl` holds the conversation. Each line of a `.jsonl` file is one record.

- `goal.md`, `decisions.md` and `plan.md` appear as the lead writes them.
- `evidence/` holds round records, reports and drafts. Each report has the crew's round in its name, such as `report-round-1.md`. Older sessions may have a `report.md`.
- `agents/` holds prompts and Pi conversations. `pictures/` holds attachments.
- `marks.jsonl` and `kept/` help Lala go back to earlier messages. `usage.jsonl` records this session's usage.
- `ignore-rules.json` keeps the ignore rules and ignored names Lala has seen, including private exclusions. Older sessions can also have a list of names in `ignored`. Keep these records private.
- `ignored.json` pairs each ignored path you agreed to keep locally with the Git ID of its contents. This file grants no permission to push. Allowing a push leaves it unchanged.

Pi keeps its own settings and accounts separately. **Setup → Behaviour** shows Pi's folder. The window also remembers appearance and pane layout in local web storage.

## Back up

When Lala saves edits made after staging, it can keep the earlier staged tree under `refs/lala/<session>/staged/` in your project. Until you delete the session, use the reference from the chat with `git show <reference>:path/to/file`. These trees can include private files. Lala's pushes exclude them.

Quit Lala and let any terminal session finish. Copy the entire Lala folder **and** your project folders, including hidden Git data. Keep the backup private. It can include file contents, tool output and pictures.

Restore both sets of folders to their original locations when possible. A working copy links back to the original Git repository by path. **Save as a web page** in the session menu exports a conversation only.

## Move Lala's folder

1. Back up first. Leave your project folders where they are. Pause schedules while you move.
2. Save work you want to keep. In each session, check **Changes** and commit pending edits. Copy out anything Git ignores that you still need.
3. **Settle** the sessions. Check **Setup → Archive** for copies left behind. **Remove the copy** discards uncommitted files. Proceed only when `work/` is empty or absent.
4. Quit Lala. Copy the entire Lala folder to the new location.
5. Set the environment variable `LALA_HOME` to the full path of the new folder for both the desktop launcher and your terminal. A variable set in one shell only reaches programs started from it.
6. Reopen Lala. Check the path under **Look and keys** and the session list in **Archive**. Use **Bring back** to check a branch. Review any saved paths in rules and hooks before you restart schedules.

If the list is empty, quit and check the path. Keep the original until you've verified the copy.

## Delete a session

Choose **… → Delete** on the session. Check the warning and confirm **Delete** only after saving anything you need elsewhere. Check ignored files yourself. Git's counts can miss them.

Lala removes the session records and working copy and tries to delete the local branch. Merged work, remote branches and usage records remain. Edits made directly in the original folder remain too. To keep the chat and branch, choose **Settle** instead.

Deleting a project under **Setup → Projects** also deletes its sessions, schedules and project permissions. The original project folder stays.

## Remove Lala

Pi and its accounts stay installed separately. To remove a shared plugin or sign out of Pi too, use [Models and tools](models-and-tools.md) before you uninstall Lala.

1. Save or merge work you need. Note the Lala folder path. Delete the projects from **Setup → Projects** while the original folders are still available so Lala can clean up Git copies and branches.
2. Quit Lala. Uninstall it in Windows **Installed apps**, move the Mac app to the Trash or remove the Linux package with your software manager. If you installed the terminal command with Cargo, run `cargo uninstall lala-cli`.
3. Remove the Lala data folder after checking its contents. Clear any `LALA_HOME` setting you added.
4. For leftover window data, copy the `identifier` from [the app configuration](../app/tauri.conf.json). Look for that name in the locations below. Remove only entries belonging to Lala.

| System | Where to look |
| --- | --- |
| Windows | `%LOCALAPPDATA%` |
| macOS | `~/Library/WebKit` and `~/Library/Preferences` |
| Linux | `$XDG_DATA_HOME`, usually `~/.local/share` |

[All guides](README.md)
