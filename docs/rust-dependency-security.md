# Rust dependency and security governance

This document is the **human-readable policy** for Rust supply-chain checks. The **machine policy** lives in `src-tauri/deny.toml`.

**Risk register (warnings inventory, owners, triggers):** [`rust-dependency-risk-register.md`](rust-dependency-risk-register.md).

This is **not** a statement that all transitive crates are “clean”: Tauri pulls a large graph. We separate **what must fail CI**, **what developers must review**, and **what is accepted upstream noise** for a Windows-first desktop app.

## Tools

| Tool | Role | Install |
|------|------|---------|
| **cargo-deny** | Enforces `deny.toml`: licenses, advisories (with policy), sources, light duplicate detection | `cargo install cargo-deny --locked` |
| **cargo-audit** | Scans `Cargo.lock` against [RustSec](https://github.com/RustSec/advisory-db); familiar report format | `cargo install cargo-audit --locked` |

## Commands (repo root)

```bash
pnpm rust:deny      # cargo deny --manifest-path src-tauri/Cargo.toml check
pnpm rust:audit     # cargo audit --file src-tauri/Cargo.lock (full lockfile)
pnpm rust:deps      # both, in order (audit then deny)
```

Config file: `src-tauri/deny.toml` (picked up relative to the manifest).

Same checks via Just: `just rust-deny`, `just rust-audit`, `just rust-deps`.

## What `deny.toml` enforces

- **Target graph:** `x86_64-pc-windows-msvc` only — matches the primary ship platform. Crates that exist only for Linux/GTK/WebKit paths are **not** part of this resolved graph. Cross-building other targets may surface additional crates; adjust `deny.toml` if you add official triples.
- **Licenses:** Allow-list of common OSI / permissive SPDX identifiers. The app crate declares `license` in `Cargo.toml` so the workspace root is not “unlicensed” for checks.
- **Advisories:** **Vulnerabilities** from RustSec fail the check. **Unmaintained** advisories fail only for **direct** dependencies of `interviewforge` (`unmaintained = "workspace"`). **Unsound** advisories use the same **workspace** scope. **Yanked** versions warn.
- **Sources:** Crates.io only (`unknown-registry = deny`).

## What `cargo audit` shows (full lockfile)

`cargo audit` reads the **entire** `Cargo.lock`, including crates that are **not** used when building for Windows (e.g. GTK / WebKit stack for Linux desktop). You will typically see **warnings** such as:

- **gtk-rs / atk / gdk / webkit2gtk** — `RUSTSEC-2024-0411` … `RUSTSEC-2024-0420` (unmaintained GTK3 bindings) — **transitive, Linux-oriented**; not in the Windows resolution path for our primary build.
- **proc-macro-error** — `RUSTSEC-2024-0370` — pulled under the same ecosystem.
- **fxhash** — `RUSTSEC-2025-0057` — via `selectors` / `tauri-utils`; **monitor** Tauri upgrades.
- **unic-\*** — `RUSTSEC-2025-0075` … `RUSTSEC-2025-0100` — via `urlpattern` / `tauri-utils`; **monitor** upstream.
- **glib** — `RUSTSEC-2024-0429` (unsound advisory) — GTK-related path; **not** evaluated as failing `cargo deny check` for our direct deps under `unsound = "workspace"`.

**Interpretation:** treat `cargo audit` output as **inventory + monitoring**. Absence of errors does **not** mean “no transitive issues in the whole lockfile.” Presence of warnings does **not** automatically mean “action today” if they are documented here and tied to upstream.

## Actionable vs monitor vs accepted

| Category | Action |
|----------|--------|
| **New RustSec vulnerability** affecting the Windows-resolved graph | **Fix or mitigate** (upgrade, patch, feature off); CI fails via `cargo deny` when policy flags it. |
| **Direct dependency** flagged unmaintained | **Evaluate** replacement or pin; `cargo deny` can fail if the advisory applies to a direct crate. |
| **Transitive unmaintained** under Tauri / WRY (Linux web stack, unic, fxhash, etc.) | **Monitor** release notes; no blind mass-upgrade in this repo without a milestone. |
| **License deny** from `cargo deny` | **Resolve** — add SPDX to crate, allow-list update with justification, or clarification per cargo-deny docs. |

## CI

GitHub Actions runs **`cargo deny check`** (see `.github/workflows/ci.yml`). It is a **real gate** for the policy above, not a substitute for penetration testing or application security review.

## Related

- [`docs/rust-dependency-risk-register.md`](rust-dependency-risk-register.md) — current `pnpm rust:deps` warnings, status, and review triggers.
- [`docs/smoke-checks.md`](smoke-checks.md) — where `pnpm smoke` / `pnpm verify` fit.
- [`docs/verification-lanes.md`](verification-lanes.md) — dependency checks are orthogonal to runtime proof (lane 3).
