---
title: Metric definitions
nav_order: 3
description: Exact formulas for TTFT, TPOT, inter-token latency and tokens per second as InferenceWatch measures them.
---

# Metric definitions

Every stored and displayed value carries a provenance tag.

| Tag | Meaning |
|---|---|
| **M** measured | Timed or counted by the InferenceWatch engine on the client side of the connection |
| **R** provider-reported | Taken from the provider's response (token usage) |
| **E** estimated | Derived when a direct value is missing, such as token counts from stream chunks |

## Timestamps the engine records per request

`t_send` (request written), `t_headers` (response headers), `t_first` (first generated token of any kind), `t_answer` (first token of the answer text), `t_i` (each later token chunk), `t_end` (stream closed).

A reasoning ("thinking") model streams its reasoning before its answer, in a separate field (`reasoning`, `reasoning_content` or `thinking`, depending on the server). Those chunks are generated tokens and count as such: `t_first` is the first of them. For a model that does not reason, `t_answer` equals `t_first`.

## Metrics

| Metric | Definition | Tag |
|---|---|---|
| Time to first token (TTFT) | `t_first − t_send`. The server started generating, reasoning included | M |
| Time to first answer token | `t_answer − t_send`. Blank when the response ended before any answer text, for example when `max_tokens` was used up by reasoning | M |
| End-to-end latency | `t_end − t_send` | M |
| Time per output token (TPOT) | `(t_end − t_first) / (output_tokens − 1)` | M when tokens are counted from the stream, otherwise E |
| Inter-token latency | Distribution of `t_i − t_(i−1)` across chunks | M |
| Tokens per second | `output_tokens / (t_end − t_first)` | M / E as for TPOT |
| Availability | Successful probes / total probes in the window | M |
| Error rate | Failed requests / total, by class (timeout, 4xx, 429, 5xx, stream error) | M |
| Token usage | `usage.prompt_tokens`, `usage.completion_tokens` | R |
| p50 / p95 / p99 | Percentiles over the window, computed from the raw samples | Same as the underlying metric |

## Caveats to state in the UI

- For reasoning models, TPOT, inter-token latency and tokens per second cover reasoning and answer tokens together.
- Timings include the network path from the worker to the provider. They describe what *this* deployment experiences.
- A stream chunk can carry more than one token. When the provider does not report usage, token counts are estimates and are tagged E.
- Routers such as OpenRouter may pick different upstream providers per request; the upstream is recorded when the response reveals it.

## Not measured

Prices and cost. InferenceWatch is built for model servers you run yourself, where there is no per-token price (decision 14).
