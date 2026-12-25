# Contributing

Bug reports and small fixes are welcome as they are. For anything bigger, open an issue first and say what it is for. Lala stays small on purpose, so a good idea can still get a no.

Found a security problem? See [SECURITY.md](SECURITY.md).

## Send a change

1. Branch from `dev`.
2. Read [AGENTS.md](AGENTS.md). Its rules are for people too.
3. Make one change per commit, and say in the message why it is there.
4. Run the checks. `dev/test` and `dev/test-window` need Docker. Without it, run `bash dev/checks.sh`.
5. Open a pull request into `dev`. Say what you checked. Add a picture if the window looks different.

Nothing that reports back to anyone ships with Lala, and Lala doesn't recommend anything that does. [PRIVACY.md](PRIVACY.md) says what leaves the computer. If your change adds to that, add it there. `dev/test-privacy` shows what Lala connects to. Run it, and the *first start* workflow on GitHub, before a release.

After changing a dependency, run `dev/run node dev/notices.mjs`. It updates the list of licences that ships with the app.

Everything you send is under the [MIT License](LICENSE). Send only what is yours to give, and that goes for pictures too: the painting is drawn from code and copies nobody.
