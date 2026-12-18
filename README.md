# InferenceWatch

[![CI](https://github.com/VarunOjha/inferencewatch/actions/workflows/ci.yml/badge.svg)](https://github.com/VarunOjha/inferencewatch/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Open-source, self-hosted observability and benchmarking for LLM inference.
Think Uptime Kuma + Grafana + JMeter, built for one job: telling you how fast
and how reliably your models are *served*.

It is made for the model servers you run yourself: vLLM, Ollama, anything that
speaks the OpenAI chat API. It does not judge how good the answers are, and it
does not track prices or cost.

![Overview](docs/images/overview.png)

> **Status: alpha (v0.1.0).** Every feature below works and is covered by tests.
> Real-world testing so far is against OpenRouter only; vLLM and Ollama runs are
> next on the [roadmap](docs/roadmap.md). Expect rough edges and breaking changes before 1.0.

## Contents

- [What it measures](#what-it-measures)
- [Features](#features)
- [Screenshots](#screenshots)
- [How it compares](#how-it-compares)
- [Quick start](#quick-start)
- [Add your first endpoint](#add-your-first-endpoint)
- [Configuration](#configuration)
- [The `iw` command line](#the-iw-command-line)
- [Architecture](#architecture)
- [Development](#development)
- [Contributing](#contributing)

## What it measures

| Metric | Source |
|---|---|
| Time to first token (TTFT), counting reasoning tokens | Measured |
| Time to first answer token (when the visible answer begins) | Measured |
| Time per output token (TPOT), inter-token latency, tokens per second | Measured |
| End-to-end latency, p50 / p95 / p99 | Measured |
| Availability, error rate, rate limiting (429) | Measured |
| Token usage | Provider-reported |
| Token counts when the server reports no usage | Estimated |

Every number in the UI is tagged **M** (measured), **R** (provider-reported)
or **E** (estimated). Exact definitions: [docs/metrics.md](docs/metrics.md). Plain-language guides: [inference metrics explained](https://varunojha.github.io/inferencewatch/learn/).

## Features

- **Endpoints:** any OpenAI-compatible base URL. You type the base URL and the model name; nothing is looked up. API keys are optional, encrypted at rest and never sent back to the browser.
- **Continuous probes:** small synthetic requests on a schedule you set per endpoint, with heartbeat bars, dashboards and endpoint status.
- **Benchmarks:** concurrency sweeps you confirm before they start, with live progress, abort, history, a baseline for regression checks, and CSV or JSON export.
- **Safeguards against load:** pause switches for a user or the whole instance, one benchmark at a time, limits on concurrency, stages and duration. They are enforced in the worker before a request is sent.
- **Incidents and alerts:** downtime, rate limiting and TTFT regressions open incidents and can call a webhook.
- **Compare and analytics:** endpoints side by side, latency trends, an hour-of-day heatmap.
- **Users:** one admin from environment variables, everyone else by single-use invite link; two roles.
- **Read-only API:** `/api/v1` with bearer tokens, described by [`/openapi.yaml`](app/public/openapi.yaml).
- **Dark and light themes.**

## Screenshots

Real measurements of hosted models reached through OpenRouter.

| Endpoint detail | Compare |
|---|---|
| ![Endpoint detail](docs/images/endpoint.png) | ![Compare](docs/images/compare.png) |

| Light theme |
|---|
| ![Overview in the light theme](docs/images/overview-light.png) |

## How it compares

InferenceWatch watches the *serving* layer continuously and keeps the history. Other tools cover neighbouring jobs:

| Tool | What it is for | Where InferenceWatch differs |
|---|---|---|
| Uptime Kuma, Gatus | Is the URL up? | Streams a real completion and times every token: TTFT, TPOT, tokens per second |
| Grafana + Prometheus | Dashboards over metrics your server exports | Measures from the client side, so it works the same for any OpenAI-compatible server and includes the network path |
| k6, JMeter, Locust | General HTTP load testing | Understands token streams out of the box; keeps benchmark history and a baseline |
| GenAI-Perf, GuideLLM, LLMPerf | One-off LLM benchmark runs from the command line | Adds scheduled probes, dashboards, incidents and alerts around the same kind of measurement |
| Langfuse, Helicone, Phoenix | Tracing your application's prompts, answers and spend | Does not sit in your request path or see your traffic; it sends its own synthetic requests |

They combine well: export metrics to Grafana for capacity, trace your app with Langfuse, and let InferenceWatch tell you when serving gets slow.

## Quick start

You need Docker with Compose. Nothing else.

```bash
git clone https://github.com/VarunOjha/inferencewatch.git
cd inferencewatch
cp .env.example .env        # set IW_ADMIN_EMAIL and IW_ADMIN_PASSWORD (12+ characters)
docker compose up -d
```

Then open <http://localhost:8000> and sign in with the admin email and password from `.env`.
This pulls the published image (`ghcr.io/varunojha/inferencewatch`, linux/amd64). To build from source instead, run `docker compose up -d --build`; the first build compiles the Rust workspace and takes several minutes.

| Service | Role | Port |
|---|---|---|
| `app` | Web UI and API, health check at `/up` | 8000 |
| `worker` | Runs queued probe and benchmark jobs | |
| `scheduler` | Enqueues scheduled work | |
| `reverb` | WebSocket server (reserved for live updates) | 8080 |
| `postgres` | Database (volume `pgdata`) | |
| `init` | Runs once per start: creates instance secrets, migrates, ensures the admin exists | |

## Add your first endpoint

1. **Endpoints → Add endpoint.**
2. Choose **OpenAI-compatible**, then enter the base URL and the model name exactly as your server expects it.

   | Server | Base URL (from inside the containers) |
   |---|---|
   | vLLM on the Docker host | `http://host.docker.internal:8000/v1` |
   | Ollama on the Docker host | `http://host.docker.internal:11434/v1` |
   | OpenRouter | choose provider **OpenRouter** and add a key under **Settings → Credentials** |

   The server must listen on an address the containers can reach, not only `127.0.0.1` (for Ollama, set `OLLAMA_HOST=0.0.0.0`).
3. Set how often to probe, then save. The first probe runs within a minute; **Probe now** runs one immediately.

Probes and benchmarks send real requests. If the endpoint is a paid provider, they cost money there; InferenceWatch sets no spending limit.

## Configuration

Everything is set in `.env` ([.env.example](.env.example) lists all of it).

| Variable | Meaning | Default |
|---|---|---|
| `APP_URL` | The address you type in the browser. Other host names get a 400. | `http://localhost:8000` |
| `IW_ADMIN_EMAIL`, `IW_ADMIN_PASSWORD` | First admin, created on first boot only | none, required |
| `IW_SIGNUP_MODE` | `invite`, `approval` or `open` | `invite` |
| `IW_VERSION` | Image version to run | `latest` |
| `IW_PORT`, `IW_WS_PORT` | Host ports | `8000`, `8080` |
| `POSTGRES_USER`, `POSTGRES_PASSWORD`, `POSTGRES_DB` | Database credentials | `inferencewatch` |

Invite people from **Settings → Users and invites**. Lost the admin password?

```bash
docker compose exec app inferencewatch admin:reset-password <email>
```

## The `iw` command line

The measurement engine also ships as a standalone CLI inside the image:

```bash
docker compose exec app iw probe --base-url http://host.docker.internal:8000/v1 --model my-model
docker compose exec app iw bench --base-url http://host.docker.internal:8000/v1 --model my-model \
  --concurrency 1,4,8 --requests 20
```

## Architecture

![Architecture](docs/architecture/inferencewatch.svg)

| Part | Choice |
|---|---|
| Backend | [Laravel for Rust](https://github.com/laravel/rust-framework) (beta, branch `0.x`) |
| Frontend | React + TypeScript through Inertia |
| Measurement engine | Async Rust crate with no framework dependency; also a CLI |
| Database | PostgreSQL (stock image) |
| Runtime | Docker Compose; no local toolchains needed |

More in [docs/architecture.md](docs/architecture.md) and [docs/decisions.md](docs/decisions.md).

## Development

Everything runs in containers; you do not need Rust or Node installed.

```bash
scripts/dev.sh cargo test --workspace   # any command, inside the dev container
scripts/check.sh                        # format, lint, tests, frontend checks (same as CI)
```

Tests never call a real provider; they use an in-process fake server.

## Contributing

Pull requests are welcome, from people and from coding agents. CI checks every
pull request and a maintainer reviews it before it is merged.
Start with [CONTRIBUTING.md](CONTRIBUTING.md); agents should also read [AGENTS.md](AGENTS.md).
Security problems go through a private report: [SECURITY.md](SECURITY.md).

Framework problems we run into are tracked in [LARAVEL_RUST_FINDINGS.md](LARAVEL_RUST_FINDINGS.md).

## License

[MIT](LICENSE)

`app/` started from the [Laravel for Rust application skeleton](https://github.com/laravel/rust) (MIT); its license is kept in [app/SKELETON-LICENSE.md](app/SKELETON-LICENSE.md).
