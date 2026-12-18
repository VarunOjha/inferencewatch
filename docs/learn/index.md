---
title: Inference metrics explained
nav_order: 2
has_children: true
description: Plain-language guides to LLM serving metrics - TTFT, TPOT, inter-token latency, tokens per second.
---

# Inference metrics explained

Short guides to the numbers that describe how an LLM is served. Each one says what the metric is,
how it is calculated, what moves it, and how to measure it on your own server.

| Metric | Answers |
|---|---|
| [Time to first token (TTFT)](ttft.md) | How long until the model starts responding? |
| [Time to first answer token](time-to-first-answer-token.md) | How long until a reasoning model starts its visible answer? |
| [Time per output token (TPOT)](tpot.md) | How fast does text arrive once it starts? |
| [Tokens per second](tokens-per-second.md) | What is the generation speed, per request and for the whole server? |
| [Inter-token latency](inter-token-latency.md) | Is the stream smooth or does it stutter? |
