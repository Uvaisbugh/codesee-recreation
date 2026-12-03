# 04 — System Architecture

## Architecture decision process

This is a target architecture, not permission to replace working host-repository components. Antigravity must map the target to actual existing modules and propose the smallest safe delta.

## Logical subsystems

### Desktop shell
Responsibilities:
- app lifecycle;
- secure window configuration;
- filesystem access through validated commands;
- native editor launching;
- safe IPC;
- packaging and updates.

### Application UI
Responsibilities:
- navigation and workspace;
- graph canvas and map editing;
- inspector;
- search;
- tours;
- Git change views;
- diagnostics and settings.

### Application service layer
Responsibilities:
- repository lifecycle;
- indexing orchestration;
- map and tour commands;
- graph queries;
- Git comparison;
- impact analysis;
- persistence transactions.

### Repository analysis engine
Responsibilities:
- filesystem traversal;
- ignore and exclusion rules;
- language detection;
- parsing;
- symbol extraction;
- relationship extraction;
- module inference;
- incremental invalidation.

### Canonical graph service
Responsibilities:
- typed entities and relationships;
- graph validation;
- path queries;
- upstream/downstream traversal;
- cycle detection;
- graph projections for UI.

### Persistence
Responsibilities:
- repositories;
- snapshots;
- file and symbol indexes;
- canonical graph;
- maps and layouts;
- tours and progress;
- Git metadata;
- annotations;
- analysis evidence.

### Optional AI adapter
Responsibilities:
- retrieve evidence;
- construct bounded context;
- call explicitly configured provider;
- return structured answers with citations;
- enforce privacy and consent settings.

AI is not a required runtime dependency for core product functionality.

## Data flow

1. User adds a repository.
2. Desktop shell validates and grants scoped access.
3. Index orchestrator creates a snapshot job.
4. File scanner applies ignore/exclusion rules.
5. Language detector selects parser adapters.
6. Parser adapters emit files, symbols and candidate relationships.
7. Semantic adapters enrich supported relationships.
8. Graph validator normalises and validates evidence.
9. Persistence commits a completed or partial snapshot transactionally.
10. Map projection creates a bounded visual subgraph.
11. UI renders the map and requests further expansion on demand.

## Concurrency and cancellation

- Index jobs run outside the UI thread.
- Jobs expose progress and structured diagnostics.
- Cancellation is cooperative and leaves the last valid snapshot intact.
- Concurrent indexing of the same repository must be deduplicated or explicitly serialised.
- A failed new snapshot must not corrupt the previous successful snapshot.

## IPC contracts

- Use typed request/response contracts.
- Validate all arguments at the native boundary.
- Avoid arbitrary filesystem path access from the frontend.
- Return structured error codes and safe messages.
- Include request/job IDs for progress and cancellation.
- Version contracts where frontend/backend may be upgraded independently.

## Deployment topology

Initial release:
- single-user desktop application;
- local filesystem;
- local persistence;
- optional external editor;
- optional AI provider only after explicit opt-in.

No server is required for the core product.
