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

verify:
  pnpm build
  cargo check --manifest-path src-tauri/Cargo.toml

promptfoo-whoami:
  pnpm exec promptfoo auth whoami

promptfoo-eval:
  pnpm exec promptfoo eval -c promptfooconfig.yaml

observability-check:
  pwsh -NoLogo -NoProfile -File scripts/check-observability.ps1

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

notes:
  @echo "Run app: pnpm tauri dev"
  @echo "Verify build: just verify"
  @echo "Prompt eval: just promptfoo-eval"
  @echo "Next: continue from current milestone state in docs/tasks.md"
