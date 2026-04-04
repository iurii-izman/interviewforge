# Workstation hardening (Windows-first, low RAM)

**Scope:** reduce **thrashing and OOM** during local InterviewForge development on **~8 GB RAM** machines. This doc is **guidance**; the repo only ships **reversible** Cargo defaults.

**Not in scope:** changing OS security policy from scripts, mandatory Defender exclusions, or automatic pagefile edits.

---

## Repo-level tuning (committed)

| Artifact | Purpose |
|----------|---------|
| [`src-tauri/.cargo/config.toml`](../src-tauri/.cargo/config.toml) | `jobs = 1` — one `rustc` job at a time to cap peak RAM during builds |

**Override** when you have headroom:

```powershell
$env:CARGO_BUILD_JOBS = "2"
pnpm smoke
```

Or per command: `cargo build -j 2 --manifest-path src-tauri/Cargo.toml`.

---

## What to run together (safe vs heavy)

| Combination | Risk on 8 GB |
|-------------|----------------|
| `pnpm dev` (Vite only) | Usually fine |
| `pnpm smoke` alone | OK — sequential after `jobs=1` |
| `pnpm verify` | Heavy — Playwright + full smoke; **close** extra browser tabs first |
| `pnpm tauri dev` + Rust analyzer + Cursor agent | **High** — expect slow linking; stagger |
| Multiple `cargo test` + `pnpm build` in parallel | **Avoid** |

**Rule of thumb:** one **Rust**-heavy command at a time unless you raised `CARGO_BUILD_JOBS` and have free RAM.

---

## rust-analyzer (Cursor / VS Code)

Repo does not ship editor settings. Operator discipline:

- Prefer **single** workspace root (repo root).
- If RAM is tight: disable **extra** features (e.g. unnecessary proc-macro expansion) via user settings — see [rust-analyzer manual](https://rust-analyzer.github.io/manual.html).
- After large dependency changes, **rust-analyzer: Restart server** once instead of leaving stale processes.

---

## Cursor / agents

- **Heavy agent** sessions (large index, many MCP tools) add RAM and I/O. On 8 GB, run **one** primary agent workflow at a time.
- Disable **Playwright MCP** when not doing UI work ([`mcp-setup.md`](mcp-setup.md)).
- Closing Cursor fully releases the largest JS heap; use before a long `cargo build` if you are OOM-prone.

---

## Optional machine-level steps (human only)

| Step | Tradeoff |
|------|-----------|
| **Pagefile** | Let Windows manage first; manual increase can help linker OOM at the cost of disk wear — your decision. |
| **Defender real-time scan** exclusion for `target\` | Faster builds; **reduces** AV coverage for that tree — security vs speed; not scripted in repo. |
| **More RAM** | Best fix for dev comfort |

Do **not** commit instructions that imply these are required for correctness.

---

## Related

- Weekly load planning: [`weekly-benchmark-loop.md`](weekly-benchmark-loop.md)  
- Smoke / verify meaning: [`verification-lanes.md`](verification-lanes.md), [`smoke-checks.md`](smoke-checks.md)
