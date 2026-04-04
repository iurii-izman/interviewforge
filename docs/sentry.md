# Sentry Integration Plan

## Purpose

Sentry is planned for runtime error monitoring in InterviewForge.

Primary uses:

- frontend runtime error capture
- Tauri/Rust runtime error capture
- release and environment-aware debugging later

## Current status

Rust/Tauri runtime initialization is active in `src-tauri/src/observability.rs` and called from app setup in `src-tauri/src/lib.rs`.

Frontend/browser initialization is now active in `src/sentry.ts` and called from `src/index.tsx`.

- if `SENTRY_DSN` is present, the native runtime initializes Sentry on startup
- if `VITE_SENTRY_DSN` is present, the frontend initializes `@sentry/browser` on startup
- if `SENTRY_DSN` is absent, the app behaves normally with no monitoring side effects
- if `VITE_SENTRY_DSN` is absent, the frontend behaves normally with no monitoring side effects
- Langfuse transport failures are reported to Sentry as warnings when Sentry is active

Secrets must never be committed.

## Required local variables

- `SENTRY_DSN`
- `VITE_SENTRY_DSN`
- `SENTRY_ORG`
- `SENTRY_PROJECT`
- `SENTRY_AUTH_TOKEN` for later CLI/release automation

## Integration timing

Initial Rust-side activation is done now.

Frontend capture is also enabled now as an optional, env-gated path.

Release automation is still later-stage work.

## Integration points

- Tauri/Rust startup and runtime reporting
- Langfuse transport warning capture when enabled
- frontend app shell via `@sentry/browser`
- release metadata later

## Rules

- no DSN or tokens in repo
- local development must not break if Sentry is disabled
- avoid alert noise before the app has real end-to-end flows
