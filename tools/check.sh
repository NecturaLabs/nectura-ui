#!/usr/bin/env bash
# Format check, clippy, tests and licence metadata, standalone (the same lints an application's CI
# applies).
set -euo pipefail
cd "$(dirname "$0")/.."
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
# LICENSES/ (REUSE layout, which licence scanners look for) holds the root licence texts unchanged.
cmp LICENSE-MIT LICENSES/MIT.txt
cmp LICENSE-APACHE LICENSES/Apache-2.0.txt
if command -v reuse >/dev/null; then
  reuse lint --lines
else
  printf '\n(reuse not installed; CI runs it)\n'
fi
