# InterviewForge Implementation Plan

## Decisions Frozen for Start

- repo root: `C:\dev\interviewforge`
- platform priority: Windows 11
- language priority: Russian-first
- LLM routing: LiteLLM from the start
- audio scope for MVP: design for multiple sources, implement end-to-end loopback path first
- primary engineering surface: Cursor
- Claude usage later: targeted review, hard Rust bugs, architecture cleanup

## Strategy

The product should not be implemented with a single large agent prompt.

Implementation proceeds by milestone:

1. repository skeleton and control plane
2. settings and credentials
3. database and repository layer
4. shell UI with mock data
5. typed IPC and streaming contracts
6. prompt files and parser
7. mock transcript engine
8. Deepgram integration
9. multi-stage detector
10. LiteLLM router integration
11. context builder
12. hint generation and streaming UI
13. practice mode
14. review mode and markdown export
15. global hotkeys and session controls
16. reliability pass
17. benchmark and polish pass

## Engineering Rules

- use typed contracts
- keep structure flat for MVP
- keep capabilities minimal
- prefer Tauri channels for streaming
- secrets never enter SQLite
- all public claims stay tagged as target until benchmarked
