# Roadmap

Each milestone is independently testable and ends with a commit series and a changelog entry.

| # | Milestone | Done when |
|---|---|---|
| M0 | Foundations | Repo, license, contributor docs, architecture, decisions, design tokens ✅ |
| M1 | Skeleton and Docker | `docker compose up` starts app, worker, scheduler, reverb and Postgres with health checks, migrations, structured logs; checks run in Docker ✅ (the CI workflow is written but has not run on GitHub yet) |
| M2 | Auth, users and app shell | Admin from env, sign in and out, invites, roles, disable user; themed shell with sidebar in both themes ✅ |
| M3 | Engine v0 | Streaming OpenAI-compatible client measuring TTFT, TPOT, inter-token latency; `iw probe` CLI; tests against a mock provider ✅ |
| M4 | Endpoints and credentials | Create, edit, delete endpoints; encrypted keys; model id and prices entered by the user; "Probe now" ✅ |
| M5 | Continuous probes | Scheduler to queue to samples; rollups; Overview and Endpoint explorer with live data ✅ (percentiles are computed from raw samples; rollup tables are deferred, see decision 11) |
| M6 | Safeguards and incidents | Budgets, hard stops, global pause; alert rules, incidents, webhook ✅ (four built-in rules; thresholds are not adjustable yet) |
| M7 | Benchmarks | Concurrency sweeps with estimate and confirm, live progress, abort, history, baseline regression flags, CSV/JSON export ✅ (progress refreshes by polling, not WebSocket) |
| M8 | Compare and analytics | Model comparison, long-range charts, heatmap, incident list, retention settings ✅ |
| M9 | API and release | OpenAPI-documented `/api/v1` ✅, setup docs ✅, security review ⏳, first run against a real provider ⏳, `v0.1.0` tag ⏳ |

## Before tagging v0.1.0

- Run probes and a small benchmark against a real OpenRouter model and compare the numbers with `iw probe`.
- Run the CI workflow on GitHub for the first time.
- A security review pass (`SECURITY.md` lists what matters most).
- Health checks for the worker and scheduler containers.

## After v1

- Live updates over WebSocket (finding F-004), adjustable alert thresholds, email and chat alert channels.
- Rollup tables and partitioning when sample volume needs them (decision 11).
- Admin view of per-user spend, teams, a public status page.
- The split sign-in page with the brand panel from the design board.
