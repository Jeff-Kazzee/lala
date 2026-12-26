# Make your first change

Try Lala on a new folder called `Harbor`. You'll ask for one file, check it and bring it into that folder.

**Lala has no sandbox.** Agents run as you. They can read files outside the project. Use a computer and project where you're comfortable with that. Read [Privacy](../PRIVACY.md) before you send anything.

## Install Lala

Install [Git](https://git-scm.com/downloads/) and follow [Pi's quickstart](https://docs.earendil.com/pi/latest/quickstart) through installation. Git saves versions of your files. Pi runs the agents. You can sign in from Lala.

Use the [download instructions](../README.md#get-it) to find Lala 0.1.1 under **Releases**. The installers are unsigned. Windows and macOS have had less testing than Linux.

| System | What to open |
| --- | --- |
| Windows | Run the `.exe` installer, then open Lala from Start. |
| macOS on Apple silicon | Open the `.dmg`. Drag Lala into Applications and open it there. |
| Linux | Open the `.deb` or `.rpm` for your distribution in its software installer. Then open Lala. |

If the system blocks the app, [check the warning](troubleshooting.md#the-system-blocks-the-installer-or-app).

## Choose a model

A model writes the replies and decides which tools to use. Your provider may charge for its use.

1. Open **Setup → Models and accounts**. If your provider appears under **Signed in**, skip to step 3.
2. Choose **Add an account**. Pick your provider under **Sign in** and follow the browser instructions. If you use an **API key**, choose that entry and paste it only in the key prompt.
3. Choose a **Default model**. Click **Back to your sessions**.

## Make a practice project

Open PowerShell on Windows or Terminal on macOS or Linux. Start in a folder you can find again, with no `Harbor` inside it. Run these lines one at a time.

```sh
git init -b main Harbor
git -C Harbor -c user.name=Demo -c user.email=demo@example.invalid commit --allow-empty -m "Start Harbor"
```

The second line saves a starting point, called a commit. The sample identity applies only to that commit. You don't need a GitHub account.

**Wait for the first commit to succeed.** Without a commit, agents can change the original folder directly, even if you already set up Git.

## Ask for one file

1. In **New session**, click **Add a project**. Choose the `Harbor` folder you just made.
2. Under the message box, change **Auto** to **Ask first**.
3. Send this message.

   > Use Build to create hello.txt with one line that says hello 1. Check the text. Change nothing else.

4. When a question appears under **Inbox → Needs you**, read the path and the proposed change. Choose **Allow once** for the expected edit. Choose **Don't allow** for anything you don't want.

One agent writes the file. Another checks it. **Allow once** lets one step run. You'll decide whether to accept the result separately.

## Check the work and bring it home

When you see **Accept what Build did?**, choose **See evidence**. Read what the checker actually saw. Open **Changes** and check that only `hello.txt` changed and the line is right.

![A Build session at the decision step. The question is in the middle, with notes and changed files on the right.](window.webp)

- If something is wrong, choose **Not yet**. Tell the lead what to fix. The files stay in place.
- If it's right, choose **Accept it**. Look for the chat note that Git saved the work on `lala/<session>`. That's a separate branch, a line of work in the same project.

To put the file in your original folder, open **Changes**, click **Bring into main** and confirm. This merges the session's commits into your project. Open `Harbor/hello.txt` to see the result. Neither button pushes to a server.

On your own projects the button names the branch currently open in your original folder. Check that name before you merge. [If the button is missing](troubleshooting.md#i-cant-bring-the-work-into-my-branch), check for unsaved changes.

[All guides](README.md) · [How it works](how-it-works.md)
