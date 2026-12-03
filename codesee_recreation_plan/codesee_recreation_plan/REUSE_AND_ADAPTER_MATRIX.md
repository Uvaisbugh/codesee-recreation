# Reuse and Adapter Matrix

Because `G:\proworks\Codesee` is a greenfield workspace, there are no pre-existing host modules to reuse. All subsystems are introduced cleanly with explicit boundaries:

| Subsystem | Implementation Strategy | Notes |
|---|---|---|
| Desktop shell & IPC | Tauri v2 (`tauri`) | Scoped filesystem access, typed commands |
| Frontend UI | React 19 + TypeScript + Vite | Independent of canonical graph model |
| Persistence | SQLite via `rusqlite` (bundled) | Explicit versioned migrations, foreign keys enabled |
| Background jobs & cancellation | Tokio / Rust async task registry | Job IDs, progress events, cooperative `CancellationToken` |
| Parser adapters (Phase 2) | `tree-sitter` + `tree-sitter-typescript` / `tree-sitter-javascript` | Deterministic syntax & import/export extraction |
| Git integration (Phase 5) | `git2` or `gix` / `git` CLI adapter | Read-only local ref and diff inspection |
