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
