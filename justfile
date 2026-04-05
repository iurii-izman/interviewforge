set windows-shell := ["pwsh.exe", "-NoLogo", "-NoProfile", "-Command"]

default:
  @just --list

bootstrap:
  @echo "Install deps: pnpm install"
  @echo "Run app: pnpm tauri dev"

dev:
  pnpm dev

build:
  pnpm build

tauri-dev:
  pnpm tauri dev

tauri-build:
  pnpm tauri build

cargo-check:
  cargo check --manifest-path src-tauri/Cargo.toml

smoke:
  pnpm smoke

verify:
  pnpm verify

automation-test:
  pnpm test:automation

promptfoo-whoami:
  pnpm exec promptfoo auth whoami

promptfoo-eval:
  pnpm exec promptfoo eval -c promptfooconfig.yaml

promptfoo-eval-full:
  pnpm promptfoo:eval:full

prompt-domain-coverage:
  pnpm promptfoo:domain:coverage

observability-check:
  pwsh -NoLogo -NoProfile -File scripts/check-observability.ps1

observability-report:
  pnpm observability:report

litellm-health:
  pnpm litellm:health

operator-readiness:
  pnpm operator:readiness

mcp-local-sanity:
  pnpm mcp:local-sanity

deepgram-evidence:
  pnpm deepgram:evidence

deepgram-log:
  pnpm deepgram:log

check-structure:
  @echo "Repo control-plane files:"
  @echo "  README.md"
  @echo "  AGENTS.md"
  @echo "  .cursor/rules/*"
  @echo "  docs/spec.md"
  @echo "  docs/implementation-plan.md"
  @echo "  docs/tasks.md"
  @echo "  prompts/*"
  @echo "Application scaffold:"
  @echo "  package.json, vite.config.ts, src/*"
  @echo "  src-tauri/Cargo.toml, src-tauri/tauri.conf.json"

benchmark-evidence:
  pwsh -NoLogo -NoProfile -File scripts/benchmark-evidence-scaffold.ps1

rust-audit:
  cargo audit --file src-tauri/Cargo.lock

rust-deny:
  cargo deny --manifest-path src-tauri/Cargo.toml check

rust-deps:
  just rust-audit
  just rust-deny

rc-signoff:
  pnpm release:rc-signoff

bundle-report:
  pnpm release:bundle-report

notes:
  @echo "Run app: pnpm tauri dev"
  @echo "Lane 1 (compile + unit): pnpm smoke  (or: just smoke)"
  @echo "Lane 2 (CI-parity: smoke + Promptfoo + mock Playwright): pnpm verify  (or: just verify)"
  @echo "Lane 2 only (Playwright): pnpm test:automation  (alias: pnpm test:acceptance; or: just automation-test)"
  @echo "Lane 3 (real Tauri + services): docs/runtime-bringup.md, scripts/runtime-b02-report.ps1"
  @echo "Benchmark row scaffold (after lane 3): pnpm benchmark:evidence (or: just benchmark-evidence)"
  @echo "Rust deps (audit + deny): pnpm rust:deps (or: just rust-deps); policy: docs/rust-dependency-security.md"
  @echo "Verification model: docs/verification-lanes.md"
  @echo "Observability config JSON: pnpm observability:report (or: just observability-report); env list: pnpm observability:check"
  @echo "Prompt eval: just promptfoo-eval"
  @echo "RC / release readiness: docs/release-readiness.md; one-shot: pnpm release:rc-signoff (or: just rc-signoff)"
  @echo "Bundle artifact JSON: pnpm release:bundle-report (after pnpm tauri build; or: just bundle-report)"
  @echo "Next: continue from current milestone state in docs/tasks.md"
