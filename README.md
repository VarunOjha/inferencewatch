# InferenceWatch

Open-source, self-hosted observability and benchmarking for LLM inference.
Think Uptime Kuma + Grafana + JMeter, built for one job: telling you how fast,
how reliably and how cheaply your models are *served*. It does not judge how
good the answers are.

> **Status: pre-alpha.** The design is approved and the foundations are in
> place. There is nothing to run yet. See the [roadmap](docs/roadmap.md).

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

Not available yet. The target is:

```bash
cp .env.example .env   # set the admin email and password
docker compose up
```

## Contributing

Contributions are welcome, by people and by coding agents.
Start with [CONTRIBUTING.md](CONTRIBUTING.md); agents should also read [AGENTS.md](AGENTS.md).
Framework problems we run into are tracked in [LARAVEL_RUST_FINDINGS.md](LARAVEL_RUST_FINDINGS.md).

## License

[MIT](LICENSE)
