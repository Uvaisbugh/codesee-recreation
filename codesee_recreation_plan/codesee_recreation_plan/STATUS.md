# Project Status

**Status:** IN PROGRESS  
**Current phase:** Phase 5 — Git change maps (COMPLETE; ready for Phase 6)  
**Project path:** `apps/codesee-recreation/` (with `crates/codesee-core/` and `packages/shared-types/`)  
**Last updated:** 2026-12-04

## Phase gates

- [x] Phase 0 — Discovery and baseline
- [x] Phase 1 — New app foundation
- [x] Phase 2 — Real indexing and canonical graph
- [x] Phase 3 — Automatic maps and exploration
- [x] Phase 4 — Custom maps and tours
- [x] Phase 5 — Git change maps
- [ ] Phase 6 — Impact analysis
- [ ] Phase 7 — Documentation and AI
- [ ] Phase 8 — Hardening and release

## Feature status

| Feature | Status | Evidence / issue |
|---|---|---|
| Repository management | PHASE 1 COMPLETE | `crates/codesee-core/src/db.rs`, `apps/codesee-recreation/src-tauri/src/lib.rs`, `apps/codesee-recreation/src/App.tsx` |
| Indexing & canonical graph | PHASE 2 COMPLETE | `crates/codesee-core/src/scanner.rs`, `parser_ts.rs`, `indexer.rs`, `db.rs` (schema v2) |
| Automatic maps | PHASE 3 COMPLETE | `crates/codesee-core/src/graph_query.rs`, `apps/codesee-recreation/src/MapWorkspace.tsx` (`@xyflow/react`) |
| Dependency explorer | PHASE 3 COMPLETE | Progressive module/file expansion, search, relationship/support filters, neighbor lookup |
| Source inspector | PHASE 3 COMPLETE | `read_scoped_source`, line-highlighted preview, `open_in_editor` |
| Custom maps | PHASE 4 COMPLETE | Rename, duplicate, update layout, filter/viewport persistence, stable-key items, stale detection |
| Onboarding tours | PHASE 4 COMPLETE | `tours`, `tour_steps`, `tour_progress` (schema v4), `TourPanel.tsx`, playback, resume, stale-step repair |
| Git change maps | PHASE 5 COMPLETE | `crates/codesee-core/src/git_diff.rs`, `GitChangesPanel.tsx`, ref selector, dirty tree, rename/delete/binary/shallow handling |
| Impact analysis | NOT STARTED | Planned for Phase 6 |
| Architecture annotations | NOT STARTED | Planned for Phase 7 |
| AI assistant | NOT STARTED | Planned for Phase 7 (optional) |
| Security review | IN PROGRESS | Safe Git argument-array invocation (`core.hooksPath` nullified), ref validation, path traversal guard |
| Performance benchmarks | NOT STARTED | Planned for Phase 8 |

## Latest verified checks

| Check | Command | Result | Date |
|---|---|---|---|
| Frontend typecheck | `pnpm.cmd run typecheck` | PASS (`packages/shared-types`, `apps/codesee-recreation`) | 2026-12-04 |
| Frontend build | `pnpm.cmd run build` | PASS (`vite build` 58 modules) | 2026-12-04 |
| Rust workspace tests | `cargo test --workspace` | PASS (`codesee-core`: 10 passed, 0 failed; `codesee-recreation-desktop` compiled) | 2026-12-04 |

## Blockers
- None. Ready to begin Phase 6 (Impact analysis: reverse dependency traversal, path explanations, test candidates, risk/support classification, persisted impact reports).

## Rules
- Update this file after every phase.
- Link evidence: test output, commit, PR, screenshot or issue.
- Never mark a feature complete based only on UI presence.
- Record known limitations and regressions explicitly.
