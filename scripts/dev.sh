#!/usr/bin/env bash
# Run a command inside the development container (starts it if needed).
# Examples:
#   scripts/dev.sh cargo test
#   scripts/dev.sh bash -c 'cd app && npm ci && npm run build'
set -euo pipefail
cd "$(dirname "$0")/.."
docker compose -f compose.dev.yml up -d --build --quiet-pull >/dev/null
exec docker compose -f compose.dev.yml exec -T dev "$@"
