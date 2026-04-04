# InterviewForge Preflight Checklist

## Workstation

- [ ] repo opened from `C:\dev\interviewforge`
- [ ] project not stored in OneDrive
- [ ] PowerShell working
- [ ] Git working

## Toolchain

- [ ] Rust stable MSVC installed
- [ ] Node.js LTS installed
- [ ] pnpm available
- [ ] Cursor installed

## Cursor Control Plane

- [ ] `AGENTS.md` present
- [ ] `.cursor/rules/*` present
- [ ] `.cursor/mcp.json` present
- [ ] Run `pnpm mcp:precheck`; read [`docs/mcp-setup.md`](mcp-setup.md) onboarding tiers; optional `.cursor/mcp.local.json` from [`docs/mcp-local-recipes.md`](mcp-local-recipes.md) if GitHub MCP needed
- [ ] `docs/spec.md` present
- [ ] `docs/tasks.md` present
- [ ] `docs/implementation-plan.md` present

## Architecture Decisions

- [ ] Windows-first
- [ ] Russian-first MVP
- [ ] LiteLLM from start
- [ ] Deepgram primary STT
- [ ] loopback-first audio path
- [ ] no stealth functionality

## Bootstrap Readiness

- [ ] Cursor prompt for bootstrap prepared
- [ ] prompts folder preserved
- [ ] fixtures folder preserved
- [ ] reference docs preserved

## Done Condition

- [ ] setup phase complete
- [ ] safe to begin repository bootstrap in Cursor
- [ ] optional: `pnpm smoke` passes (see `docs/smoke-checks.md`)
