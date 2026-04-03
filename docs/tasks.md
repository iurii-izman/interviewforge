# InterviewForge Task Backlog

## Milestone 1. Repository Skeleton and Rules

- scaffold Tauri 2 + Solid.js + TypeScript + pnpm
- create base directories for app, docs, prompts and fixtures
- create README, AGENTS and Cursor rules
- keep the app buildable without business logic

## Milestone 2. Settings and Credentials

- define typed settings models
- persist non-secret settings
- add Windows Credential Vault abstraction
- add settings UI and validation

## Milestone 3. Database and Repository Layer

- [x] define SQLite schema and migrations
- [x] implement repositories for core entities
- [x] seed builtin domain profiles

## Milestone 4. Core Shell UI

- implement Live Mode shell
- implement Sidebar shell
- implement Practice and Review shells
- wire stores with mock data

## Milestone 5. IPC and Streaming Contracts

- [x] define typed backend/frontend contracts (stream payloads + TS mirrors)
- [x] implement transcript/hint/cost/status streams (Channel register + demo fixture)
- [x] use Tauri channels for high-frequency paths

## Milestone 6. Prompt Files and Parser

- add prompt file loading
- add parser for TYPE / ANSWER / ADVICE output
- handle malformed output safely

## Milestone 7. Mock Transcript Engine

- implement realistic simulated transcript flow
- persist transcript data
- support reconnect and status changes

## Milestone 8. Deepgram Integration

- implement websocket client
- add reconnect and retry
- persist partial/final transcript chunks

## Milestone 9. Question Detector

- implement Stage A heuristics
- implement Stage B lightweight scoring
- add Stage C classifier interface
- persist confidence and stage

## Milestone 10. LiteLLM Integration

- add routing config
- implement fast hint path
- implement deep think path
- persist cost and model metadata

## Milestone 11. Context Builder

- retrieve relevant story cards
- add domain profile and recent Q&A packing
- enforce token budget discipline

## Milestone 12. Hint Generation

- trigger hint generation from detected questions
- render streaming answer and advice
- add regenerate and deep think actions

## Milestone 13. Practice Mode

- allow typed question input
- reuse prompt contracts and context logic

## Milestone 14. Review and Export

- implement post-session report
- add markdown export
- show transcript, questions, hints and cost summary

## Milestone 15. Hotkeys and Session Controls

- add start/stop
- add pause
- add deep think
- add regenerate
- add always-on-top
- add emergency stop

## Milestone 16. Reliability

- STT reconnect handling
- LLM timeout and fallback handling
- invalid credential handling
- rate limit handling
- circuit breaker

## Milestone 17. Benchmark and Polish

- add smoke checks
- add benchmark helper notes
- validate copy and compliance wording
