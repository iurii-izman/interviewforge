# Cursor Next Prompt: Settings and Credentials

Use this after the bootstrap prompt is completed and the scaffold builds.

---

Implement Milestone 2 for InterviewForge: settings and credentials.

Read first:
- `AGENTS.md`
- `docs/spec.md`
- `docs/implementation-plan.md`
- `docs/tasks.md`
- `.cursor/rules/*`

Requirements:
- typed settings models
- persistence for non-secret settings
- Windows Credential Vault abstraction for secret values
- settings UI
- validation and error states

Constraints:
- API keys must never be stored in SQLite
- no secret leakage in logs
- keep architecture flat and MVP-oriented
- do not implement provider business logic yet beyond the settings layer

Definition of done:
- settings persist correctly
- secrets are handled via Windows credential abstraction
- invalid settings and invalid credentials are surfaced cleanly
- repository remains ready for the next milestone
