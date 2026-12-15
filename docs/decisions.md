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
