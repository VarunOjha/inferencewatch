# Security Policy

## Reporting a vulnerability

Please **do not open a public issue** for security problems.
Use GitHub's **Security → Report a vulnerability** (private advisory) on this repository.
Include what you found, how to reproduce it, and the impact you expect.
You should get a first response within 7 days.

## Supported versions

The project is pre-release. Only the `main` branch is supported.

## What we care most about

- Provider API keys: encrypted at rest, used only by the worker, never returned to the browser, never logged.
- Isolation between users: one user must not read another user's endpoints, keys or results.
- Spend safeguards: anything that lets a request bypass a budget or hard stop is a security bug.
- Invite links: single use, expiring, unguessable.

## Framework vulnerabilities

Issues in Laravel for Rust itself go to the Laravel team privately, not to this repository and not into a public pull request.
