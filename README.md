# InferenceWatch

Open-source, self-hosted observability and benchmarking for LLM inference.
Think Uptime Kuma + Grafana + JMeter, built for one job: telling you how fast,
how reliably and how cheaply your models are *served*. It does not judge how
good the answers are.

> **Status: pre-alpha.** The stack starts with one command, but the product
> features are still being built. See the [roadmap](docs/roadmap.md).

![Architecture](docs/architecture/inferencewatch.svg)

## What it measures

| Metric | Source |
|---|---|
| Time to first token (TTFT), time per output token (TPOT), inter-token latency | Measured |
| Tokens per second, end-to-end latency, p50 / p95 / p99 | Measured |
| Availability, error rate, rate limiting (429) | Measured |
| Token usage, price per token | Provider-reported |
| Cost per request, benchmark cost forecast | Estimated |

Every number in the UI is tagged **M** (measured), **R** (provider-reported) or
**E** (estimated). Definitions: [docs/metrics.md](docs/metrics.md).

## Planned features (v1)

- **Endpoints:** register OpenRouter models; designed to extend to vLLM, Ollama and any OpenAI-compatible endpoint.
- **Continuous probes:** small synthetic requests on a schedule, with heartbeat bars, incidents and a webhook.
- **Benchmarks:** on-demand concurrency sweeps with a cost estimate, hard spend limits, live progress, history, regression flags and CSV/JSON export.
- **Compare and analytics:** models side by side, long-range trends from rollups.
- **Users:** one admin from environment variables, everyone else by invite link.

## Stack

| Part | Choice |
|---|---|
| Backend | [Laravel for Rust](https://github.com/laravel/rust-framework) (beta, branch `0.x`) |
| Frontend | React + TypeScript through Inertia |
| Measurement engine | Async Rust crate with no framework dependency; also a CLI |
| Database | PostgreSQL (stock image) |
| Runtime | Docker Compose; no local toolchains needed |

More in [docs/architecture.md](docs/architecture.md) and [docs/decisions.md](docs/decisions.md).

## Quick start

You need Docker with Compose. Nothing else.

```bash
git clone https://github.com/VarunOjha/inferencewatch.git
cd inferencewatch
cp .env.example .env        # set IW_ADMIN_EMAIL and IW_ADMIN_PASSWORD (12+ characters)
docker compose up --build
```

Then open <http://localhost:8000>. If you browse to it under another host name or IP, set `APP_URL` in `.env` to that address, otherwise the app answers with a 400. The first build compiles the Rust workspace and takes several minutes.

| Service | Role | Port |
|---|---|---|
| `app` | Web UI and API, health check at `/up` | 8000 |
| `worker` | Runs queued probe and benchmark jobs | |
| `scheduler` | Enqueues scheduled work | |
| `reverb` | WebSocket server for live updates | 8080 |
| `postgres` | Database (volume `pgdata`) | |
| `init` | Runs once per start: creates instance secrets, migrates | |

Sign in with the admin email and password from `.env`. Invite other people from **Settings → Users and invites**. If you lose the admin password, run `docker compose exec app inferencewatch admin:reset-password <email>`.

Accounts, endpoints, continuous probes and budgets work today; benchmarks, comparison and analytics land milestone by milestone.

### Try it without spending anything

```bash
docker compose --profile demo up -d
```

This also starts a fake provider. Add an endpoint with provider **OpenAI-compatible**, base URL `http://mock:9900/v1` and any model name, and probes start flowing within a minute.

## Development

Everything runs in containers:

```bash
scripts/dev.sh cargo test --workspace   # any command, inside the dev container
scripts/check.sh                        # format, lint, tests, frontend checks (same as CI)
```

## Contributing

Contributions are welcome, by people and by coding agents.
Start with [CONTRIBUTING.md](CONTRIBUTING.md); agents should also read [AGENTS.md](AGENTS.md).
Framework problems we run into are tracked in [LARAVEL_RUST_FINDINGS.md](LARAVEL_RUST_FINDINGS.md).

## License

[MIT](LICENSE)

## Third-party

`app/` started from the [Laravel for Rust application skeleton](https://github.com/laravel/rust) (MIT); its license is kept in [app/SKELETON-LICENSE.md](app/SKELETON-LICENSE.md).
