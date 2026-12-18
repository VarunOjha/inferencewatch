---
title: Time to first token (TTFT)
parent: Inference metrics explained
nav_order: 1
description: What time to first token (TTFT) is, how it is calculated, what makes it slow, and how to measure it on vLLM or Ollama.
---

# Time to first token (TTFT)

**TTFT is the time from sending a request to receiving the first generated token.**
It is what a user feels as "how long before it starts typing".

```
TTFT = t_first_token − t_request_sent
```

## What is inside it

| Part | Grows when |
|---|---|
| Network round trip | Client and server are far apart, or TLS is set up per request |
| Queueing | The server is busy and the request waits for a batch slot |
| Prompt processing (prefill) | The prompt is long; this scales with input tokens |
| First decode step | The model is large or the hardware is slow |

A cold model load (Ollama loading a model into memory, for example) shows up as one very large TTFT.

## Things to watch for

- **Measure with streaming on.** Without streaming there is no first token, only total latency.
- **Reasoning models.** The first generated token is a reasoning token, not answer text.
  A tool that only counts answer text reports a far larger TTFT, or none at all.
  See [time to first answer token](time-to-first-answer-token.md).
- **Use percentiles.** The median hides queueing; p95 and p99 show it.
- **TTFT rises with concurrency** before throughput stops growing. That knee is your practical capacity.

## Measure it

```sh
iw probe --base-url http://localhost:8000/v1 --model my-model
```

[InferenceWatch](https://github.com/VarunOjha/inferencewatch) measures TTFT on a schedule, keeps p50 / p95 / p99 over time,
and opens an incident when the last hour's p95 is more than 25% above the 7-day p95.
