# Laravel for Rust findings

Problems, limits and gaps met while building InferenceWatch on
[`laravel/rust-framework`](https://github.com/laravel/rust-framework) (branch `0.x`).
Nothing here is submitted upstream without the maintainer's approval.

## How to add a finding

1. Stop work on the affected feature.
2. Reproduce it in the smallest possible case and paste the evidence.
3. Decide: framework limitation, framework bug, documentation gap, or our own defect (if ours, it does not belong here).
4. Check for an existing upstream pull request (upstream has issues and discussions turned off, so contributions are pull-request only).
5. Add a row and a section below, then tell the maintainer.

Severity: **S1** blocks a milestone · **S2** needs a workaround · **S3** friction or docs.

## Summary

| ID | Title | Kind | Severity | Upstream | Status |
|---|---|---|---|---|---|
| F-001 | Bundled Reverb WebSocket server is documented as local-development only | Limitation | S3 | #1193 closed | **Not submitting** (stated policy). Accepted for single-node installs; recheck under load in M7 |
| F-002 | `key:generate --show` fails when the Reverb connection has no credentials | Bug, confirmed in source | S3 | no PR; #586 closed | **Not submitting**; keep the workaround |
| F-003 | Startup lines ignore `LOG_FORMAT=json` | Design choice | S3 | no PR | **Not submitting** (feature request) |
| F-004 | Echo reads Reverb settings from build-time `VITE_*` variables | Limitation to verify | S2 | no PR | **Not submitting**; solve in the app. Not yet tested: v1 uses polling instead (decision 12) |

## F-001 · Bundled Reverb server is documented as local-development only

| | |
|---|---|
| Found | 2026-12-14, planning (docs review); checked in M1 |
| Affects | Live updates (decision 8), every self-hosted install |
| Kind | Framework limitation, possibly documentation only |

**Evidence.** `docs/websockets.md`: "This server is for local development. When you deploy to production, switch your credentials to managed Reverb on Laravel Cloud." The server is behind the optional `reverb` Cargo feature and started with `reverb:start`.

**Why it matters.** InferenceWatch is self-hosted and cannot depend on a managed service, so it would run `reverb:start` in a container in production.

**M1 result (2026-12-15, laravel-rust 0.3.0).** The docs give the actual limits: "It runs in a single process, keeps all connections and channel state in memory, and does not scale across multiple servers." That fits a single-node self-hosted install. `reverb:start` ran in its own container at about 19 MB of memory; a Pusher-protocol client connected and subscribed to a public channel from the host. Not yet tested: long-lived connections, reconnects, many subscribers, TLS behind a proxy.

**Workaround.** None needed on one node. All live pages must still work on polling.

**Possible upstream contribution.** A short "self-hosting on a single server" section in `docs/websockets.md`. Small.

**Upstream triage (2026-12-15).** Not submitting. Local-development-only is stated policy (`docs/websockets.md` lines 26 and 248; production means managed Reverb on Laravel Cloud). PR #1193 (scale Reverb across servers through Redis) was closed with the maintainer saying he will look into it himself, so a self-hosting docs section is unlikely to be accepted.

## F-002 · `key:generate --show` fails when the Reverb connection has no credentials

| | |
|---|---|
| Found | 2026-12-15, M1, first `docker compose up` |
| Version | laravel-rust 0.3.0 |
| Kind | Framework bug candidate (could be judged intended) |

**Reproduce.** In an environment with `BROADCAST_CONNECTION=reverb` and no `REVERB_APP_KEY` / `REVERB_APP_SECRET`, and no `APP_KEY`:

```
$ app key:generate --show
the application's broadcasting is invalid: Reverb requires an application key and secret
$ echo $?
1
```

Nothing is written to stdout.

**Why it matters.** `key:generate` is the command that bootstraps a new environment, but it boots the whole application first, so an unrelated incomplete setting blocks it. A first-boot script that generates all secrets in order cannot start with the app key.

**Workaround in this repo.** `docker/entrypoint.sh` runs it as `BROADCAST_CONNECTION=log app key:generate --show` and checks the output starts with `base64:`.

**Proposed upstream fix.** Let `key:generate` run without validating unrelated subsystems (or validate broadcasting lazily, when it is first used). Estimated small to medium, depending on how console commands share application boot.

**Upstream triage (2026-12-15).** Confirmed by reading the source (not re-run there): application boot validates broadcasting at `src/foundation/mod.rs:1115` (`StartupError::Broadcast`) before any command runs. Decision: **not submitting, keep the workaround.** Reasons: the skeleton ships `BROADCAST_CONNECTION=log`, so only a half-finished config hits this; boot validates every subsystem eagerly, so exempting one command is a design change; and PR #586, a confirmed bug on the same command, was closed as a "narrow edge case". In favour, if this is revisited: the framework already defers an invalid `APP_KEY` so `key:generate` can repair it (`tests/config.rs`, `invalid_keys_dont_stop_the_application`). Revisit only if a documented setup path leads into it.

## F-003 · Startup lines ignore `LOG_FORMAT=json`

**Evidence (M1).** With `LOG_FORMAT=json`, request errors are JSON lines, but `serve`, `queue:work`, `schedule:work`, `reverb:start` and `migrate` print plain text such as ``Server running at `http://0.0.0.0:8000`. Press Ctrl+C to stop.``

**Why it matters.** A log collector that expects one JSON object per line has to tolerate these lines. Minor.

**Workaround.** None applied. **Possible fix.** Route command banners through the logger when the format is JSON. Small.

**Upstream triage (2026-12-15).** Not submitting. The banners are console status messages (`console.info`, written to stderr, the same stream as the default log channel), separate from logging by design. Changing that is a feature request, and unsolicited features get closed upstream.

## F-004 · Echo reads Reverb settings from build-time `VITE_*` variables

**Evidence (docs and skeleton `.env.example`, not yet run).** The browser gets `VITE_REVERB_APP_KEY`, `VITE_REVERB_HOST`, `VITE_REVERB_PORT` and `VITE_REVERB_SCHEME` at asset build time.

**Why it matters.** InferenceWatch ships a prebuilt image and generates the Reverb key on first boot, so the value does not exist when assets are built.

**Planned approach (after v1).** Pass the public key and address to the page at runtime through Inertia shared props and configure Echo from them. If the framework's Echo helpers cannot be configured at runtime, that becomes a confirmed limitation to raise upstream.

**Upstream triage (2026-12-15).** Not submitting. Build-time `VITE_*` variables are standard Vite behaviour (`docs/broadcasting.md`, skeleton `.env.example`), and the planned runtime configuration is an app-side solution. Still untested here.

## Notes that are not findings

Small surprises met while building M2 to M9. Each was resolved by reading the docs or the compiler message, and none looks like a framework defect.

| Area | Note |
|---|---|
| Inertia | `inertia.flash(..).back()` returns `HttpResponse`; there is no `.redirect(..)` on it, so flash with `inertia::flash(..)?` and return `redirect!(..)` |
| Schema | `foreign_id(..).constrained()` takes no table name; use `.references("users")` for a differently named column |
| Time | `laravel::now()` is a `ZonedDateTime`; compare with `Timestamp` columns through `.timestamp()` |
| Validation | An enum used as a form field needs `#[derive(Enum)]`; a `Decimal` column does not accept `&str` in `update!` |
| Scheduling | `.without_overlapping()` on a `call` needs an explicit `.name(..)`; the startup error says so clearly |
| Testing | `client::fake()` returns `client::HttpFake`; `assert_database_missing` takes a JSON object |
| rustfmt | `cargo fmt --all` from a workspace root ignored `app/rustfmt.toml`; the config now lives at the root |
