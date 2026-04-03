# Runtime Observability Plan

## Langfuse

Use Langfuse in the live LiteLLM path.

Primary target milestone:

- `Milestone 10`

Implementation intention:

- capture prompt execution traces
- tag provider/model/path metadata
- keep integration optional in local dev

## Sentry

Use Sentry for runtime monitoring once real app flows are mature.

Primary target window:

- `Milestone 12` to `Milestone 16`

Implementation intention:

- frontend runtime capture
- Tauri/Rust error capture
- environment/release tagging later

## Rule

Neither Langfuse nor Sentry should be implemented as Cursor MCP dependencies for this project.

They are runtime systems, not coding-context systems.

