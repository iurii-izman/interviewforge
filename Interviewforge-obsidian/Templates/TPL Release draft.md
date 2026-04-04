# Release note (draft) — {{title}}

Target version:  
Target date:  
Release type: patch | minor | major | internal RC

## User-facing summary

-

## Engineering highlights

-

## Verification (before ship)

**Canonical RC flow:** [`docs/release-readiness.md`](../../docs/release-readiness.md) (automated vs manual vs optional).

- [ ] `pnpm release:rc-signoff` **or** same steps manually per release-readiness (includes `pnpm rust:deps`, `pnpm verify`, `pnpm promptfoo:eval:full`, `pnpm observability:report`, `runtime-b02-report.ps1`)
- [ ] If shipping an installer: `pnpm tauri build` then `pnpm release:bundle-report` (artifact JSON)
- [ ] Manual / lane 3 rows from [`docs/smoke-checks.md`](../../docs/smoke-checks.md), [`docs/runtime-bringup.md`](../../docs/runtime-bringup.md) when runtime paths changed
- [ ] Optional: `pnpm promptfoo:eval:rc` when you only need deterministic + static layers (narrower than full signoff) — [`docs/promptfoo-suites.md`](../../docs/promptfoo-suites.md)
- [ ] Optional: Langfuse / Sentry dashboard spot-check per [`docs/langfuse.md`](../../docs/langfuse.md) / [`docs/sentry.md`](../../docs/sentry.md) if telemetry changed

## Risks / known issues

-

## Promotion (canonical)

| Output | Where |
|--------|--------|
| User-visible changelog bullets | `README.md` and/or `docs/` release section |
| RC / release readiness | `docs/release-readiness.md` (canonical); update `docs/smoke-checks.md` only if commands/table change |

After promotion, archive or delete this draft so the vault does not compete with git.
