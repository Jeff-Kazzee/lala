# Troubleshooting

## The system blocks the installer or app

Lala 0.1.0 has unsigned installers. Windows and macOS have had less testing than Linux. Check that you got the file from this repository's **Releases** page. Continue only if you trust the download.

- **Windows** may show “Windows protected your PC”. Choose **More info**, then **Run anyway** if offered.
- **macOS** may refuse to open Lala. Try opening it once, then open **System Settings → Privacy & Security**. Look for **Open Anyway** beside Lala. See [Apple's instructions](https://support.apple.com/guide/mac-help/open-a-mac-app-from-an-unknown-developer-mh40616/mac).

If your computer's policy blocks the app, ask its administrator. Leave system protections on.

## Pi is missing or won't start

Open **New session** and read the first message.

| What you see | What to do |
| --- | --- |
| **Pi is missing** | Lala can't find the program that runs agents. Install Pi using the [quickstart](https://docs.earendil.com/pi/latest/quickstart) for your system. Click **Look again**. |
| **Pi isn't working** | Pi was found but failed to start or answer. Press **Look again**. If it still fails, read the reason on the card. |
| **This Pi is too old for Setup** or a missing Node error | Install Pi again with Pi's installer. This also brings Node. Restart Lala if it still sees the old installation. The tests use Pi 1.11.0. |
| **Git is missing** | Install [Git](https://git-scm.com/downloads/) and choose **Look again**. Make a first commit before asking for edits. |
| **GitHub CLI is missing** | Local work can continue. For issues and pull requests, install [GitHub CLI](https://cli.github.com/) and sign in to GitHub with it. |

If Pi works but Lala shows old settings, choose **Setup → Behaviour → Read Pi again**. Check the version and folder there.

## A model is missing or sign-in failed

**A model is missing** means Pi started but listed no available models. Click **Choose one in Setup**, then **Add an account**. Pick the entry for your plan or key. Finish any browser or device-code step before closing the prompt.

Check **Signed in** and select a **Default model**. If the provider still refuses a request, check that your account covers that model. See [Pi's provider guide](https://docs.earendil.com/pi/latest/providers). Keep keys and sign-in codes out of the chat and bug reports.

## A crew looks stuck

1. Open **Inbox → Needs you**. A permission, decision or plugin question can be waiting there.
2. Check the current step in chat and the latest round under **Files → Notes**. If the same check keeps failing, choose **Stop here** at the limit and tell the lead what to change.
3. For **Try again**, fix the problem shown first. A retry can repeat work. Check whether a request already reached another service.
4. To interrupt an active session, choose **Stop**. Review **Changes** before sending new instructions. Quitting and reopening can resume work.

If the checker changed the project, look for edits or test output that appeared while it checked. Remove only unwanted changes. **Undo these changes** restores a whole file to its starting state or removes a file added during the session.

## My plan is full

Open **Usage** and choose **Read again**. If a plan shows 100% used, look for **starts again**. Wait for the reset or pick a model covered by a different account. Check [crew model overrides](crews.md) too. A model billed by API key can cost extra.

A reading may be old if the provider's program failed. Some plans have no meter Lala can read. **API keys, last 30 days** shows costs recorded by Lala, which may differ from your bill.

Two other limits can look similar.

- **% full** under the message box shows how much of the model's memory the lead used. Click it, say what to keep and choose **Tidy it**. The chat stays visible.
- **Let it go on** extends a [crew limit](how-it-works.md#limits). It can't increase a provider's allowance.

## I can't bring the work into my branch

Open **Changes** after the crew stops. If Git couldn't save the work, check the error in chat. Fix it, review all pending files and choose **Commit**.

**Bring into main** appears when the session has commits to merge, no uncommitted files and your original folder is on `main`. A different branch gives the button a different name. Save or put aside your own edits first.

If the changes conflict, Lala tries to abort the merge. Ask the lead to bring your current branch into the session and resolve the conflict there. Review the result and try again.

If the project had no commit when work began, check the original folder. The crew may have edited it directly. There may be no branch to merge.

## A crew doesn't start because of git

A crew works in a copy that git makes. If git can't read the project, no crew starts and your folder stays as it was. The message in the chat ends with git's own reason. Run `git status` in the project folder, fix what it names, then ask again.

## The folder is already open

Quit the other window or finish the terminal command. Only one process can use a [Lala folder](files.md) at a time.

[All guides](README.md) · [Report a bug](../CONTRIBUTING.md) · [Report a security problem privately](../SECURITY.md)
