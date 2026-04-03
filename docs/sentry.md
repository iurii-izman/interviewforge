# Sentry Integration Plan

## Purpose

Sentry is planned for runtime error monitoring in InterviewForge.

Primary uses:

- frontend runtime error capture
- Tauri/Rust runtime error capture
- release and environment-aware debugging later

## Current status

Local environment variables are prepared outside the repository.

Secrets must never be committed.

## Required local variables

- `SENTRY_DSN`
- `SENTRY_ORG`
- `SENTRY_PROJECT`
- `SENTRY_AUTH_TOKEN` for later CLI/release automation

## Integration timing

Planned activation:

- after runtime flows are mature enough to generate useful signals
- target window: `Milestone 12` to `Milestone 16`

Why:

- before real runtime behavior exists, Sentry mostly captures setup noise

## Planned integration points

- frontend app shell
- Tauri/Rust error boundaries
- release metadata later

## Rules

- no DSN or tokens in repo
- local development must not break if Sentry is disabled
- avoid alert noise before the app has real end-to-end flows

