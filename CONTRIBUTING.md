# Contributing to InferenceWatch

Thanks for helping. Bug reports, fixes, docs and features are all welcome,
from people and from coding agents.

## How a change gets merged

```mermaid
flowchart LR
  I[Issue or idea] --> F[Fork and branch]
  F --> P[Pull request]
  P --> C{CI passes?}
  C -- no --> F
  C -- yes --> R{Maintainer review}
  R -- changes requested --> F
  R -- approved --> M[Squash-merged by the maintainer]
```

| Rule | Detail |
|---|---|
| Nobody pushes to `main` | Every change arrives as a pull request |
| CI must be green | Three jobs: **Rust**, **Frontend**, **Docker image** |
| A human reviews every PR | The maintainer ([@VarunOjha](https://github.com/VarunOjha)) approves and merges; nothing merges automatically |
| First-time contributors | GitHub holds CI on your first PR until the maintainer approves the run |

## Before you start

- **Small fix or docs:** just open the pull request.
- **Feature or behavior change:** open an issue first and wait for a yes. The [roadmap](docs/roadmap.md) lists what is wanted and what is out of scope (prices and cost, answer quality).
- **Security problem:** do not open an issue or PR. See [SECURITY.md](SECURITY.md).

## Set up

You need Docker with Compose and nothing else.

```bash
git clone https://github.com/<you>/inferencewatch.git
cd inferencewatch
scripts/check.sh            # builds the dev image and runs everything CI runs
```

| Task | Command |
|---|---|
| Any command in the dev container | `scripts/dev.sh <command>` |
| All checks, same as CI | `scripts/check.sh` |
| One test file | `scripts/dev.sh cargo test -p inferencewatch --test probes` |
| Fix formatting | `scripts/dev.sh cargo fmt --all` |
| Run the app | `cp .env.example .env`, set the admin, `docker compose up --build` |

## Making the change

1. Branch from `main`: `feat/…`, `fix/…` or `docs/…`.
2. One change per pull request. Add or update tests for any behavior change.
3. Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `docs:`, `test:`, `chore:`).
4. Update docs your change makes stale, and add a line to `CHANGELOG.md` under *Unreleased*.
5. Run `scripts/check.sh` until it prints `✓ all checks passed`.
6. Open the pull request and fill in the template: what, why, how you tested it.

## Ground rules

| Rule | Why |
|---|---|
| **Docker only** | Nothing may require Rust, Node or Postgres on the host. Need a tool? Add it to the dev image. |
| **No secrets** | Never commit credentials. Provider keys must never reach the frontend, logs or test fixtures. |
| **No real provider calls in tests** | Tests use the in-process fake server in `crates/engine` (feature `mock`). CI has no keys. |
| **Label provenance** | Every number shown is measured, provider-reported or estimated, and the UI says which ([docs/metrics.md](docs/metrics.md)). |
| **Engine stays independent** | `crates/engine` must not depend on Laravel for Rust. |
| **Users only see their own data** | Every query filters by owner; another user's record answers 404, with a test. |
| **Don't hide framework bugs** | If Laravel for Rust misbehaves, record it in [LARAVEL_RUST_FINDINGS.md](LARAVEL_RUST_FINDINGS.md) before working around it. |

## What the reviewer looks for

- The change does one thing and the description says how it was tested.
- Tests cover the new behavior, including the failure case.
- No new dependency without a reason given in the PR.
- UI changes work in both themes; include a screenshot.
- Database changes come as a new migration, never an edit to an old one.

## Using coding agents

Agent-written contributions are held to the same bar. Agents must follow
[AGENTS.md](AGENTS.md) and keep [`llm-wiki/`](llm-wiki/index.md) current.
The person who opens the pull request is responsible for its content and
should have read and run it.

## Where things are

| Path | What |
|---|---|
| `app/` | The web application (Laravel for Rust + React) |
| `crates/engine` | Measurement engine: streaming client, timings, load generator |
| `crates/cli` | The `iw` command line |
| `docs/` | Architecture, decisions, metric definitions, design tokens, roadmap |
| `llm-wiki/` | Working log and session notes kept by agents and maintainers |
| `run/` | Your own local helper scripts (git-ignored) |

## License and conduct

By contributing you agree that your work is released under the [MIT license](LICENSE).
Be kind: see the [Code of Conduct](CODE_OF_CONDUCT.md).
