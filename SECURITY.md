# Security Policy

## Reporting a vulnerability

Please **do not open a public issue** for security problems.
Use GitHub's **Security → Report a vulnerability** (private advisory) on this repository.
Include what you found, how to reproduce it, and the impact you expect.
You should get a first response within 7 days.

## Supported versions

The project is in alpha. Only the latest `0.x` release and the `main` branch get fixes.

## What we care most about

- Provider API keys: encrypted at rest, used only by the worker, never returned to the browser, never logged.
- Isolation between users: one user must not read another user's endpoints, keys or results.
- Load safeguards: anything that lets a request bypass a pause switch or a benchmark limit is a security bug.
- Invite links: single use, expiring, unguessable.
- API tokens: stored as hashes, read-only, dead once the account is disabled.

## Known trade-offs

- Any user can register an OpenAI-compatible endpoint with an arbitrary base URL, so the worker will send requests to hosts on its own network. This is intended (local model servers) and means accounts should only go to trusted people.
- Webhook URLs are likewise chosen by users and called from the worker.
- InferenceWatch does not track cost or enforce spending limits. If an endpoint points at a paid provider, set limits with that provider.

## Framework vulnerabilities

Issues in Laravel for Rust itself go to the Laravel team privately, not to this repository and not into a public pull request.
