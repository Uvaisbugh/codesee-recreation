# Project Placement Decision

**Decision ID:** DEC-001  
**Date:** 2026-12-02  
**Status:** Approved

## Context

`G:\proworks\Codesee` is a greenfield workspace with no existing host application. Both Rust (`1.99.0`) and Node.js (`v24.20.0`) are available.

## Decision

1. **Placement:** Monorepo layout at `apps/codesee-recreation/` with shared packages under `packages/` and shared Rust crates under `crates/` (as needed).
2. **Application Stack:** Tauri v2 desktop application (Rust backend + React/TypeScript/Vite frontend).
3. **Initial Indexing Target (Phase 2):** TypeScript / JavaScript.

## Rationale

- Matches the `README.md` preferred monorepo layout (`apps/codesee-recreation/`).
- Tauri v2 provides a local-first desktop shell with explicit IPC boundaries, scoped filesystem access, and native SQLite (`rusqlite` bundled) + Tree-sitter integration in Rust without requiring a separate server process.
- Separating domain/graph/persistence into dedicated modules/crates keeps the canonical model independent of the UI.
