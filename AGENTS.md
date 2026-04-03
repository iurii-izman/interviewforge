# InterviewForge Agent Rules

## Mission

Build InterviewForge as a Windows-first, local-first Tauri 2 desktop app for live interview support, practice and review.

## Product boundaries

- This is not a stealth tool.
- This is not an anti-proctoring tool.
- This is not an autonomous answering tool.
- Privacy claims must stay precise and conservative.

## Stack

- Tauri 2
- Rust backend
- Solid.js + TypeScript frontend
- SQLite
- LiteLLM
- Deepgram

## Architecture rules

- Keep MVP structure flat.
- Use file-based prompts.
- Keep secrets out of SQLite, logs and exports.
- Treat latency, RAM and accuracy numbers as targets until benchmarked.
- Prefer deterministic, typed interfaces over generic string payloads.

## Tauri rules

- Keep capabilities explicit and minimal.
- Keep command access narrow.
- Prefer Tauri channels over generic events for transcript and hint streaming.
- Windows-specific functionality must be validated locally.

## Output rules

- Keep live hints short.
- Prefer structured bullets over prose.
- Ground hints in user context when possible.
- Never invent user achievements or metrics.

## Delivery rules

- One milestone at a time.
- Build and test after each milestone.
- Summarize assumptions and blockers after implementation.
