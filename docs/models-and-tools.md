# Models and tools

The first group in **Setup** changes Pi. Pi in a terminal sees those changes too when it uses the same settings folder. The second group belongs to Lala, including guardrails, crews, schedules, hooks and memory.

## Accounts and models

Open **Setup → Models and accounts → Add an account**. Choose **Sign in** for a supported account or plan, or **API key** for a key. Follow Pi's prompts. **Sign out** here also signs you out in Pi. If a key comes from the environment, change it there.

For a local model or another compatible service, choose **Add your own provider**. Give it a short name, the service address, the API it speaks and one model ID per line. Enter a key only if needed. Pi keeps these settings in `models.json`. Treat that file as private.

| To change | Where to choose |
| --- | --- |
| Pi's default | **Default model** in Setup. Picking a model on **New session** also changes Pi's default. |
| One session | Click the model under the message box in an existing session. **Make this Pi's default** shares that choice. |
| One role | **Setup → Ensembles**. Click the model beside the role. A choice there takes priority over the session. |
| The judge | **Setup → Guardrails → The judge**. See [Permissions](permissions.md#what-the-judge-sees). |

Open the model picker again to set **Thinking** if the model offers levels. Changes apply to new turns. After changing Pi elsewhere, use **Setup → Behaviour → Read Pi again**.

See Pi's [models](https://docs.earendil.com/pi/latest/models) and [provider instructions](https://docs.earendil.com/pi/latest/providers).

## Skills, commands and instructions

- **Skills → Write a skill** creates a `SKILL.md` in Pi's skills folder. Keep the name, describe when to use it and write the steps. The description helps an agent choose it. See [Pi skills](https://docs.earendil.com/pi/latest/skills).
- **Commands → Write a command** saves reusable text. Put `$ARGUMENTS` where the words after the command should go.
- **Instructions** edits Pi's shared `AGENTS.md`. Under **For one project**, **Edit** changes that project's own `AGENTS.md` in your original folder. Commit it if a new working copy should include it.
- **Memory** holds facts for the lead across projects. When asked **Remember this in every session?**, choose **Remember it** or **No**. Review or remove saved lines here.

Type `/` in the message box to pick a skill or command. Type `@` to name a project file.

## Plugins and project trust

In **Setup → Plugins**, search npm. Use **Read it** before **Add**. Lala requests the exact version shown. Search results marked **not reviewed** haven't been checked for you. A plugin runs code as you, even outside the tools it gives agents. See [Pi packages](https://docs.earendil.com/pi/latest/packages).

The switch on an installed user package keeps it installed while turning its resources off. Turning it back on clears the package's resource filters. **Remove** takes it out of Pi too.

In **Skills**, **Plugins** or **Commands**, switch from **Everywhere** to a project to see what it brings. Review the project's Pi files before choosing **Trust it**. They can load code and start services. Use **Stop trusting it** to withdraw that choice. Trust is separate from tool permissions.

## MCP servers

An MCP server gives agents tools for another service. For example, a manual server might offer search and page lookup.

1. Choose **Setup → MCP servers → Add a server**.
2. Give it a short name. Enter its web address or the command that starts it. Quote arguments that contain spaces.
3. If needed, enter one `NAME=value` per line under **Headers or environment**. Web servers get headers. Local programs get environment variables.
4. Click **Add it**. For a web server that needs an account, choose **Sign in**. Click **Try them** to check connections.

Pi keeps these entries in its user `mcp.json`. Use the switch beside a server to turn it off.

### How agents find tools

Ask for the result, for example “Search the manual for tide tables and give me the page number.”

By default, Pi gives the model a short entry for each server. In Pi's `codemode`, the agent can search for matching tools, look up the inputs for a match and call it. This keeps full tool catalogs out of the model's view until needed. Calls still go through [Lala's permission checks](permissions.md).

Pi also supports `deferred` tools that `tool_search` can load for the model, `direct` tools shown up front and `hidden` tools that agents can't call. See [Pi's MCP guide](https://docs.earendil.com/pi/latest/mcp).

## Hooks

**Setup → Hooks → Add a hook** runs your own command when an agent starts or stops, or before or after a tool. It runs in the agent's working folder, which can be your project or the session's copy.

Leave **Which tool** empty for all tools. To match either file tool, enter `write|edit`. This is a regular expression that must match the whole tool name.

The command gets `LALA_EVENT`, `LALA_TOOL` and `LALA_INPUT`. The last is JSON cut off after 30,000 characters and may be incomplete. Treat it as untrusted data. Each command has a 60-second timeout.

A **Before a tool runs** hook runs before permission review. If it fails, the tool is blocked, even in YOLO. An after hook can't undo a call.

[All guides](README.md) · [Privacy](../PRIVACY.md)
