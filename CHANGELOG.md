# Changelog

## 0.1.0-1 (alpha.1) - 2026-04-05

First public alpha for InterviewForge.

### Highlights

- Windows-first, local-first desktop shell for interview support with **Live**, **Practice**, and **Review** flows.
- Real STT + LLM runtime path integrated around **Deepgram**, **LiteLLM**, SQLite persistence, and typed Tauri IPC.
- Review screen upgraded with **local descriptive analytics** from SQLite, plus Markdown export.
- Optional **Live inspect/debug mode** added for session/runtime troubleshooting without exposing secrets.
- **Retention / redaction presets** now shape Review UI and Markdown export truthfully, without fake compliance claims.
- Release-candidate hardening and public-RC polish completed: onboarding copy, clearer empty states, settings checklist, bundle report, and ordered sign-off flow.

### Release gate used

- `pnpm release:rc-signoff`
- optional bundle path: `pnpm tauri build` + `pnpm release:bundle-report`

Canonical sign-off model and manual follow-up remain in [`docs/release-readiness.md`](docs/release-readiness.md).

### Known limits in alpha

- **Gladia fallback** is not included in this release.
- **Screenshot-to-vision** workflow is not included in this release.
- Observability is env-gated and optional; config presence is not the same as delivery proof.
- Mock-backed automation is green, but production-style bundle smoke on the target machine still matters before broader distribution.
- Performance and STT-quality claims remain bounded by the measured-vs-target rules in [`docs/benchmarks.md`](docs/benchmarks.md).
