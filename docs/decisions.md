# Decisions

Short architecture decision records. Add a new row and section when a decision changes; do not rewrite history.

| # | Date | Decision | Status |
|---|---|---|---|
| 1 | 2026-12-14 | Backend on Laravel for Rust (`laravel/rust-framework`, branch `0.x`) | Accepted |
| 2 | 2026-12-14 | React + TypeScript through the framework's Inertia adapter | Accepted |
| 3 | 2026-12-14 | Engine is a framework-free crate run by a separate worker container | Accepted |
| 4 | 2026-12-14 | Stock PostgreSQL with partitioned raw samples and rollup tables | Accepted |
| 5 | 2026-12-14 | Multi-user, per-user data; env-bootstrapped admin; invite-only by default | Accepted |
| 6 | 2026-12-14 | Four spend safeguards in v1 | Accepted |
| 7 | 2026-12-14 | In-app incidents plus one generic webhook | Accepted |
| 8 | 2026-12-14 | Live updates through framework broadcasting, polling as fallback | Accepted |
| 9 | 2026-12-14 | Terminal/printout theme tokens, sans UI text with mono numbers | Accepted |
| 10 | 2026-12-14 | Framework bugs: pause, fix upstream by pull request, then resume | Accepted |
| 11 | 2026-12-15 | Samples in one plain table, percentiles computed on read; partitions and rollups deferred | Accepted, amends 4 |
| 12 | 2026-12-15 | Live pages refresh by polling first; broadcasting comes later | Accepted, amends 8 |
| 13 | 2026-12-15 | No model catalog: the user types the model id and its prices | Accepted |

## 1. Laravel for Rust
Chosen deliberately although it is beta: a second goal of this project is to find and fix real framework problems. Cost: breaking changes and gaps. Mitigation: pin the version, record everything in `LARAVEL_RUST_FINDINGS.md`.

## 2. Inertia
Less API boilerplate and more of the framework exercised. Consequence: the OpenAPI-documented JSON API is a smaller, separate surface under `/api/v1` for exports and automation, not the UI's transport.

## 3. Engine and worker
Load generation in the web process would distort both the web latency and the measurements. The engine has no framework dependency so it can ship as a crate and CLI.

## 4. PostgreSQL without extensions
Easiest for contributors to run. Raw samples are partitioned by time and dropped by partition; charts read rollups. Revisit TimescaleDB only if rollups prove insufficient.

## 5. Users
The first admin comes from `IW_ADMIN_EMAIL` and `IW_ADMIN_PASSWORD` on first boot (as Grafana and Langfuse do). Others join by single-use invite link that the admin copies, with email optional (as n8n and Grafana do). Sign-up with approval and open sign-up are opt-in (as in Open WebUI and Gitea). A CLI command resets a lost admin password. Roles are admin and member; no teams. Admins see per-user spend totals but never another user's keys or results. Disabling a user pauses their probes and keeps their data.

## 6. Spend safeguards
Pre-run estimate with confirmation; hard budgets per user and per endpoint; run limits with abort and a global pause; cheap defaults for new endpoints. The worker enforces them.

## 7. Alerting
Threshold and regression rules per endpoint, an incident timeline, and one outbound webhook. Email and chat integrations come later.

## 8. Live updates
Events go through the framework's broadcasting to its Reverb server. The framework documents that server as a local development tool, so this is a known risk (finding F-001); pages must keep working on polling.

## 9. Design
See [design.md](design.md).

## 10. Framework bugs
When implementation hits a framework bug: stop, reproduce it, fix it in a fork, and the maintainer opens a pull request upstream. Work resumes when it is accepted. If it is rejected, apply an app-level workaround and record it.

## 11. Plain samples table for now
Decision 4 planned time partitions and rollup tables. At one probe per minute per endpoint, a busy install writes tens of thousands of rows a day, which PostgreSQL aggregates with `percentile_cont` in milliseconds using the `(endpoint_id, measured_at)` index. So v1 stores samples in one table and computes percentiles when a page loads. Partitioning and rollups return when measured query times call for them; the read queries live in one module (`app/src/services/metrics.rs`) so that change stays local.

## 12. Polling before broadcasting
Pages refresh with Inertia polling (10 to 15 seconds). It needs no WebSocket and works everywhere. The Reverb container still runs, and broadcasting will be layered on for benchmark progress once finding F-004 (runtime Echo configuration) is settled.

## 13. No model catalog
The Add endpoint page briefly fetched OpenRouter's public model list to offer a searchable picker and to fill in prices. The maintainer chose to drop it: the user types the model id and the input and output price per million tokens. Consequences: the page makes no outbound call, prices are tagged "entered by you" instead of provider-reported, and they can go stale if the provider changes them. Because budgets are computed from prices, an OpenRouter endpoint cannot be saved without them (0 is allowed for free models); local endpoints may leave them empty. The only call left to OpenRouter's own API is the key check when a credential is saved.
