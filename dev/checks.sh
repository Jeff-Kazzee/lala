#!/usr/bin/env bash
# Every check, on Linux, macOS or Windows. Uses real Pi and a pretend model, so it costs nothing.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p .cache/pi && cp dev/pi/package.json .cache/pi/
[ -d .cache/pi/node_modules ] || (cd .cache/pi && npm install --ignore-scripts --no-audit --no-fund --silent)
export MAZU_PI="$PWD/.cache/pi/node_modules/@earendil-works/pi-coding-agent/dist/cli.js"
cp core/assets/mazu.ts .cache/pi/mazu.ts && node dev/gate.test.mjs .cache/pi/mazu.ts
# The list of licences reads the same on every system, so one of them checks it.
if [ "$(uname)" = Linux ]; then node dev/notices.mjs --check; fi
cargo clippy --all-targets -- -D warnings
cargo test
