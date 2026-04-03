# Langfuse Integration Plan

## Purpose

Langfuse is planned for LLM observability in InterviewForge.

Primary uses:

- trace prompt execution
- inspect provider/model metadata
- observe request/response flow
- compare prompt revisions once real model calls exist

## Current status

Runtime wiring is active in `src-tauri/src/observability.rs`.

- `on_llm_completed` now sends a fire-and-forget batch to Langfuse legacy ingestion (`/api/public/ingestion`)
- auth uses local env vars only (`LANGFUSE_PUBLIC_KEY`, `LANGFUSE_SECRET_KEY`, `LANGFUSE_BASE_URL`)
- failures are non-fatal and must not block hint/classifier paths

Secrets must never be committed.

## Required local variables

- `LANGFUSE_PUBLIC_KEY`
- `LANGFUSE_SECRET_KEY`
- `LANGFUSE_BASE_URL`

## Integration timing

Activated after the LiteLLM path became real.

## Current integration points

- LiteLLM / LLM client path
- trace metadata for:
  - provider
  - model
  - session id
  - path type
  - detected question id
  - token/cost metadata

## Rules

- no secrets in repo
- integration must be optional in local development
- observability must not block core app behavior
