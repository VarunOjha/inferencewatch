---
title: Time to first answer token
parent: Inference metrics explained
nav_order: 2
description: For reasoning (thinking) models, the time until the visible answer starts, as distinct from time to first token.
---

# Time to first answer token

**For a reasoning ("thinking") model, this is the time from sending the request to the first token of the visible answer.**

Reasoning models stream their thinking first, usually in a separate field
(`reasoning`, `reasoning_content` or `thinking`, depending on the server), then the answer in `content`.

```
TTFT                        = t_first_generated_token − t_request_sent   (thinking counts)
Time to first answer token  = t_first_content_token   − t_request_sent
Thinking time               ≈ the difference between the two
```

| Situation | TTFT | Time to first answer token |
|---|---|---|
| Model does not reason | Same value | Same value |
| Model reasons, then answers | When thinking starts | When the answer starts |
| `max_tokens` used up by thinking | When thinking starts | None: no answer text arrived |

If your dashboards show a healthy TTFT but users complain about waiting, this is the number to look at.

[InferenceWatch](https://github.com/VarunOjha/inferencewatch) records both for every request.
