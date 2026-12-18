# iw

Command line for the [InferenceWatch](https://github.com/VarunOjha/inferencewatch) measurement engine.
It streams chat completions from any OpenAI-compatible server (vLLM, Ollama, llama.cpp, OpenRouter)
and reports how they were served.

```sh
cargo install inferencewatch-cli        # installs the `iw` binary

iw probe --base-url http://localhost:8000/v1 --model my-model
iw bench --base-url http://localhost:8000/v1 --model my-model --concurrency 1,4,8 --requests 20
```

| Command | What it does |
|---|---|
| `iw probe` | One streaming request: time to first token, time per output token, tokens per second, end-to-end latency |
| `iw bench` | Closed-loop benchmark, one stage per concurrency level, with p50 / p95 / p99 |

Add `--json` for machine-readable output and `--api-key-env NAME` to read a key from an environment variable.
Every value is tagged **M** (measured), **R** (provider-reported) or **E** (estimated).

For scheduled probes, dashboards and alerts, run the full [InferenceWatch](https://github.com/VarunOjha/inferencewatch) stack.
