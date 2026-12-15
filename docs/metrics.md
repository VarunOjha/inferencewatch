# Metric definitions

Every stored and displayed value carries a provenance tag.

| Tag | Meaning |
|---|---|
| **M** measured | Timed or counted by the InferenceWatch engine on the client side of the connection |
| **R** provider-reported | Taken from the provider's response (token usage) |
| **U** entered by you | Typed in by the endpoint's owner (prices) |
| **E** estimated | Computed from M and R values, or forecast before a run |

## Timestamps the engine records per request

`t_send` (request written), `t_headers` (response headers), `t_first` (first content token), `t_i` (each later content chunk), `t_end` (stream closed).

## Metrics

| Metric | Definition | Tag |
|---|---|---|
| Time to first token (TTFT) | `t_first − t_send` | M |
| End-to-end latency | `t_end − t_send` | M |
| Time per output token (TPOT) | `(t_end − t_first) / (output_tokens − 1)` | M when tokens are counted from the stream, otherwise E |
| Inter-token latency | Distribution of `t_i − t_(i−1)` across chunks | M |
| Tokens per second | `output_tokens / (t_end − t_first)` | M / E as for TPOT |
| Availability | Successful probes / total probes in the window | M |
| Error rate | Failed requests / total, by class (timeout, 4xx, 429, 5xx, stream error) | M |
| Token usage | `usage.prompt_tokens`, `usage.completion_tokens` | R |
| Price | Per million tokens, as the endpoint's owner entered it. InferenceWatch does not look prices up | U |
| Cost | Usage × entered price | E |
| Benchmark forecast | Planned requests × expected tokens × price | E |
| p50 / p95 / p99 | Percentiles over the window, from sketches in rollups | Same as the underlying metric |

## Caveats to state in the UI

- Timings include the network path from the worker to the provider. They describe what *this* deployment experiences.
- A stream chunk can carry more than one token. When the provider does not report usage, token counts are estimates and are tagged E.
- Routers such as OpenRouter may pick different upstream providers per request; the upstream is recorded when the response reveals it.
