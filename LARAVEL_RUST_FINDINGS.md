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
| F-001 | Bundled Reverb WebSocket server is documented as local-development only | Limitation | S2 | none found | Open, to evaluate in M1 |

## F-001 · Bundled Reverb server is documented as local-development only

| | |
|---|---|
| Found | 2026-12-14, planning (docs review, not yet run) |
| Affects | Live updates (decision 8), every self-hosted install |
| Kind | Framework limitation, possibly documentation only |

**Evidence.** `docs/websockets.md`: "This server is for local development. When you deploy to production, switch your credentials to managed Reverb on Laravel Cloud." The server is behind the optional `reverb` Cargo feature and started with `reverb:start`.

**Why it matters.** InferenceWatch is self-hosted and cannot depend on a managed service, so it would run `reverb:start` in a container in production.

**To verify in M1.** Stability under long-lived connections, reconnect behavior, limits, TLS and origin settings, memory use, and whether "local development" reflects real limits or just positioning.

**Workaround.** All live pages also work on polling (Inertia partial reloads). Broadcasting is an enhancement, not a dependency.

**Possible upstream contribution.** Depending on M1 results: documentation for self-hosted production use, or hardening fixes. Complexity unknown until tested.
