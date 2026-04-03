# Langfuse Integration Plan

## Purpose

Langfuse is planned for LLM observability in InterviewForge.

Primary uses:

- trace prompt execution
- inspect provider/model metadata
- observe request/response flow
- compare prompt revisions once real model calls exist

## Current status

Local environment variables are prepared outside the repository.

Secrets must never be committed.

## Required local variables

- `LANGFUSE_PUBLIC_KEY`
- `LANGFUSE_SECRET_KEY`
- `LANGFUSE_BASE_URL`

## Integration timing

Planned activation:

- after `Milestone 10`, when the LiteLLM / real LLM path exists

Why:

- before live LLM calls exist, Langfuse adds configuration overhead without enough signal

## Planned integration points

- LiteLLM / LLM client path
- prompt execution layer
- trace metadata for:
  - provider
  - model
  - session id
  - path type
  - question type
  - token/cost metadata

## Rules

- no secrets in repo
- integration must be optional in local development
- observability must not block core app behavior

