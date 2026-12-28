# What agents can do

For a first session, pick **Ask first** under the message box. Review **Setup → Guardrails → Always allowed** too. Existing permissions still count.

Lala has **no sandbox**. Agents can read what you can read. A script, plugin or local server can do anything your account can do, even when it starts in a separate Git copy.

## Pick a mode

Set **New sessions start with** under **Setup → Guardrails**. Lala starts in **Auto** unless you change it. Switching modes during a session applies to new turns. Use **Stop** to interrupt work already running.

| Mode | What happens |
| --- | --- |
| **Ask first** | Ordinary reads and simple commands Lala recognizes as reads can run. File edits, other commands, plugin tools and calls to connected services generally wait for you unless already allowed. |
| **Auto** | Ordinary reads, edits in the working folder and familiar commands such as tests and builds can run. A model judges other eligible calls. Some steps still need you. |
| **Plan** | The lead can read, ask questions and write notes. It can't send a crew. Choose **Read the plan**, then **Go ahead** to switch this session to **Auto** and start work. **Not yet** leaves Plan on. Tell the lead what to revise. |
| **YOLO** | Skips tool permission checks, including for pushes, deletions and settings. A hook can still block a tool. Crew limits, acceptance and questions about memory still apply. |

In Plan, the lead can look up tools. Lala blocks ordinary plugin calls and service tools without a read-only hint. A service read may still ask for permission.

## Answer a question

Read the command, file change or tool arguments. If the text is cut short, choose **Don't allow** and ask for a smaller step.

- **Allow once** lets this call run.
- **Don't allow** refuses the call. The agent may continue with other work.
- **Always allow** also saves the rule shown on the button for this project. Some calls can only be allowed once.

![A held push in Auto. The question shows the command, the judge's reason and the scope of Always allow.](judge-day.webp)

Check the scope. A project edit can offer **changes to this project's files**, even if the agent asked to edit just one file. A folder rule includes its subfolders. A tool rule can cover different arguments to the same tool. A command ending in an ellipsis can cover other arguments too.

To take permission back, click **Remove** beside the rule in **Always allowed**. To add a command yourself, choose **Allow a command**, enter the command, choose a project or **In every project**, then click **Allow it**.

A command rule matches the whole command unless it ends in a space and `*`. That suffix allows the same words with more arguments. It excludes shell chains and redirections. A broad Git rule doesn't cover a push unless the rule names the push.

## What the judge sees

In Auto, Lala checks saved rules first. For a call that needs judgment, it sends the proposed action, the reason it was held, working and draft paths, and recent words from you. That can include file contents or edits. It uses up to 12 recent messages from you, capped at 6,000 characters.

The judge defaults to the model making the call. That can be a crew member's own model. Pick a different one under **Setup → Guardrails → The judge**. Its new tokens count against the current [limits](how-it-works.md#limits). Its usage counts in **Usage**.

A clear yes can let the action run, even a push you asked for. Lala notes certain approvals in chat. A no, an unclear answer, a call too long to judge or a timeout of 45 seconds brings the question to you.

## What gets held

Lala looks for pushes, publishing, changes on GitHub, live services, deletions, lost work, admin rights, remote access, uploads, keys, sign-ins and other agents. It also checks writes outside the working folder, unfamiliar commands and plugin tools.

- In Auto, a service tool marked read-only can run on the server's word. A plugin's own read-only claim doesn't get that exception.
- A command rule or a yes from the judge can allow an ordinary push. If the outgoing history includes a [file Git ignores](how-it-works.md#when-the-crew-finishes), Lala asks you each time, even if you already agreed to keep it. **Allow once** covers just that push. Your saved rules stay as they were.
- When a session has a Git copy, Lala asks you directly before a recognized commit in your own project or on another branch. Have the crew switch back to its session branch in a separate command.
- Agents can keep drafts in the session's `evidence` folder. Round records get no draft exception.
- Recognized changes to Lala or Pi settings, a trusted project's `.pi` folder and protected folders Lala starts programs from go to you directly, except in YOLO.

## What can an agent push?

Outside YOLO, use a separate `git push origin HEAD`, name one or more branches, or use `git push --all origin`. Lala also understands a plain `git push` when the upstream and settings clearly identify the same branch. It checks the commits going to each destination and gives Git those exact commit IDs. For an authorized push of all branches it can ask the destination which tips already match and leave those out. A local copy of a remote branch never counts as proof.

If a branch or destination changes while you answer, ask the agent to try again. If Lala can't tell what would go, it stops. This includes aliases, patterns, mirrors, forced updates, tags and commands that make a commit and send it in one step. Use **Bring into** for the project's own branch. Lala's **Push** and **Open a pull request** send only the session branch. Each confirmation names any ignored files in the history, including deleted files. A changed destination, branch tip or list of ignored versions needs a fresh confirmation.

Lala checks the call it sees. It can miss what a script does, and the judge can be wrong. Even an ordinary build can run project code. Commands you type yourself and [hooks](models-and-tools.md#hooks) run under your account without this review.

[All guides](README.md) · [Privacy](../PRIVACY.md) · [Security](../SECURITY.md)
