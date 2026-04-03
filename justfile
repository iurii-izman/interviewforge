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
  @echo "After pnpm install, use: pnpm tauri dev"
  @echo "Next: Milestone 3 — SQLite + repositories (docs/tasks.md)"
