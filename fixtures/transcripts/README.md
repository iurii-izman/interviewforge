# Transcript Fixtures

Put transcript fixture files here.

Suggested fixture types:
- clean questions
- ambiguous questions
- filler-only chunks
- mixed behavioral and technical flows

Рантайм-сценарий mock STT (partial/final, reconnect) зашит в `src-tauri/src/mock_transcript.rs` (Milestone 7); при изменении поведения сверяйте запись в SQLite `transcript_chunk` и события каналов из `docs/stream-ipc.md`.
