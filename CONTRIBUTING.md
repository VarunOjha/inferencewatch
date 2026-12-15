# Contributing to InferenceWatch

Thanks for helping. This project is early, so the most useful contributions
right now are small, focused pull requests that follow the [roadmap](docs/roadmap.md).

## Ground rules

- **Docker only.** Nothing should require Rust, Node or Postgres on the host. If a task needs a tool, add it to the dev image.
- **One change per pull request**, with tests. Say how you tested it.
- **Never commit secrets.** Provider keys must never reach the frontend, logs or test fixtures.
- **Label metric provenance.** Any number shown to a user is measured, provider-reported or estimated, and the UI must say which ([docs/metrics.md](docs/metrics.md)).
- **Keep the engine independent.** `crates/engine` must not depend on Laravel for Rust.
- **Don't hide framework bugs.** If Laravel for Rust misbehaves, record it in [LARAVEL_RUST_FINDINGS.md](LARAVEL_RUST_FINDINGS.md) before working around it.

## Workflow

1. Open or pick an issue and say you are taking it.
2. Branch from `main` (`feat/…`, `fix/…`, `docs/…`).
3. Use [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `docs:`, `test:`, `chore:`).
4. Update docs that your change makes stale, and add a line to `CHANGELOG.md` under *Unreleased*.
5. Open a pull request using the template.

## Using coding agents

Agent-written contributions are welcome under the same bar as any other.
Agents must follow [AGENTS.md](AGENTS.md) and keep [`llm-wiki/`](llm-wiki/index.md) current.
The human opening the pull request is responsible for its content.

## Where things are

| Path | What |
|---|---|
| `docs/` | Architecture, decisions, metrics, design tokens, roadmap |
| `llm-wiki/` | Working log and session notes kept by agents and maintainers |
| `LARAVEL_RUST_FINDINGS.md` | Framework issues, evidence, workarounds, upstream status |
| `run/` | Your own local helper scripts (git-ignored) |

## Conduct and security

Be kind: see the [Code of Conduct](CODE_OF_CONDUCT.md).
Report vulnerabilities privately: see [SECURITY.md](SECURITY.md).
