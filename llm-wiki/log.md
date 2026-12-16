# Log

| Date | Session | Area | Action | Result |
|---|---|---|---|---|
| 2026-12-14 | planning | product | Ten planning decisions taken (see docs/decisions.md) | ✅ |
| 2026-12-14 | planning | design | Ten-screen design board reviewed; user model revised to env admin + invites; approved for v1 | ✅ |
| 2026-12-14 | planning | repo | M0 foundations: license, contributor docs, architecture, decisions, metrics, design tokens, roadmap, findings file | ✅ |
| 2026-12-14 | planning | framework | F-001 recorded: bundled Reverb server documented as local-development only | ⏳ evaluate in M1 |
| 2026-12-15 | m1-skeleton | repo | Cargo workspace (app from laravel/rust skeleton dba6abd, engine + cli stubs), laravel-rust 0.3.0 locked, features database-postgres + reverb | ✅ |
| 2026-12-15 | m1-skeleton | docker | Production image + compose (postgres, init, app, worker, scheduler, reverb); fresh `up` from empty volumes: all healthy, `/up` 200, home 200, 4 migrations, secrets file 0600; WebSocket connect + subscribe OK | ✅ |
| 2026-12-15 | m1-skeleton | checks | `scripts/check.sh` passes (fmt, clippy -D warnings, frontend types/lint/build, tests); CI workflow written, not yet run on GitHub | ✅ |
| 2026-12-15 | m1-skeleton | framework | F-001 downgraded to S3; new F-002 (key:generate vs Reverb validation), F-003 (banners not JSON), F-004 (build-time VITE_ Reverb vars) | ⏳ F-002 needs maintainer decision |
| 2026-12-15 | m2-auth | app | Users (role, status, last seen), invites (hashed + encrypted token), settings table; sign in/out with throttle, invite accept, optional registration, admin user management, `admin:ensure` + `admin:reset-password`; 22 feature tests pass | ✅ |
| 2026-12-15 | m2-auth | frontend | Design tokens in Tailwind v4, self-hosted fonts, AppLayout/AuthLayout/SettingsLayout, pages for sign in, invite, register, overview, settings, users; types, lint and build clean; checked in headless Chrome in both themes | ✅ |
| 2026-12-15 | m2-auth | docker | init now runs `admin:ensure` after migrate; first start requires IW_ADMIN_EMAIL / IW_ADMIN_PASSWORD | ✅ |
| 2026-12-15 | m3-engine | engine | Built by a background agent, reviewed by test run: client, SSE parsing, timings, failure classes, cost, load generator, mock, `iw probe`/`iw bench`; 56 engine + CLI tests; never run against a real provider | ✅ |
| 2026-12-15 | m4-endpoints | app | Credentials (Encrypted column, key check via OpenRouter `/key`), endpoints (catalog prices, probe policy, daily budget), ownership returns 404 across users; 8 tests | ✅ |
| 2026-12-15 | m5-probes | app | samples table, `RunProbe` job, `probes:queue-due` schedule, status transitions, metrics queries (percentile_cont), live Overview / endpoint pages with polling; verified on the running stack against `iw mock` | ✅ |
| 2026-12-15 | m6-budgets | app | Endpoint daily budget, user monthly cap, user pause, admin instance pause; enforced before sending; tests prove blocked probes never reach the provider | ✅ (incidents and webhook still to do) |
| 2026-12-15 | m5-probes | docs | Decisions 11 (no partitions/rollups yet) and 12 (polling before broadcasting) recorded as amendments | ✅ |
| 2026-12-15 | m6-incidents | app | incidents table, four built-in rules evaluated after each probe, `DeliverWebhook` job (3 tries), alerts settings page, incidents on Overview; 5 tests | ✅ |
| 2026-12-15 | m7-benchmarks | app | benchmarks table, engine load plan with spend cap and 20 min limit, event channel to async storage, abort poll, baseline, CSV/JSON export, workspace and run pages; 8 tests; real run on the stack against `iw mock` (160 requests, 4 stages) | ✅ |
| 2026-12-15 | m8-analytics | app | Compare, Analytics (e2e trend, hour-of-day heatmap, daily spend), retention setting + nightly prune; 5 tests | ✅ |
| 2026-12-15 | m9-api | app | `/api/v1` read-only with hashed bearer tokens (`RequestGuard`), `public/openapi.yaml`, API tokens page; 5 tests | ✅ |
| 2026-12-15 | release | docs | README, roadmap, architecture, security, findings notes and screenshots updated; workspace total 113 tests, `scripts/check.sh` passes | ✅ |
| 2026-12-15 | polish | frontend | `ModelPicker` combobox on Add endpoint (search, filters, prices, context, keyboard); confirmed the page receives the live OpenRouter catalog (470 models); checked in headless Chrome | ✅ |
| 2026-12-15 | polish | app | Maintainer asked to stop fetching the catalog: removed `openrouter::catalog`/`find` and the `ModelPicker`; model id and prices are user-entered (required for OpenRouter, optional for local), editable on the endpoint page, new `U` provenance tag; test asserts no outbound request; decision 13 | ✅ |
| 2026-12-15 | scope | product | Maintainer decision 14: remove prices, cost and budgets (target is self-hosted vLLM/Ollama; OpenRouter is a test path). Migration 000011 drops columns; `spend` service, budget handlers, PriceFields, daily-spend chart removed; Safeguards page keeps pause switches; benchmark form shows load instead of cost; OpenAPI and docs updated; 112 tests | ✅ |
| 2026-12-16 | fix | engine | First real-provider run (maintainer's OpenRouter key, 4 Chinese flash models) showed blank TTFT/TPOT/tok/s: all are reasoning models and the engine only counted `delta.content`. Engine now counts reasoning deltas as tokens and records time to first answer separately; mock can emit reasoning; `samples.ttfa_ms`; 118 tests. Verified on a live qwen3.7-flash probe: TTFT 731 ms, 117.6 tok/s, no answer time at max_tokens 32 | ✅ |
