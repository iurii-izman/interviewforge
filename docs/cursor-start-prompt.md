# Cursor Start Prompt

Use this prompt first in Cursor.

---

You are implementing the setup and bootstrap phase for InterviewForge in the repository currently opened in Cursor.

Work only inside this repository.

Read these files first and use them as the control plane:
- `AGENTS.md`
- `docs/spec.md`
- `docs/implementation-plan.md`
- `docs/tasks.md`
- `docs/copy-sheet.md`
- `docs/benchmarks.md`
- `.cursor/rules/*`

Objective:
- install or configure the project stack where that can be done from the repository side
- bootstrap the codebase
- preserve all planning/docs/prompts/fixtures already present
- stop after the setup/bootstrap phase
- do not start implementing InterviewForge business features yet

Scope for this run:
- scaffold a Tauri 2 + Solid.js + TypeScript + pnpm application in this repo
- preserve the existing docs, prompts, fixtures and Cursor control-plane files
- create a minimal buildable shell app
- set up package manifests and cargo manifests
- keep the project structure flat and MVP-oriented
- prepare the repo for later milestones from `docs/tasks.md`

Constraints:
- do not implement STT, LLM, detector, review logic or business features yet
- do not add speculative abstractions
- do not add fixed WebView2 runtime
- do not store secrets anywhere in the repo
- do not weaken privacy or security language
- prefer Tauri channels for future transcript/hint streaming paths
- keep Tauri permissions/capabilities minimal

Deliverables:
- working Tauri/Solid scaffold
- coherent file tree
- minimal shell app that builds
- updated README if needed
- package and cargo files
- summary of what was created
- assumptions and blockers

Definition of done:
- repository contains a buildable scaffold
- existing preparation files remain intact
- the repo is ready for Milestone 2 from `docs/tasks.md`

When finished:
- list changed files
- state exact next recommended prompt for Cursor
