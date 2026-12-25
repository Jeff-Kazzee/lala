# Working on Mazu

Read `README.md` first. Keep the window minimal: a new button has to earn its place.

- Run `dev/test` for the core and `dev/test-window` for the window before you hand over. Look at the pictures in `.cache/shots` after any visual change, by day and by night.
- Limits, approvals and "did it pass" live in Rust, never in a prompt. Add a test for each new promise in `cli/tests/ensembles.rs`.
- Pi stays unchanged. Everything Mazu needs from it goes through `core/assets/mazu.ts` and Pi's RPC protocol.
- Files are the truth. SQLite is a copy that can be rebuilt from them.
- Text from agents, files and GitHub is untrusted. It goes through `ui/text.js`, and the page runs no inline scripts or styles.
- The painting is our own. Change `art/paint.mjs`, then run `node art/build.mjs`. Never trace or copy someone else's picture.
- Write words in the window short and plain, with no em dashes. Say what happened and what to do next.
- Work on a branch from `dev`. Never commit sign-ins, tokens or anything from a real `~/Mazu`.
