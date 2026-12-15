# AGENTS.md

Instructions for coding agents (Claude Code, Codex, Cursor and others) working in this repository.
Humans: see [CONTRIBUTING.md](CONTRIBUTING.md).

## What this is

InferenceWatch measures how LLM inference is *served*: latency, throughput, reliability. Its users run their own model servers (vLLM, Ollama); OpenRouter is only a convenient test target. It does not track prices or cost (decision 14).
Pre-alpha. Read [docs/roadmap.md](docs/roadmap.md) to see which milestone is current, and work only on that.

## Read before you change anything

| Need | File |
|---|---|
| How the parts fit | [docs/architecture.md](docs/architecture.md) |
| Why it is built this way | [docs/decisions.md](docs/decisions.md) |
| Exact metric definitions | [docs/metrics.md](docs/metrics.md) |
| Colors, type, UI rules | [docs/design.md](docs/design.md) |
| Framework conventions and skills | [app/AGENTS.md](app/AGENTS.md), `app/.agents/skills/` |
| Known framework problems | [LARAVEL_RUST_FINDINGS.md](LARAVEL_RUST_FINDINGS.md) |
| What happened recently | [llm-wiki/log.md](llm-wiki/log.md) |

## Hard rules

1. **Docker only.** Do not install or assume Rust, Node or Postgres on the host.
2. **Secrets.** Never commit credentials. Provider keys never go to the frontend, logs, fixtures or Inertia props.
3. **No paid calls.** Tests and CI never call a paid provider. Use the mock OpenAI-compatible server. Anything that sends real requests needs the user's explicit go-ahead.
4. **Engine independence.** `crates/engine` has no dependency on Laravel for Rust.
5. **Provenance.** Every metric is tagged measured, provider-reported or estimated, from the engine through the database to the UI.
6. **Framework problems.** Verify behavior against the framework's docs and source before picking a dependency or pattern. When the framework is wrong or missing something: stop, write it up in `LARAVEL_RUST_FINDINGS.md`, and tell the maintainer. Do not silently work around it, and do not open upstream issues or pull requests yourself.
7. **Scope.** v1 has two roles (admin, member) and no teams. Don't add enterprise auth.
8. **Ownership.** Every query for user data filters by `user_id`. Another user's record answers 404, and each resource has a test that proves it.
9. **Dashboard SQL** lives in `app/src/services/metrics.rs` only, so storage can change later without touching handlers.

## Commands

| Task | Command |
|---|---|
| Any command in the dev container | `scripts/dev.sh <command>` |
| All CI checks | `scripts/check.sh` |
| Run the stack | `docker compose up --build` |
| Run it with the fake provider | `docker compose --profile demo up -d --build` (endpoint base URL `http://mock:9900/v1`) |
| One test file | `scripts/dev.sh cargo test -p inferencewatch --test probes` |

## Working agreement

- Small, phase-wise commits using Conventional Commits.
- Tests with every behavior change.
- Keep docs in step with the code in the same commit.
- Maintain the wiki:
  - one row per action in [llm-wiki/log.md](llm-wiki/log.md);
  - one page per working session in `llm-wiki/sessions/YYYY-MM-DD-<topic>.md` (goal, steps, open items);
  - keep [llm-wiki/index.md](llm-wiki/index.md) current.
- Prefer tables and Mermaid diagrams to long prose in docs.
- Scripts a person must run go in `run/` (git-ignored) or, if reusable, `scripts/`.
