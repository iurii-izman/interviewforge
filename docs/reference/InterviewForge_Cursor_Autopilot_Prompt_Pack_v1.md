# InterviewForge Cursor Autopilot Prompt Pack v1

**Recommended repo root:** `C:\dev\interviewforge`  
**Primary editor:** Cursor  
**Primary execution mode:** local Cursor agent for Windows-specific work, Background Agent only for non-Windows-safe tasks.

---

## 1. Operating Policy

Cursor should do the maximum amount of implementation work, but under bounded milestones.

### Hard rules

- Never give Cursor the whole product in one prompt.
- One prompt = one bounded milestone with explicit exit criteria.
- After each milestone, require:
  - build passes;
  - tests or smoke checks pass;
  - changed files are summarized;
  - assumptions and unresolved blockers are listed.
- Windows-specific tasks stay local:
  - WASAPI loopback
  - WebView2/Tauri packaging
  - global hotkeys
  - Windows Credential Vault
- Background Agent is allowed only for tasks that do not depend on local Windows APIs.

### Safe task classes for Background Agent

- repository bootstrap
- frontend component scaffolding
- SQLite schema and CRUD layer
- prompt files and docs
- tests for pure logic
- review/report/export flows
- copy cleanup and README cleanup

### Unsafe task classes for Background Agent

- real audio capture
- hotkeys validation
- Windows credential storage validation
- packaging and installer validation
- performance benchmarking on target machine

---

## 2. Must-Have Cursor Control Plane

Before implementation, put these files into the repo:

- `AGENTS.md`
- `.cursor/rules/general.mdc`
- `.cursor/rules/rust-backend.mdc`
- `.cursor/rules/solid-ui.mdc`
- `.cursor/rules/tauri-security.mdc`
- `.cursor/rules/prompts-and-evals.mdc`
- `.cursor/mcp.json`
- `docs/spec.md`
- `docs/implementation-plan.md`
- `docs/tasks.md`
- `docs/copy-sheet.md`
- `docs/benchmarks.md`

Without this, Cursor will fill gaps with generic assumptions.

---

## 3. Recommended MCP Stack

### Core

- `Context7`
  - for current library docs during implementation
- `GitHub`
  - for issue/PR/file context
- `Linear`
  - if you want backlog-driven agent work instead of loose prompts
- `Playwright`
  - for UI verification and regression checks

### Optional

- `Microsoft Learn` or another docs MCP
  - useful for Windows/WebView2-specific references
- `Sentry`-related tools later
  - only after runtime telemetry is introduced

### Rule

Do not load every MCP server available. Use a short, high-value set. More tools do not automatically improve agent quality.

---

## 4. Repo Bootstrap Prompt

### Prompt 1

Create a new repository for InterviewForge at the chosen project root using the provided specification.

Requirements:
- Tauri 2
- Solid.js
- TypeScript
- pnpm
- flat MVP-first structure
- no business logic yet

Tasks:
- scaffold the app
- create `src-tauri/`, `src/`, `prompts/`, `docs/`, `fixtures/`
- create `README.md`, `AGENTS.md`, `.cursor/rules/*`, `.cursor/mcp.json`
- create placeholder prompt files
- create placeholder benchmark and copy docs
- configure lint/format basics

Constraints:
- do not add speculative abstractions
- do not add real provider secrets
- do not add fixed WebView2 runtime
- do not implement STT/LLM yet

Exit criteria:
- app boots locally
- project tree matches spec
- no secrets in repo
- base docs exist

---

## 5. Milestone Backlog for Cursor

## Milestone 1. Project Skeleton and Rules

### Prompt 2

Implement the repository skeleton and agent control files for InterviewForge.

Deliver:
- final file tree for MVP
- AGENTS.md
- Cursor rules
- prompt placeholders
- docs placeholders
- fixtures placeholders

Exit criteria:
- repo is coherent and buildable
- rules are specific to Tauri 2, Rust, Solid.js, privacy and benchmark discipline

## Milestone 2. Settings and Credentials Layer

### Prompt 3

Implement the settings system and credentials abstraction.

Deliver:
- typed settings models
- non-secret settings persistence
- Windows Credential Vault abstraction for provider keys
- settings UI
- validation and error states

Constraints:
- API keys must never be stored in SQLite
- logs must redact secrets

Exit criteria:
- settings persist
- secret round-trip works through credential abstraction
- invalid credentials are surfaced cleanly in UI

## Milestone 3. Database and Repository Layer

### Prompt 4

Implement the initial SQLite schema, migrations, and repository layer for:
- Profile
- StoryCard
- Cheatsheet
- DomainProfile
- Session
- TranscriptChunk
- DetectedQuestion
- AIResponse
- CostEvent

Constraints:
- keep MVP structure flat
- do not over-abstract
- seed builtin domain profiles

Exit criteria:
- schema is created from code
- CRUD works for core entities
- seed data loads

## Milestone 4. Core Shell UI

### Prompt 5

Implement the base shell UI for:
- Live Mode
- Sidebar
- Practice Mode
- Review Mode
- Settings

Use mock data only.

Constraints:
- enforce mandatory transparency indicators in the layout
- include provider/model area, cost area, recording/listening/thinking area
- design for streaming updates

Exit criteria:
- navigation works
- layout is stable
- mock state flows through stores

## Milestone 5. Event Contracts and Streaming Plumbing

### Prompt 6

Implement the typed event and IPC contract between Tauri backend and Solid frontend.

Requirements:
- define session commands
- define typed transcript/hint/cost/status payloads
- use a streaming-friendly mechanism for high-frequency updates
- avoid generic, untyped string payloads
- prefer Tauri channels for transcript and hint streaming over generic events

Constraints:
- design for transcript partials and hint streaming
- keep frontend state minimal and deterministic

Exit criteria:
- mock transcript stream can flow from backend to frontend
- mock hint stream can flow from backend to frontend
- cost updates are visible

## Milestone 6. Prompt Files and Parser Contract

### Prompt 7

Implement the prompt loading layer and parser contract for:
- classifier
- hint
- review
- practice
- behavioral
- technical-crm
- coding
- case-study

Requirements:
- prompts are file-based and versionable
- live mode output must parse into TYPE / ANSWER / ADVICE
- parser must handle malformed output gracefully

Exit criteria:
- prompt files load at runtime
- parser returns structured objects
- malformed outputs fail safely

## Milestone 7. Mock Transcript Engine

### Prompt 8

Implement a mock transcript engine to simulate:
- partial transcript events
- final transcript events
- speaker changes
- question boundaries
- reconnect state

Purpose:
- unblock UI, detector, persistence, and hint generation before real audio integration

Exit criteria:
- realistic mock session can run end to end
- transcript is persisted
- UI behaves as if real STT were connected

## Milestone 8. Deepgram Streaming Integration

### Prompt 9

Implement the Deepgram streaming client integration for Windows-first MVP.

Requirements:
- connection lifecycle
- reconnect and retry policy
- transcript partial/final handling
- persistence to SQLite
- visible provider status

Constraints:
- do not yet add second STT provider
- keep provider behind interface

Exit criteria:
- stable local streaming path
- transcript appears live in UI
- reconnect path works

## Milestone 9. Multi-Stage Question Detector

### Prompt 10

Implement the three-stage question detector.

Requirements:
- Stage A heuristics
- Stage B lightweight scoring
- Stage C pluggable classifier interface
- detector telemetry for confidence and stage

Constraints:
- optimize for low false positives
- ignore filler bursts
- use transcript context windows conservatively

Exit criteria:
- detector marks questions in live stream
- confidence and stage are persisted
- ambiguous path is explicit

## Milestone 10. LiteLLM Router Integration

### Prompt 11

Implement the LLM router integration using LiteLLM as the primary path.

Requirements:
- provider endpoint config
- model selection by task type
- retry and fallback support
- cost logging per call
- support fast hint and deep think paths

Constraints:
- router must be interface-based
- prompts remain file-based
- every call records provider, model, tokens, cost, timestamp

Exit criteria:
- fast hint works
- deep think works
- cost events persist

## Milestone 11. Context Builder

### Prompt 12

Implement the context builder with budget-aware packing.

Sources by priority:
- relevant STAR cards
- active domain profile
- role/company context
- recent Q&A
- cheatsheet fragments
- resume summary

Constraints:
- do not send full resume every time
- do not send full transcript
- deterministic truncation
- relevance-first packing

Exit criteria:
- hints visibly use personal context
- context stays within defined token budgets
- source selection is testable

## Milestone 12. Hint Generation and Streaming UI

### Prompt 13

Implement live hint generation and rendering.

Requirements:
- TYPE badge
- ANSWER bullets
- ADVICE line
- regenerate
- deep think
- provider/model badge

Constraints:
- short outputs only
- parser-safe rendering
- no long prose dumps

Exit criteria:
- question detection triggers hint generation
- hints stream into UI
- regenerate and deep think work

## Milestone 13. Practice Mode

### Prompt 14

Implement practice mode as a controlled non-audio path using the same prompt contracts and context builder where possible.

Exit criteria:
- user can type a question
- app returns structured ANSWER + ADVICE
- domain profile selection affects output

## Milestone 14. Review Mode and Markdown Export

### Prompt 15

Implement review mode and markdown export.

Requirements:
- session transcript view
- highlighted detected questions
- AI drafts
- notes and tags
- cost summary
- markdown export artifact

Exit criteria:
- session review is readable
- export artifact is usable
- export contains no secrets

## Milestone 15. Global Hotkeys and Session Controls

### Prompt 16

Implement:
- start/stop
- pause
- deep think
- regenerate
- emergency stop
- always-on-top toggle

Constraints:
- emergency stop must be reliable
- visible UI state must always reflect backend state

Exit criteria:
- hotkeys work on Windows
- session state is consistent
- stop behavior is safe

## Milestone 16. Reliability Pass

### Prompt 17

Implement reliability behaviors and failure UX:
- STT reconnect
- LLM timeout handling
- network lost handling
- invalid credentials handling
- rate limit handling
- circuit breaker logic

Exit criteria:
- failures degrade visibly and safely
- no silent infinite retries
- user always sees current failure state

## Milestone 17. Benchmark and Polish Pass

### Prompt 18

Implement benchmark helpers, smoke checks, and polish tasks.

Requirements:
- local benchmark command(s)
- RAM measurement notes
- latency measurement hooks
- release checklist alignment
- copy cleanup against compliance rules

Exit criteria:
- project can be benchmarked repeatably
- key claims are tagged as target or measured

---

## 6. Human-in-the-Loop Points

The developer should only be required at these points:

- choose final root path
- provide API credentials
- approve UI copy and compliance wording
- validate Windows audio capture on the actual machine
- validate benchmarks and product claims
- approve release readiness

Everything else should default to agent execution.

---

## 7. Implementation Notes the Agent Must Respect

- Tauri command access must be minimized.
- Tauri capabilities must be explicit, not broad by default.
- Streaming transcript and hint traffic must use typed, high-throughput-friendly plumbing.
- No secret values in logs, SQLite, exports or screenshots.
- Claims about latency, RAM and STT accuracy must be treated as targets until benchmarked.
- Russian is the MVP priority language.
- Product must never drift into stealth / anti-proctoring positioning.
