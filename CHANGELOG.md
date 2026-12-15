# Changelog

All notable changes are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- Project foundations: license, contributor docs, architecture, decisions, metric definitions, design tokens, roadmap, agent wiki.
- Cargo workspace: Laravel for Rust application (`app/`), `inferencewatch-engine` and the `iw` CLI stub.
- Docker: production image, Compose stack (app, worker, scheduler, reverb, postgres, one-shot init) with health checks, JSON logs and persistent volumes; first boot generates instance secrets and runs migrations.
- Development container, `scripts/dev.sh`, `scripts/check.sh` and a CI workflow.
