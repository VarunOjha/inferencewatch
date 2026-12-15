# Design

The v1 design was approved on 2026-12-14 as a ten-screen board: overview (dark and light), endpoint explorer, model comparison, benchmark workspace, historical analytics, settings, users and invites, sign in, accept invite. This file is the written source of truth for implementing it.

## Principles

- Dense, calm, numeric. Inspired by Linear, Vercel and Grafana; not an admin template.
- Sans for labels and prose, mono for every number, identifier and code value.
- Amber is the single accent. Status is never shown by color alone: always a dot plus a word.
- Every metric shows its provenance tag: `M` solid border, `R` dashed, `E` dotted.
- Cards have an 8 px radius, controls 6 px. Tables are real `<table>` elements.
- Empty, loading and error states are designed, not left to defaults.

## Type

| Use | Font |
|---|---|
| UI text | Inter 400 / 500 / 600, 13 px base |
| Numbers, IDs, code | IBM Plex Mono, tabular figures |
| Brand, hero lines | Space Mono 700 |

## Color tokens

| Token | Terminal (dark, default) | Printout (light) |
|---|---|---|
| `--bg` | `#0d0f0c` | `#f2f0ea` |
| `--bg-canvas` | `#111310` | `#ece9e1` |
| `--surface` | `#151812` | `#fbfaf6` |
| `--surface-raised` | `#1b1f18` | `#ffffff` |
| `--border` | `#262b23` | `#ddd9cd` |
| `--border-strong` | `#39402f` | `#c4bfae` |
| `--text` | `#e6e8e0` | `#21231e` |
| `--text-secondary` | `#b5bbac` | `#55534a` |
| `--text-muted` | `#8a9184` | `#6f6c60` |
| `--accent` | `#e8a13c` | `#a06a10` |
| `--accent-ink` | `#0d0f0c` | `#fbfaf6` |
| `--success` | `#74bd84` | `#47905a` |
| `--warn` | `#d9a441` | `#a87b1e` |
| `--danger` | `#d96459` | `#b8453a` |
| `--series-blue` | `#64a6d9` | `#3d7bb0` |
| `--series-purple` | `#a688d9` | `#7b58b0` |

Themes switch with a `data-theme` attribute on `<html>`; a third option follows the system setting.

## Chart conventions

| Series | Color |
|---|---|
| p50 | series blue, solid, light area fill |
| p95 | accent, solid |
| p99 | danger, dashed |
| Baseline | muted text color, dashed |
| Heartbeat bars | success / warn / danger |

## Navigation

Sidebar: Overview, Endpoints, Compare, Benchmarks, Analytics, Settings. The sidebar footer shows the month's budget use and the signed-in user. Settings is split into "Your account" and "Instance · admin only" (users and invites, data retention).
