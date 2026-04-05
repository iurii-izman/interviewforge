# Rust dependency risk register

Working inventory for **`pnpm rust:deps`** (`cargo audit` on the full lockfile, then `cargo deny check`). This is **not** a substitute for [`rust-dependency-security.md`](rust-dependency-security.md) policy or `src-tauri/deny.toml` — it records **accepted and monitored** noise so reviews stay consistent.

## Snapshot

| Field | Value |
|-------|--------|
| **Captured** | 2026-04-05 |
| **Command** | `pnpm rust:deps` (repo root) |
| **App crate** | `interviewforge` in `src-tauri/` |
| **Tauri (lockfile)** | 2.10.3 |

**Regenerate:** run `pnpm rust:deps` after dependency changes; update this document when advisories or policy change.

---

## RustSec advisories (`cargo audit`)

`cargo audit` scans the **entire** `Cargo.lock` (including crates not used on the primary Windows desktop graph). Warnings below are **allowed** under current `deny.toml` / audit configuration; **`cargo deny` still exited successfully** on the snapshot date.

### Summary table

| Risk group | Direct / transitive | Representative path | RustSec IDs (representative) | Status | Owner | Revisit when |
|------------|---------------------|----------------------|-------------------------------|--------|--------|--------------|
| GTK3 / WebKit Linux stack (atk, gdk, gtk, webkit2gtk, …) | Transitive | `wry` → `webkit2gtk` / `gtk` → `tauri` → `interviewforge` | RUSTSEC-2024-0411 … RUSTSEC-2024-0420 (unmaintained) | **Monitor** (Linux-oriented; not primary Windows resolution path) | Maintainers / platform | Tauri or `wry` upgrade; cross-target build changes; new **vulnerability** (not unmaintained) on Windows graph |
| `glib` unsound advisory | Transitive | `webkit2gtk` → `glib` → `tauri` | RUSTSEC-2024-0429 (unsound) | **Monitor** (same Linux stack); `deny.toml` scopes unsound to workspace direct deps | Maintainers / platform | Same as GTK group; `cargo deny` policy change |
| `proc-macro-error` | Transitive | `gtk3-macros` / `glib-macros` → GTK stack → `tauri` | RUSTSEC-2024-0370 (unmaintained) | **Monitor** | Maintainers / platform | GTK / Tauri upstream upgrades |
| `fxhash` | Transitive | `selectors` → `kuchikiki` → `tauri-utils` → `tauri` | RUSTSEC-2025-0057 (unmaintained) | **Monitor** | Maintainers / platform | `tauri-utils` / Tauri release notes |
| `unic-*` (identifier / Unicode helpers) | Transitive | `urlpattern` → `tauri-utils` → `tauri` | RUSTSEC-2025-0075, RUSTSEC-2025-0080, RUSTSEC-2025-0081, RUSTSEC-2025-0098, RUSTSEC-2025-0100 (unmaintained) | **Monitor** | Maintainers / platform | `urlpattern` / `tauri-utils` upgrades |

**Audit tooling note:** On the snapshot run, `cargo audit` reported **18** allowed warnings (multiple crates per logical group above).

### Status meanings

| Status | Meaning |
|--------|--------|
| **Accept** | Expected upstream / lockfile noise; no action unless graph or policy changes. |
| **Monitor** | Track upstream releases and RustSec; escalate if a **vulnerability** hits the **Windows-resolved** graph or policy starts failing CI. |
| **Act later** | Defer explicit remediation (e.g. duplicate versions) to a planned dependency hygiene milestone. |

---

## `cargo deny` warnings (snapshot)

`cargo deny check` **passed** (`advisories ok, bans ok, licenses ok, sources ok`) with **non-fatal** warnings:

| Category | What it means | Status | Owner | Revisit when |
|----------|----------------|--------|--------|--------------|
| `license-not-encountered` | SPDX entries in `deny.toml` not present in the resolved graph | **Accept** | Maintainers | `deny.toml` or dependency overhaul |
| `duplicate` (multiple crates) | Same crate name at different versions in `Cargo.lock` (e.g. `bitflags`, `getrandom`, `hashbrown`, `windows_x86_64_msvc`, `winnow`, …) | **Act later** / **Monitor** | Maintainers | Major Tauri/platform upgrade; if duplicates correlate with bugs or build pain |

---

## Escalation triggers

1. **New RustSec *vulnerability*** affecting crates on the **Windows** build graph → **fix or mitigate** (upgrade, patch, feature off); CI may already fail via `cargo deny` depending on policy.
2. **Direct dependency** flagged unmaintained or unsound where `deny.toml` applies workspace scope → **evaluate** replacement or pin; see [`rust-dependency-security.md`](rust-dependency-security.md).
3. **Release / RC** → `pnpm rust:deps` is already part of the release sign-off chain; refresh this register if the output materially changes.

---

## Related

- [`docs/rust-dependency-security.md`](rust-dependency-security.md) — policy and tools  
- [`src-tauri/deny.toml`](../src-tauri/deny.toml) — machine policy  
- [`docs/cursor-autopilot-rollout.md`](cursor-autopilot-rollout.md) — Block 1 control plane
