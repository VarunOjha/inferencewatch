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
| `reverb` | `reverb:start` | WebSocket server for live updates (see finding F-001) |
| `init` | `init` (entrypoint) | Runs once per start: writes `APP_KEY` and Reverb credentials to the `data` volume on first boot, then `migrate --force` |
| `postgres` | stock image | App data, sessions, cache, queue, samples and rollups |

```mermaid
flowchart LR
  B[Browser: React + Inertia] -->|HTTPS| A[app]
  B <-->|WebSocket| R[reverb]
  A -->|publish events| R
  A --> P[(PostgreSQL)]
  S[scheduler] -->|enqueue jobs| P
  W[worker] -->|claim jobs, write samples| P
  W -->|publish progress| R
  W --> E[engine crate]
  E -->|streaming HTTPS| O[OpenRouter and other OpenAI-compatible endpoints]
  W -->|incident webhook| H[Your webhook]
```

## Code layout (target)

| Path | What | Depends on the framework |
|---|---|---|
| `crates/engine` | Streaming client, timing, load generation, cost estimation | No |
| `crates/cli` | `iw` command line wrapper around the engine | No |
| `app/` | Laravel for Rust application: models, handlers, jobs, schedule, policies | Yes |
| `app/resources/js` | React + TypeScript pages and components | No |
| `docker/` | Dockerfile, compose files, mock provider | No |

## Data flow for one probe

1. `scheduler` finds endpoints whose probe is due and whose owner is within budget, and enqueues one job each.
2. `worker` claims the job, decrypts the credential, and calls the engine.
3. The engine opens a streaming request and timestamps: request sent, first byte, first token, every token, last token.
4. The worker stores one raw sample (timings measured, usage provider-reported, cost estimated), updates incident state and budget counters, and publishes an event.
5. Rollup jobs fold raw samples into 1-minute, 1-hour and 1-day tables with percentile sketches; retention jobs drop old raw partitions.

## Storage

| Table group | Notes |
|---|---|
| Users, invites, sessions | Two roles: admin, member |
| Endpoints, credentials, probe policies | Owned by one user; credentials encrypted with the app key |
| `samples` | Raw, partitioned by time, short retention |
| `rollup_1m`, `rollup_1h`, `rollup_1d` | Percentile sketches, long retention |
| Benchmarks, stages, results | Baseline pointer for regression checks |
| Incidents, alert rules, webhook deliveries | |
| Budgets, spend ledger | Checked before every enqueue and during benchmarks |

## Security boundaries

- Provider keys are write-only from the browser's point of view.
- Every query is scoped to the signed-in user; admins see per-user totals only.
- The worker enforces budgets, not the UI.
