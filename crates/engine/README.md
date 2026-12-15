# inferencewatch-engine

The measurement engine of [InferenceWatch](../../README.md): it streams one chat completion from any
OpenAI-compatible endpoint, timestamps it on the client side, and derives the metrics defined in
[docs/metrics.md](../../docs/metrics.md). It also estimates cost and runs closed-loop benchmarks.

It has no web framework dependency. The web app's worker and the [`iw` CLI](../cli) are both thin
wrappers around it.

| Module | What |
|---|---|
| `Endpoint`, `ChatRequest` | What to call and what to send. The provider seam: OpenRouter, vLLM, Ollama and others differ only in base URL, optional key and headers |
| `OpenAiCompatible` (`Provider` trait) | Streaming client for `POST {base_url}/chat/completions` with `stream: true` and `stream_options.include_usage: true` |
| `RequestResult` | Outcome, raw timings and derived metrics of one request; serializes to JSON |
| `cost` | `Pricing::estimate` for a result, `forecast` for a planned run |
| `load` | `run_load`: stages of (concurrency, requests), abort, spend cap, duration cap, progress events |
| `mock` (feature `mock`) | In-process mock provider for tests |

## Usage

```rust
use std::sync::Arc;
use inferencewatch_engine::{
    ApiKey, CancellationToken, ChatRequest, Endpoint, LoadEvent, LoadPlan, OpenAiCompatible,
    Pricing, Provider, Stage, run_load,
};

// OpenRouter with a key from the environment. For a local server:
// Endpoint::new("http://localhost:8000/v1"), Endpoint::vllm() or Endpoint::ollama().
let endpoint = Endpoint::openrouter().with_api_key(ApiKey::from_env("OPENROUTER_API_KEY")?);
let client = Arc::new(OpenAiCompatible::new(endpoint)?);
let request = ChatRequest::prompt("openai/gpt-4o-mini", "Say hi.").with_max_tokens(32);

// One probe.
let result = client.chat(&request).await;
if let Some(ttft) = result.metrics.ttft_ms {
    println!("TTFT {:.0} ms [{}]", ttft.value, ttft.provenance.tag());
}
let pricing = Pricing::new(0.15, 0.60); // USD per million input / output tokens
println!("cost ${:.6} [E]", pricing.estimate(&result).usd);

// A benchmark: 20 requests at each of 1, 4 and 8 virtual users, capped at $0.05.
let stages = [1, 4, 8].map(|concurrency| Stage { concurrency, requests: 20 }).to_vec();
let plan = LoadPlan::new(request, stages).with_pricing(pricing).with_max_cost_usd(0.05);
let cancel = CancellationToken::new(); // cancel.cancel() aborts the run
let report = run_load(client, &plan, cancel, |event| {
    if let LoadEvent::StageFinished(stage) = event {
        println!("stage {}: {} done, {} errors", stage.stage, stage.count, stage.errors);
    }
})
.await?;
println!("{}", serde_json::to_string_pretty(&report)?);
```

The same from the command line:

```sh
iw probe --model openai/gpt-4o-mini --api-key-env OPENROUTER_API_KEY
iw bench --base-url http://localhost:8000/v1 --model my-model --concurrency 1,4,8 --requests 20 --json
```

## Metrics and provenance

Every value carries a `Provenance`: **M** measured by the engine, **R** reported by the provider,
**E** estimated. Durations are milliseconds, measured from `t_send`.

| Field | Definition | Tag |
|---|---|---|
| `timings.headers_ms` | `t_headers − t_send` | M |
| `timings.first_token_ms`, `metrics.ttft_ms` | `t_first − t_send`; `t_first` is the first chunk with a non-empty `delta.content` | M |
| `timings.chunks_ms` | Arrival of every content chunk | M |
| `timings.end_ms`, `metrics.e2e_ms` | `t_end − t_send`; on failure `end_ms` is when the failure was detected and `e2e_ms` is absent | M |
| `metrics.inter_token` | Gaps `t_i − t_(i−1)`: raw list, p50, p95, max | M |
| `metrics.output_tokens` | `usage.completion_tokens` when the provider sends usage, otherwise the number of content chunks | R, otherwise E |
| `metrics.prompt_tokens`, `usage` | `usage.prompt_tokens`, `usage.completion_tokens` | R |
| `metrics.tpot_ms` | `(t_end − t_first) / (output_tokens − 1)` | M with provider token counts, E with chunk counts |
| `metrics.tokens_per_second` | `output_tokens / (t_end − t_first)` | M / E as for TPOT |
| `model`, `upstream_provider`, `finish_reason` | From the response (`provider` is sent by OpenRouter) | R |
| `http_status`, `outcome` | Status line; success or failure class | M |
| `CostEstimate`, `Forecast` | Usage × price; requests × expected tokens × price | E |
| `StageSummary` percentiles | p50 / p95 / p99 of TTFT and end-to-end latency (nearest rank) | M |
| `StageSummary.tokens_per_second` | Output tokens of successful requests / stage wall-clock time | M with provider counts, otherwise E |

Failure classes: `timeout`, `connect`, `http_4xx`, `rate_limited` (429, with `retry_after_secs`),
`http_5xx`, `stream` (dropped connection, error event, or end without `[DONE]`). A failed result keeps
every timing captured before the failure.

Things to know:

- `t_send` is taken just before the request is handed to the HTTP client. The first request on a new
  connection therefore includes DNS, TCP and TLS setup; later requests reuse the pooled connection.
- One timestamp is taken per network read. Chunks that arrive in the same read share it.
- A chunk can carry more than one token, so chunk counts are estimates.
- Provider `completion_tokens` can include tokens that were not streamed as content (reasoning
  tokens); TPOT then looks lower than the visible stream.
- Without usage, cost uses `ceil(prompt characters / 4)` prompt tokens and one output token per chunk.
- The spend cap reserves the worst case (`max_tokens`) for every request in flight, so set `max_tokens`.
  Requests cancelled in flight by a stop are not counted and their cost is unknown.

## Secrets

`ApiKey` prints `[REDACTED]` in `Debug` and `Display`, is not serializable, and is zeroed on drop.
`Endpoint`'s `Debug` hides header values. Error messages are scrubbed of the key before they are stored.

## Tests

Everything runs in the dev container against the in-process mock provider; nothing leaves localhost.

```sh
scripts/dev.sh cargo test -p inferencewatch-engine -p inferencewatch-cli
scripts/dev.sh cargo clippy -p inferencewatch-engine -p inferencewatch-cli --all-targets -- -D warnings
```

Other crates can use the mock in their own tests:

```toml
[dev-dependencies]
inferencewatch-engine = { path = "../engine", features = ["mock"] }
```
