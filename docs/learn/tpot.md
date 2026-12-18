---
title: Time per output token (TPOT)
parent: Inference metrics explained
nav_order: 3
description: What time per output token (TPOT) is, the formula, and how it relates to tokens per second.
---

# Time per output token (TPOT)

**TPOT is the average time between output tokens after the first one.**
It describes how fast text flows once generation has started.

```
TPOT = (t_end − t_first_token) / (output_tokens − 1)
```

The first token is excluded because its delay is [TTFT](ttft.md).

| TPOT | Tokens per second | Feels like |
|---|---|---|
| 100 ms | 10 | Slower than reading speed |
| 33 ms | 30 | Comfortable to read along |
| 10 ms | 100 | Faster than anyone reads |

## What moves it

- Model size and quantisation.
- Hardware and how many requests share a batch: per-request TPOT gets worse as concurrency rises, while total throughput improves.
- Output length barely affects TPOT, but it multiplies into total latency: `end-to-end ≈ TTFT + TPOT × (output_tokens − 1)`.

## Accuracy

A stream chunk can hold more than one token. TPOT is exact when the server reports token usage,
and an estimate when tokens have to be counted from chunks. InferenceWatch labels which one you are looking at.

```sh
iw probe --base-url http://localhost:8000/v1 --model my-model
```
