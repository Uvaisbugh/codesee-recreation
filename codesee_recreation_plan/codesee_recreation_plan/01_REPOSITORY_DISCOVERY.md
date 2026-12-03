# 01 — Host Repository Discovery and Project Isolation

## Objective

Before implementation, determine how to add a new CodeSee-inspired application inside the current repository without assuming its structure or destabilising existing CodeAtlas work.

## Mandatory discovery

Inspect and report:

### Repository layout
- Root directories and workspace/monorepo conventions.
- Existing applications and packages.
- Rust workspace and crate boundaries.
- Frontend applications, route conventions and design system.
- Existing desktop shell and Tauri configuration.
- Build, lint, type-check and test commands.
- CI workflows and release packaging.
- Documentation conventions.

### Existing capabilities
Search for and trace actual implementations of:
- repository discovery and filesystem access;
- file filtering and ignore rules;
- language detection;
- Tree-sitter parser setup and grammar versions;
- AST traversal and symbol extraction;
- import/reference extraction;
- graph models and graph traversal;
- React Flow or other graph renderer;
- SQLite schema, migrations and repositories;
- Git status, history and diff support;
- background tasks, cancellation and progress;
- search and indexing;
- telemetry or network calls;
- security/path validation.

For each capability, classify:
- reusable as-is;
- reusable after an adapter;
- not reusable;
- unclear / needs a spike.

Include exact file paths and relevant symbols. Do not infer implementation from filenames alone.

## Project placement decision

Choose one location based on existing conventions:
1. `apps/codesee-recreation/`
2. `projects/codesee-recreation/`
3. `codesee-recreation/`

Record why the chosen location is correct.

## Isolation requirements

- New app has a distinct identity and app-level configuration.
- Existing application commands continue to work.
- No renaming or replacing existing application entry points.
- No destructive database migration against existing user data.
- Shared code must be consumed through stable module/crate/package boundaries.
- New database tables use a clear namespace or a separate database file, according to existing architecture.
- New feature flags must default safely.
- Add regression checks for existing app workflows.

## Deliverables

Create:
- `HOST_REPOSITORY_FINDINGS.md`
- `PROJECT_PLACEMENT_DECISION.md`
- `REUSE_AND_ADAPTER_MATRIX.md`
- `BASELINE_TEST_RESULTS.md`

## Gate

Do not start feature implementation until:
- actual project placement is approved;
- app isolation is documented;
- existing build/test commands are known;
- shared code reuse is evidenced;
- baseline tests have been run or failures recorded.
