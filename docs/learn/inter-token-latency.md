---
title: Inter-token latency
parent: Inference metrics explained
nav_order: 5
description: Inter-token latency (ITL) is the gap between consecutive streamed tokens; its tail shows stutter that averages hide.
---

# Inter-token latency

**Inter-token latency is the gap between one streamed chunk and the next.**
Where [TPOT](tpot.md) is a single average per request, inter-token latency is the whole distribution.

```
gap_i = t_i − t_(i−1)
```

## Why look at it

Two streams can have the same TPOT and feel very different:

| Stream | TPOT | p95 gap | Feels |
|---|---|---|---|
| Steady | 20 ms | 25 ms | Smooth |
| Bursty | 20 ms | 400 ms | Freezes, then dumps text |

A high p95 or maximum gap points to batching effects, a busy GPU, garbage-collection pauses in a proxy,
or a network hop that buffers the stream.

## Caveat

Servers and proxies often send several tokens in one chunk, so gaps are between chunks, not strictly tokens.

[InferenceWatch](https://github.com/VarunOjha/inferencewatch) records every gap and reports p50, p95 and the maximum.
