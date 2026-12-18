# Roadmap

## Released

| Version | What |
|---|---|
| v0.1.0 | First public version: endpoints, continuous probes, benchmarks, incidents and webhooks, compare and analytics, users and invites, read-only API, `iw` CLI. Tested against OpenRouter; not yet against vLLM or Ollama. |

## Next (0.1.x)

| Item | Why |
|---|---|
| Verified runs against vLLM and Ollama | They are the servers this tool is for; reasoning-field names and usage reporting need checking on each |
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
