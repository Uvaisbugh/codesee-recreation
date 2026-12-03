# 10 — Implementation Roadmap

## Delivery strategy

Build complete vertical slices. Do not build all database tables first and leave them disconnected from the UI. Do not create a visual prototype that has no real repository data.

### Phase 0 — Discovery and baseline
Deliver:
- host repository audit;
- project placement and isolation decision;
- CodeSee evidence register;
- reuse/adaptor matrix;
- baseline build/test report;
- proposed architecture and risks.

Exit gate: architecture approved and host application regression baseline recorded.

### Phase 1 — New app foundation
Deliver:
- new app entry point;
- navigation shell;
- repository lifecycle;
- scoped filesystem access;
- database namespace and migrations;
- diagnostics/progress infrastructure.

Exit gate: new app opens, adds a repository, persists it and does not disrupt host app.

### Phase 2 — Real indexing and canonical graph
Deliver:
- scanner and ignore rules;
- language detection;
- parser adapters for supported languages;
- file/symbol/module entities;
- typed graph and evidence;
- snapshot publication and incremental updates.

Exit gate: fixture repository yields deterministic, inspectable graph entities and evidence.

### Phase 3 — Automatic maps and exploration
Deliver:
- map projection;
- graph canvas;
- filters/search;
- expand/collapse;
- inspector;
- source navigation;
- map persistence.

Exit gate: first-time developer can index and explore a real repository.

### Phase 4 — Custom maps and tours
Deliver:
- map editing and CRUD;
- stable entity references;
- tour creation and playback;
- progress persistence;
- stale-reference repair.

Exit gate: complete onboarding journey works after restart.

### Phase 5 — Git change maps
Deliver:
- ref selector;
- diff classification;
- changed-file overlay;
- module aggregation;
- diff inspector.

Exit gate: branch comparison maps correctly to indexed entities.

### Phase 6 — Impact analysis
Deliver:
- reverse dependency traversal;
- path explanations;
- test candidates;
- risk/support classification;
- persisted impact reports.

Exit gate: reproducible report with evidence and limitations.

### Phase 7 — Documentation and AI
Deliver:
- annotations;
- export;
- stale documentation detection;
- optional retrieval-grounded assistant.

Exit gate: user-authored knowledge survives indexing; AI answers cite evidence and respects privacy.

### Phase 8 — Hardening and release
Deliver:
- security review;
- performance benchmarks;
- regression suite;
- clean install/upgrade;
- documentation and release notes.

Exit gate: all release blockers closed or explicitly accepted.

## Priority policy

P0: repository lifecycle, indexing, canonical graph, automatic maps, dependency explorer, source inspector.

P1: custom maps, tours, Git change maps, impact analysis, annotations.

P2: advanced language semantics, AI assistant, collaboration and integrations.

## Scope control

If a phase slips:
- preserve correctness and security;
- reduce breadth, not evidence quality;
- defer advanced language adapters;
- do not replace real analysis with mock data;
- do not mark incomplete features as complete.
