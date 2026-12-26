# Change a crew

Open **Setup → Ensembles**. Choose **Edit** beside **Build** or **Research**, change the text and click **Save**. Wait until the crew is idle. Lala reads the file again between turns, but sets the starting limits when the run begins.

To change just one agent's model, click the model beside its role. To undo that choice, pick **The session's model**. **Names** sets a theme for the lead. Choose **No names, just roles** to show the names in the file.

## Make a crew for small text changes

1. Choose **Make an ensemble**. Enter `copy` as the **Short name** and click **Go on**.
2. Replace the whole starter text with the following TOML. Click **Save**, then **Back**.

```toml
name = "Copy"
about = "Makes a small change to a text file and checks the exact wording."
steps = ["Write", "Proofread", "You decide"]
ask_at_end = true

[limits]
rounds = 2
minutes = 15
tokens = 100_000

[worker]
name = "Writer"
tools = ["read", "ls", "edit", "write"]
prompt = """
Change only the requested text. Keep the rest of the file intact.
Leave changes uncommitted. Call hand_over with a short summary.
"""

[checker]
name = "Proofreader"
tools = ["read", "ls"]
prompt = """
Read the file yourself. Compare it with the requested wording.
Call verdict with a check for each requirement and say what you saw.
Fail the work if the wording differs. Say exactly what needs fixing.
"""
```

In a fresh [practice project](get-started.md#make-a-practice-project), send “Use the copy crew to write hello.txt with just the line hello 1.” Look for **Copy** in the chat. Check **See evidence** and **Changes** before you accept. To choose the crew directly, use [the terminal](terminal.md#send-a-crew-directly).

## What each field does

The file is `~/Lala/ensembles/copy.toml`. The filename without `.toml` is the ID. Start with a letter or digit. Use up to 59 ASCII letters, digits, dashes or underscores. Setup lowercases the ID and turns spaces into dashes.

All fields below are required except `model` and `thinking`. Extra fields fail validation.

| Field | Meaning |
| --- | --- |
| `name` | Name shown in the window. |
| `about` | What the lead sees beside the ID when choosing a crew. Say when to use it. |
| `steps` | Exactly three labels for work, check and decision. Changing the labels leaves the order alone. |
| `ask_at_end` | `true` offers **Accept it** and **Not yet** after a pass. With `false`, Lala finishes without asking. It then commits pending changes in the copy only if the worker has `edit` or `write` among its `tools`. If the copy already held unsaved changes, or a commit you never accepted, when such a crew started, Lala asks that time and says why. It also asks if the work holds a [file Git ignores](how-it-works.md#when-the-crew-finishes). |
| `[limits]` → `rounds` | Number of attempts, each with a worker and a checker. |
| `minutes` | Working time shared by both agents. |
| `tokens` | New tokens shared by both agents, including calls to the judge. |

Use positive whole numbers for all three limits. Underscores make large numbers easier to read. See [what happens at a limit](how-it-works.md#limits).

Both `[worker]` and `[checker]` take the same fields.

| Field | Meaning |
| --- | --- |
| `name` | Role name. Give the two roles different names. |
| `tools` | List of Pi tools to request. File tools are `read`, `grep`, `find`, `ls`, `edit` and `write`. Shell tools are `bash` and `powershell`, where available. |
| `model` | Optional string in `provider/model` form. Omit it to follow the session. |
| `thinking` | Optional string. Use a level the model offers from `off`, `minimal`, `low`, `medium`, `high`, `xhigh` or `max`. Otherwise omit it to inherit the session setting. |
| `prompt` | Instructions for that role. Put this last so Setup can edit model choices safely. |

Lala adds `hand_over` for the worker and `verdict` for the checker. The worker can include a Markdown `report` with the summary. The checker returns `pass`, a list of checks with `name`, `ok` and `saw`, and `findings` for the worker.

A valid file can still name an unavailable tool or model. Pi can also supply enabled plugins and services. Removing `write` alone won't make a role read-only. A shell can write files too. Check [permissions](permissions.md).

[All guides](README.md)
