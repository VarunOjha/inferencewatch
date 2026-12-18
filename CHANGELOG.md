# Changelog

All notable changes are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.2] - 2026-12-17

### Changed
- Verified against Ollama 0.40.23 (`iw probe`, `iw bench` and probes from the web app).

### Fixed
- `iw probe`: long labels no longer run into the value column.

## [0.1.1] - 2026-12-17

### Added
- Prebuilt container image at `ghcr.io/varunojha/inferencewatch` (linux/amd64), published by a release workflow on every version tag. `docker compose up` now pulls it; `--build` builds from source. `IW_VERSION` selects the version.
- Documentation site with plain-language guides to TTFT, TPOT, tokens per second and inter-token latency.
- README: "How it compares" section. `llms.txt`. crates.io metadata for the engine and the `iw` CLI.

## [0.1.0] - 2026-12-17

First public version. Tested against OpenRouter; not yet against vLLM or Ollama.

### Added
- **Engine and `iw` CLI:** streaming OpenAI-compatible client that measures TTFT, time to first answer token, TPOT, inter-token latency and tokens per second; classified failures; a closed-loop load generator with stages, abort and a duration cap. Reasoning ("thinking") tokens count as generated tokens. `iw probe` and `iw bench`.
- **Endpoints and credentials:** any OpenAI-compatible base URL or OpenRouter, model id typed by the user, keys encrypted at rest and never returned to the browser, a probe policy per endpoint.
- **Continuous probes:** scheduler, worker, samples, endpoint status (operational, degraded, rate limited, down), "Probe now".
- **Pages:** Overview, endpoint detail, Compare, Analytics (latency trend, hour-of-day heatmap, incidents), in Terminal (dark) and Printout (light) themes. Pages refresh by polling.
- **Benchmarks:** concurrency sweeps with confirmation, live progress, abort, history, baseline comparison, CSV and JSON export.
- **Safeguards:** pause switches per user and for the instance, one benchmark at a time, limits on concurrency, stages and duration, enforced in the worker.
- **Incidents:** three built-in rules (down, rate limited, TTFT regression) with webhook delivery and retries.
- **Accounts:** first admin from `IW_ADMIN_EMAIL` / `IW_ADMIN_PASSWORD`, single-use invite links, optional sign-up with approval or open sign-up, admin and member roles, `admin:reset-password`.
- **API:** read-only `/api/v1` with hashed bearer tokens and an OpenAPI 3.1 document at `/openapi.yaml`.
- **Operations:** one Docker image, Compose stack (app, worker, scheduler, reverb, postgres, one-shot init) with health checks and persistent volumes; first boot generates instance secrets and runs migrations; admin retention setting with a nightly prune.
- **Project:** MIT license, contributor guide, CI on every pull request, architecture and decision docs, agent wiki.

### Not included
- Prices, cost estimates and spend budgets were built during development and removed before release (decision 14).
- The fake-provider demo (`iw mock`, Compose `demo` profile) was removed before release; a fake server remains as a test helper only.

[Unreleased]: https://github.com/VarunOjha/inferencewatch/compare/v0.1.2...HEAD
[0.1.2]: https://github.com/VarunOjha/inferencewatch/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/VarunOjha/inferencewatch/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/VarunOjha/inferencewatch/releases/tag/v0.1.0
