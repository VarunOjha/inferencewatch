# Changelog

All notable changes are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- Project foundations: license, contributor docs, architecture, decisions, metric definitions, design tokens, roadmap, agent wiki.
- Cargo workspace: Laravel for Rust application (`app/`), `inferencewatch-engine` and the `iw` CLI stub.
- Docker: production image, Compose stack (app, worker, scheduler, reverb, postgres, one-shot init) with health checks, JSON logs and persistent volumes; first boot generates instance secrets and runs migrations.
- Development container, `scripts/dev.sh`, `scripts/check.sh` and a CI workflow.
- Accounts: first admin from `IW_ADMIN_EMAIL` / `IW_ADMIN_PASSWORD`, sign in and out with throttling, single-use invite links, optional sign-up with approval or open sign-up, admin and member roles, disable/enable/remove users, `admin:reset-password` command.
- App shell in the approved design: sidebar navigation, Terminal (dark) and Printout (light) themes, settings for profile, password and appearance, users and invites page for admins.
- Engine: streaming OpenAI-compatible client that measures TTFT, TPOT, inter-token latency and tokens per second; classified failures; cost estimates and forecasts; a closed-loop load generator with abort, spend cap and duration cap; in-process mock provider for tests. `iw probe` and `iw bench` commands.
- Credentials (encrypted at rest, OpenRouter keys verified before saving) and endpoints (OpenRouter with catalog prices, or any OpenAI-compatible base URL) with a per-endpoint probe policy and daily budget.
- Continuous probes: the scheduler queues due endpoints every minute, the worker measures them through the engine and stores samples; endpoint status follows results (operational, degraded, rate limited, down).
- Live Overview and endpoint pages: KPI tiles, TTFT percentiles, probe heartbeat, recent probes, "Probe now"; pages refresh by polling.
- Spend safeguards for probes: per-endpoint daily budget, per-user monthly cap, per-user pause and an admin kill switch for the whole instance, all enforced in the worker before a request is sent.
- `iw mock`: a fake OpenAI-compatible provider, and a `demo` Compose profile that runs it, for trying the product without spending anything.
- Incidents with four built-in rules (down, rate limited, TTFT regression, budget reached) and webhook delivery with retries.
- Benchmark workspace: concurrency sweeps with server-checked cost forecast, hard stop, live progress, abort, baseline comparison and CSV/JSON export.
- Compare page, Analytics page (latency trend, hour-of-day heatmap, daily spend, incidents) and an admin retention setting with a nightly prune.
- Read-only `/api/v1` with hashed bearer tokens and an OpenAPI 3.1 document at `/openapi.yaml`.
- Add endpoint: a searchable model picker over the live OpenRouter catalog (name, id, prices, context size, free and low-cost filters, keyboard navigation) replaces the plain browser datalist; picking a model fills the display name.
