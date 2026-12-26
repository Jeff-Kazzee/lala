# Privacy

Lala collects nothing. It has no account, no tracking and no update check, it sends no crash reports of its own, and the people who make it never hear from it. Your chats, notes and settings are plain files in `~/Lala` on your computer.

Agents need a model, though, and you may connect other services. This is what leaves the computer, when, and who gets it. We measured it on Linux and Windows, and not yet on a Mac.

| What | When | Who gets it |
|---|---|---|
| Your messages, and the files, pictures and command results agents read | While agents work, and when a schedule starts a session | The model you picked. A model on your own computer keeps all of it there |
| A risky step, the contents of a file it would write, and what you wrote in the session | In Auto, before that step runs | The judge: the model of the agent that takes the step, or the one you picked under Setup, Guardrails |
| Whatever a command sends, for example `npm install` or `git push` | When an agent or you run it | Whoever that command talks to |
| Your sign-in | When you add an account | That provider |
| The words you search for | When you search for a plugin | npm |
| Which package you want. It is downloaded from there | When you add or update a plugin | npm |
| Which version of Pi and its plugins you have, to download newer ones | When you press *Update Pi and its plugins* in Setup | pi.dev and npm, or wherever a plugin comes from |
| Which repositories you ask about | When you open Issues or Pull requests, with a project that is on GitHub | GitHub, through the `gh` program and your sign-in there |
| A branch, or a pull request | When you press the button for it | GitHub, or wherever your project is kept |
| A request for the current branch tips | After an agent has permission to push all branches, before a possible question about ignored files. This request sends no commits | The destination Git remote |
| A question about how much of your plan is used | When you open Usage | Anthropic, OpenAI, xAI or OpenCode, through their own programs, and only the ones you have installed |
| What an agent asks a server or plugin, and what a plugin sends by itself | When you added one and it is on | That server, or whoever the plugin talks to |
| What an agent is about to do or has just done, if a hook's command sends it on | When you wrote a hook and it is on | Whoever that command talks to |

A link you click opens in your browser, so that site knows you came.

## Pi

Pi in a terminal asks pi.dev for its newest version and its list of models, and it can download two small search tools from GitHub. Lala starts Pi with all of that switched off. It stays on when you run `pi` yourself, and `PI_OFFLINE=1` turns it off there.

Pi has a setting to send usage statistics to its makers. It is off unless you turn it on, under Setup, Behaviour.

## The window

On Linux the window connects to nothing.

On Windows it is drawn by WebView2, which is part of Windows and made by Microsoft. Left alone, it calls Microsoft while the window is open: it fetches settings with a random ID from `config.edge.skype.com`, asks `edge.microsoft.com` for updates to its parts, and contacts `ecs.nel.measure.office.net`. Lala turns all of that off, and lets it look up no address on the internet. Windows updates WebView2 itself, whether Lala is open or not. Two more things are not in Lala's hands: Windows [may send Microsoft data about WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/data-privacy), which follows *Diagnostic data* in Windows Settings, and a report if WebView2 itself crashes. If your Windows doesn't have WebView2 yet, Lala's installer downloads it from Microsoft.

On a Mac we have not measured the window yet.

## How we know

Before a release we record every connection that Lala and everything it starts make, on Linux and on Windows: from the start, through a whole session with a pretend model, to five idle minutes. Only connections inside the computer are allowed, such as the one to that model. Run it yourself with `dev/test-privacy`, or read `dev/first-start.mjs` for Windows.
