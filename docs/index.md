---
title: Home
nav_order: 1
description: Open-source, self-hosted monitoring and benchmarking for LLM inference servers such as vLLM and Ollama.
---

# InferenceWatch

Open-source, self-hosted observability and benchmarking for LLM inference.
It tells you how fast and how reliably your models are *served*: time to first token,
time per output token, tokens per second, latency percentiles, availability and rate limiting.

It works with vLLM, Ollama, llama.cpp and anything else that speaks the OpenAI chat API.

![InferenceWatch overview](images/overview.png)

[Get started on GitHub](https://github.com/VarunOjha/inferencewatch#quick-start){: .btn .btn-primary }
[Inference metrics explained](learn/){: .btn }

## What you get

| | |
|---|---|
| Continuous probes | Small synthetic requests on a schedule, with heartbeat bars and status per endpoint |
| Benchmarks | Concurrency sweeps with live progress, history, baselines and CSV / JSON export |
| Incidents | Downtime, rate limiting and TTFT regressions open incidents and can call a webhook |
| Compare | Endpoints side by side |
| `iw` CLI | The same measurements from a terminal |

MIT licensed. Runs with one `docker compose up`.
