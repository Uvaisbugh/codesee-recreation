# Project Status

**Status:** IN PROGRESS  
**Current phase:** Phase 2 — Real indexing and canonical graph (COMPLETE; ready for Phase 3)  
**Project path:** `apps/codesee-recreation/` (with `crates/codesee-core/` and `packages/shared-types/`)  
**Last updated:** 2026-12-03

## Phase gates

- [x] Phase 0 — Discovery and baseline
- [x] Phase 1 — New app foundation
- [x] Phase 2 — Real indexing and canonical graph
- [ ] Phase 3 — Automatic maps and exploration
- [ ] Phase 4 — Custom maps and tours
- [ ] Phase 5 — Git change maps
- [ ] Phase 6 — Impact analysis
- [ ] Phase 7 — Documentation and AI
- [ ] Phase 8 — Hardening and release

## Feature status

| Feature | Status | Evidence / issue |
|---|---|---|
| Repository management | PHASE 1 COMPLETE | `crates/codesee-core/src/db.rs`, `apps/codesee-recreation/src-tauri/src/lib.rs`, `apps/codesee-recreation/src/App.tsx` |
| Indexing & canonical graph | PHASE 2 COMPLETE | `crates/codesee-core/src/scanner.rs`, `parser_ts.rs`, `indexer.rs`, `db.rs` (schema v2) |
| Automatic maps | NOT STARTED | Planned for Phase 3 |
| Dependency explorer | NOT STARTED | Planned for Phase 3 |
| Source inspector | NOT STARTED | Planned for Phase 3 |
| Custom maps | NOT STARTED | Planned for Phase 4 |
| Onboarding tours | NOT STARTED | Planned for Phase 4 |
| Git change maps | NOT STARTED | Planned for Phase 5 |
| Impact analysis | NOT STARTED | Planned for Phase 6 |
| Architecture annotations | NOT STARTED | Planned for Phase 7 |
| AI assistant | NOT STARTED | Planned for Phase 7 (optional) |
| Security review | IN PROGRESS | Path traversal, symlink containment, `.gitignore` + exclusion rules in `path_guard.rs` & `scanner.rs` |
| Performance benchmarks | NOT STARTED | Planned for Phase 8 |

## Latest verified checks

| Check | Command | Result | Date |
|---|---|---|---|
| Frontend typecheck | `pnpm.cmd run typecheck` | PASS (`packages/shared-types`, `apps/codesee-recreation`) | 2026-12-03 |
| Frontend build | `pnpm.cmd run build` | PASS (`vite build` 33 modules) | 2026-12-03 |
| Rust workspace tests | `cargo test --workspace` | PASS (`codesee-core`: 7 passed, 0 failed; `codesee-recreation-desktop` compiled) | 2026-12-03 |

## Blockers
- None. Ready to begin Phase 3 (Automatic maps, graph canvas, filters/search, expand/collapse, and source inspector).

## Rules
- Update this file after every phase.
- Link evidence: test output, commit, PR, screenshot or issue.
- Never mark a feature complete based only on UI presence.
- Record known limitations and regressions explicitly.
