---
title: Tokens per second
parent: Inference metrics explained
nav_order: 4
description: Per-request and aggregate tokens per second for LLM inference, how to calculate each and how to benchmark them.
---

# Tokens per second

Two different numbers share this name. Mixing them up is the most common mistake in inference benchmarks.

| | Per-request speed | Aggregate throughput |
|---|---|---|
| Formula | `output_tokens / (t_end − t_first_token)` | `total output tokens / wall-clock time` |
| Describes | What one user experiences | What the server delivers overall |
| As concurrency rises | Goes down | Goes up, then flattens |

Per-request speed is the inverse of [TPOT](tpot.md).

## Benchmarking throughput

Run the same workload at several concurrency levels and look at both numbers per level:

```sh
iw bench --base-url http://localhost:8000/v1 --model my-model --concurrency 1,4,8,16 --requests 20
```

- Throughput that keeps growing means the server has headroom.
- Throughput that flattens while [TTFT](ttft.md) climbs means requests are queueing: you have found capacity.
- Keep the prompt and `max_tokens` fixed between runs, or the numbers are not comparable.

[InferenceWatch](https://github.com/VarunOjha/inferencewatch) stores each run, lets you mark one as the baseline, and flags later runs that are slower.
