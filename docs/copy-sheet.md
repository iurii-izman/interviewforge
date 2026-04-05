# InterviewForge Copy Sheet

## Core Positioning

InterviewForge is a local-first desktop assistant for interview practice, live support and review.

## Allowed Wording

- local-first
- privacy-conscious
- pay-per-use
- live hints
- practice mode
- review mode
- personal context

## Disallowed Wording

- undetectable
- invisible overlay
- anti-screen-share
- anti-proctoring
- stealth mode
- answers for you (implies autonomous answering; prefer “подсказки”, “структура ответа”, “вы формулируете ответ”)

## UI compliance

- In-app copy: sidebar (`App.tsx`) and settings blurb (`SettingsForm.tsx`) should stay within **Allowed** / **Disallowed** above.
- Periodic scan: search the `src/` tree for disallowed English tokens before release (see also `docs/smoke-checks.md` § Compliance copy).

## Mandatory Status Labels

- Recording
- Listening
- Thinking
- Reconnecting
- Rate limited
- Invalid credentials

## Cost Wording

- Session cost
- Estimated cost
- Provider
- Model

## Retention / privacy presets (R04)

- Prefer **local retention preset** / **presets for local data handling** — not “enterprise retention policy” or “compliance mode”.
- Do not claim automatic PII redaction, full erasure from disk, or provider-side deletion; presets affect **in-app review** and **Markdown export** as documented in [`retention-presets.md`](retention-presets.md).

## Benchmark Wording

- target
- measured
- benchmark pending
