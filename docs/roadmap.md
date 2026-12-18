# Roadmap

## Released

| Version | What |
|---|---|
| v0.1.0 | First public version: endpoints, continuous probes, benchmarks, incidents and webhooks, compare and analytics, users and invites, read-only API, `iw` CLI. Tested against OpenRouter. |
| v0.1.1 | Prebuilt image, docs site, crates on crates.io. |
| v0.1.2 | Verified against Ollama; `iw probe` output alignment fix. |

## Next (0.1.x)

| Item | Why |
|---|---|
| Verified run against vLLM | Ollama is verified (0.40.23, `smollm2:135m`: probe, benchmark, web app); vLLM and a reasoning model on a local server are not |
| Health checks for the worker and scheduler containers | Compose cannot tell today whether they are stuck |
| Security review pass | `SECURITY.md` lists what matters most |
| Adjustable alert thresholds | The three incident rules use fixed thresholds |

## Later

- Live updates over WebSocket instead of polling (decision 12, finding F-004).
- Email and chat alert channels.
- Rollup tables and partitioning when sample volume needs them (decision 11).
- Teams and a public status page.
- The split sign-in page with the brand panel from the design board.

## Not planned

- Prices, cost and budgets (decision 14).
- Judging answer quality.

Want to pick something up? See [CONTRIBUTING.md](../CONTRIBUTING.md).
