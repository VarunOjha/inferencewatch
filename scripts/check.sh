#!/usr/bin/env bash
# Everything CI checks, run in Docker: format, lint, tests, frontend build and types.
set -euo pipefail
cd "$(dirname "$0")/.."
scripts/dev.sh cargo fmt --all --check
scripts/dev.sh cargo clippy --workspace --all-targets -- -D warnings
scripts/dev.sh bash -c 'cd app && npm ci --no-audit --no-fund && npm run types:check && npm run check && npm run build'
scripts/dev.sh cargo test --workspace
echo "✓ all checks passed"
