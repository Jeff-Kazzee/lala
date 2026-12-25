# Lala in a terminal

The `lala` command is a separate install. It shares the window's projects, sessions and [permissions](permissions.md). Close the window before working in the same [Lala folder](files.md).

Install [Rust](https://rustup.rs/) and follow [Get started](get-started.md) for Git, Pi and a model. From the root of the Lala source tree, run this once.

```sh
cargo install --path cli --locked
```

## Check the setup

```sh
lala
lala help
lala --help
lala check
```

The first three forms print the same help. **check** tries to get a version from Pi, Git and the optional GitHub CLI. Look for `missing` in the output. It doesn't test your sign-in.

## Start with the lead

From the folder containing the [practice project](get-started.md#make-a-practice-project), run this in a terminal that can accept your answers.

```sh
lala new Harbor "Make hello.txt"
```

The first lines give the session ID and the folder holding the chat and notes. The working copy, once created, is under `work/` in Lala's folder.

Read the choices after **Needs you**. Enter `y` for the first choice or `n` for the second. Use `a` only when **Always allow** appears and you want that rule. For a numbered list, enter a number. For a text prompt, type your answer. Enter alone cancels those prompts.

The command returns when work goes quiet. Read the result even if the command exited successfully. Use the window to [review and merge](get-started.md#check-the-work-and-bring-it-home) after the command ends.

## Return to a session

```sh
lala list
lala open make-hello-txt-3l6fl
lala say make-hello-txt-3l6fl "which model are you using?"
```

**list** includes settled sessions. Copy your own ID from the first column in place of `make-hello-txt-3l6fl`.

**open** shows recent chat and asks outstanding questions. It can also resume interrupted work across sessions in this folder. **say** sends a new message to the lead.

If input ends at a question, Lala stops the agents. You can reopen a saved acceptance question. Live tool and plugin prompts expire with the process.

## Send a crew directly

Save the [Copy crew](crews.md) first. Use a fresh practice project.

```sh
lala run Harbor copy "Write hello.txt with just the line hello 1."
```

The word after the folder is the crew's filename without `.toml`. The built-in IDs are `build` and `research`. Quote folder names that contain spaces.

**run** skips the lead. If your default is **Plan**, it uses **Auto** instead. Use **new** when you want a plan first.

## Check usage

```sh
lala usage
```

This shows available plan readings and the last 30 days of API key costs recorded by Lala. The desktop app runs schedules. The terminal command doesn't.

[All guides](README.md) · [Troubleshooting](troubleshooting.md)
