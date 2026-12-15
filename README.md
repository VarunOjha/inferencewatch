# InferenceWatch

Open-source, self-hosted observability and benchmarking for LLM inference.
Think Uptime Kuma + Grafana + JMeter, built for one job: telling you how fast
and how reliably your models are *served*. It is made for the model servers you
run yourself (vLLM, Ollama, anything OpenAI-compatible). It does not judge how
good the answers are, and it does not track prices or cost.

> **Status: alpha (v0.1.0 in progress).** Every v1 feature is implemented and covered by tests,
> but it has only been exercised against the built-in fake provider, not yet against a paid one.
> See the [roadmap](docs/roadmap.md).

![Overview](docs/images/overview.png)

<sub>Screenshots show the built-in fake provider, not real model measurements.</sub>

![Architecture](docs/architecture/inferencewatch.svg)

## What it measures

| Metric | Source |
|---|---|
| Time to first token (TTFT), time per output token (TPOT), inter-token latency | Measured |
| Tokens per second, end-to-end latency, p50 / p95 / p99 | Measured |
| Availability, error rate, rate limiting (429) | Measured |
| Token usage | Provider-reported |
| Token counts when the server reports no usage | Estimated |

Every number in the UI is tagged **M** (measured), **R** (provider-reported)
or **E** (estimated). Definitions: [docs/metrics.md](docs/metrics.md).

## Features

- **Endpoints:** any OpenAI-compatible base URL, such as vLLM or Ollama. You type the base URL and the model name; nothing is looked up. OpenRouter is supported as a quick way to try the tool against hosted models. API keys are encrypted at rest and never sent back to the browser.
- **Continuous probes:** small synthetic requests on a schedule you set per endpoint, with heartbeat bars, live dashboards and endpoint status.
- **Benchmarks:** concurrency sweeps you confirm before they start, with live progress, abort, history, a baseline for regression checks, and CSV or JSON export.
- **Safeguards against load:** pause switches for a user or the whole instance, one benchmark at a time, limits on concurrency, stages and duration. They are enforced in the worker before a request is sent.
- **Incidents and alerts:** downtime, rate limiting and TTFT regressions open incidents and can call a webhook.
- **Compare and analytics:** endpoints side by side, latency trends, an hour-of-day heatmap.
- **Users:** one admin from environment variables, everyone else by single-use invite link; two roles.
- **Read-only API:** `/api/v1` with bearer tokens, described by [`/openapi.yaml`](app/public/openapi.yaml).
- **`iw` CLI:** the measurement engine on its own: `iw probe`, `iw bench`, `iw mock`.

![Benchmark run](docs/images/benchmark.png)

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
| `init` | Runs once per start: creates instance secrets, migrates, ensures the admin exists | |

Sign in with the admin email and password from `.env`. Invite other people from **Settings → Users and invites**. If you lose the admin password, run `docker compose exec app inferencewatch admin:reset-password <email>`.

### Try it without a model server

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
