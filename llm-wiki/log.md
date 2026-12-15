# Log

| Date | Session | Area | Action | Result |
|---|---|---|---|---|
| 2026-12-14 | planning | product | Ten planning decisions taken (see docs/decisions.md) | ✅ |
| 2026-12-14 | planning | design | Ten-screen design board reviewed; user model revised to env admin + invites; approved for v1 | ✅ |
| 2026-12-14 | planning | repo | M0 foundations: license, contributor docs, architecture, decisions, metrics, design tokens, roadmap, findings file | ✅ |
| 2026-12-14 | planning | framework | F-001 recorded: bundled Reverb server documented as local-development only | ⏳ evaluate in M1 |
| 2026-12-15 | m1-skeleton | repo | Cargo workspace (app from laravel/rust skeleton dba6abd, engine + cli stubs), laravel-rust 0.3.0 locked, features database-postgres + reverb | ✅ |
| 2026-12-15 | m1-skeleton | docker | Production image + compose (postgres, init, app, worker, scheduler, reverb); fresh `up` from empty volumes: all healthy, `/up` 200, home 200, 4 migrations, secrets file 0600; WebSocket connect + subscribe OK | ✅ |
| 2026-12-15 | m1-skeleton | checks | `scripts/check.sh` passes (fmt, clippy -D warnings, frontend types/lint/build, tests); CI workflow written, not yet run on GitHub | ✅ |
| 2026-12-15 | m1-skeleton | framework | F-001 downgraded to S3; new F-002 (key:generate vs Reverb validation), F-003 (banners not JSON), F-004 (build-time VITE_ Reverb vars) | ⏳ F-002 needs maintainer decision |
