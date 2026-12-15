# Architecture

Interactive diagram: [architecture/inferencewatch.html](architecture/inferencewatch.html) (open in a browser).
Static copy: [architecture/inferencewatch.svg](architecture/inferencewatch.svg).

## Containers

One image, built from one Cargo workspace, runs in four long-lived roles plus a one-shot `init`. Postgres is the only other service.

| Container | Command | Job |
|---|---|---|
| `app` | `serve` | Inertia pages, auth, JSON API, broadcast auth |
| `worker` | `queue:work` | Runs probe and benchmark jobs through the engine; the only place provider keys are decrypted |
| `scheduler` | `schedule:work` | Enqueues due probes, rollups, retention and budget checks |
| `reverb` | `reverb:start` | WebSocket server, running but not used by pages yet (decision 12, findings F-001 and F-004) |
| `init` | `init` (entrypoint) | Runs once per start: writes `APP_KEY` and Reverb credentials to the `data` volume on first boot, then `migrate --force` |
| `postgres` | stock image | App data, sessions, cache, queue, samples and rollups |

```mermaid
flowchart LR
  B[Browser: React + Inertia] -->|HTTPS| A[app]
  B <-->|WebSocket| R[reverb]
  A --> P[(PostgreSQL)]
  S[scheduler] -->|enqueue jobs| P
  W[worker] -->|claim jobs, write samples| P
  W --> E[engine crate]
  E -->|streaming HTTPS| O[OpenRouter and other OpenAI-compatible endpoints]
  W -->|incident webhook| H[Your webhook]
```

## Code layout

| Path | What | Depends on the framework |
|---|---|---|
| `crates/engine` | Streaming client, timing, failure classes, cost, load generator, mock provider | No |
| `crates/cli` | `iw probe`, `iw bench`, `iw mock` | No |
| `app/src/models` | Users, invites, credentials, endpoints, samples, incidents, benchmarks, API tokens, settings | Yes |
| `app/src/actions` | Probes (safeguards, recording), incidents (rules), benchmarks (runner), users | Yes |
| `app/src/jobs` | `RunProbe`, `RunBenchmark`, `DeliverWebhook` | Yes |
| `app/src/services` | `metrics` (all dashboard SQL), `spend`, `openrouter` (catalog and key check) | Yes |
| `app/src/http` | Handlers by resource, middleware, the API token guard | Yes |
| `app/src/console` | Schedule (`probes:queue-due`, `samples:prune`) and admin commands | Yes |
| `app/resources/js` | React + TypeScript pages, layouts and components | No |
| `app/public/openapi.yaml` | Contract of `/api/v1` | No |
| `docker/` | Dockerfile, dev image, entrypoint | No |

## Data flow for one probe

1. `scheduler` finds endpoints whose probe is due and whose owner is within budget, and enqueues one job each.
2. `worker` claims the job, decrypts the credential, and calls the engine.
3. The engine opens a streaming request and timestamps: request sent, first byte, first token, every token, last token.
4. The worker stores one raw sample (timings measured, usage provider-reported, cost estimated), updates incident state and budget counters, and publishes an event.
5. Pages read percentiles straight from `samples` (decision 11) and refresh by polling (decision 12). A nightly job deletes samples older than the retention setting.

## Storage

| Table | Notes |
|---|---|
| `users`, `invites`, `settings` | Two roles; budgets and pause flag on the user; instance settings as key/value |
| `credentials` | Owned by one user; secret in an encrypted column |
| `endpoints` | Owned by one user; probe policy, prices, status, next probe time |
| `samples` | One row per measured request (probe or benchmark), indexed by endpoint and time |
| `benchmarks` | Plan, progress, per-stage summaries (JSON), baseline flag |
| `incidents` | Opened and resolved by the built-in rules |
| `api_tokens` | SHA-256 hash of each token |
| `sessions`, `cache`, `jobs`, `failed_jobs` | Framework tables (database drivers) |

## Security boundaries

- Provider keys are write-only from the browser's point of view.
- Every query is scoped to the signed-in user; admins see per-user totals only.
- The worker enforces budgets, not the UI.
- The API is read-only, so a leaked token cannot start requests that cost money.
- An OpenAI-compatible endpoint can point at any URL its owner enters, including hosts on the instance's private network. That is the point of supporting local model servers; only give accounts to people you trust with that.
