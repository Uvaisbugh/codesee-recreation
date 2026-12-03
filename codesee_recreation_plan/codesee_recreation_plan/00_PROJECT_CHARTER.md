# 00 — Project Charter

## 1. Product vision

Build a desktop-first codebase understanding product inspired by the core experience of CodeSee: turn a software repository into a navigable visual model that helps developers understand how the system is organised, how parts relate, and where to begin exploring.

The recreation should be more finely engineered than a superficial visual clone. It must provide:
- reliable repository indexing;
- evidence-backed relationships;
- fast, interactive maps;
- source-level navigation;
- guided onboarding;
- Git-aware change views;
- explainable impact analysis;
- persistent, user-editable architecture knowledge;
- local-first privacy and predictable operation.

## 2. Product positioning

**Category:** Developer productivity / codebase visualization / software architecture intelligence.

**Primary user:** Software engineer joining, maintaining, reviewing or refactoring a medium-to-large codebase.

**Secondary users:** Tech leads, architects, engineering managers, maintainers and open-source contributors.

**Core promise:** “Understand an unfamiliar codebase visually, then trace every important explanation back to source code.”

## 3. Product principles

1. **Evidence before explanation.** A graph edge must be supported by parser output, a language server, Git data or explicit user annotation.
2. **Map is a view, not the database.** The canonical repository model is independent of React Flow or any visualization library.
3. **Progressive disclosure.** Start with a useful high-level map; reveal files and symbols on demand.
4. **Local-first by default.** Repository source remains on the user's machine unless the user explicitly enables a remote integration.
5. **Deterministic core.** AI can explain or propose; deterministic analysis owns canonical facts.
6. **Respect the repository.** Indexing is read-only and must not execute project code.
7. **Incremental and cancellable.** Users can see progress, cancel work and avoid full rescans when possible.
8. **Honest uncertainty.** Dynamic behaviour that static analysis cannot prove must be labelled as unknown or inferred.
9. **Useful empty states.** Unsupported languages and incomplete analysis must fail gracefully and explain limitations.
10. **No fake completeness.** A UI action is not complete until persistence, errors, tests and recovery work.

## 4. Goals

### Release 1 — Core parity
- Add/open/close a local repository.
- Detect language and project structure.
- Index files, directories, modules and supported symbols.
- Generate automatic architecture maps.
- Explore and filter graph nodes and typed edges.
- Inspect source files and symbols.
- Save, duplicate, rename and delete custom maps.
- Persist graph snapshots and map layouts.
- Search repository entities.

### Release 2 — Developer workflow
- Guided onboarding tours.
- Git branch/commit comparison.
- Changed-file and changed-module map overlays.
- Architecture annotations and notes.
- Export/shareable local artefacts.

### Release 3 — Advanced intelligence
- Evidence-backed change impact analysis.
- Test relationship discovery.
- AI-assisted repository Q&A with citations to indexed source.
- More language/framework adapters.
- Optional team collaboration if a concrete need is validated.

## 5. Non-goals for initial release

- Reimplementing a full IDE.
- Replacing Git clients.
- Executing builds, tests or repository scripts automatically.
- Cloud-hosted source-code indexing.
- Real-time multi-user collaboration.
- Full runtime call-graph reconstruction.
- Claiming exact semantic accuracy for dynamic languages.
- Copying CodeSee branding, visual assets, source code or private implementation details.

## 6. Product boundaries

This is a new application/project within the host repository. It must have:
- its own app entry point and route/window;
- its own domain modules and persistence namespace;
- explicit shared-package dependencies;
- independent build/test commands where repository conventions allow;
- no destructive edits to the existing CodeAtlas application.

During repository discovery, decide whether shared Rust crates, UI components, parsing adapters or SQLite utilities can be safely reused. Do not couple the new project to internal APIs without a written interface and tests.

## 7. Success metrics

Track measurable outcomes rather than vanity feature counts:
- time from repository open to first usable map;
- indexing throughput and peak memory on benchmark repositories;
- map interaction frame responsiveness;
- percentage of displayed edges with traceable evidence;
- source navigation success rate;
- incremental re-index time after a small edit;
- tour completion and successful resume;
- zero data loss across restart and schema migration;
- zero unexpected source-code network transmission;
- critical workflow end-to-end test pass rate.

Set numerical targets only after measuring the current baseline and defining benchmark hardware/repositories.
