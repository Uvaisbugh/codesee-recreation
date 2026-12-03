# 06 — Analysis and Graph Engine

## Goal

Produce a useful, bounded, evidence-backed model of a repository. Do not promise complete runtime understanding from static parsing.

## Indexing pipeline

1. Canonicalise repository root.
2. Validate root and symlink policy.
3. Load ignore rules (`.gitignore` plus product exclusions).
4. Enumerate files with size/count limits.
5. Detect language and file type.
6. Hash files and compare with prior snapshot.
7. Parse changed files with versioned adapters.
8. Extract symbols and candidate relationships.
9. Resolve imports/references where supported.
10. Enrich with framework-specific adapters.
11. Create typed graph entities and evidence.
12. Validate edges and graph invariants.
13. Persist snapshot transactionally.
14. Publish snapshot and refresh map projections.

## Parser adapter contract

Each language adapter should expose:
- language identifier and supported version;
- file eligibility;
- parse operation;
- symbol extraction;
- relationship extraction;
- diagnostics;
- source ranges;
- capability declarations;
- cancellation and resource limits.

Adapters must not silently claim support for unsupported syntax.

## Relationship taxonomy

Initial types:
- `contains`
- `imports`
- `exports`
- `calls`
- `references`
- `extends`
- `implements`
- `instantiates`
- `tests`
- `depends_on`
- `routes_to` (framework adapter)
- `registers` (framework adapter)
- `annotated_by`

Use a strict enum or equivalent schema. Avoid free-form edge labels in the canonical graph.

## Support levels

- `proven_static`: directly established by parsed syntax or exact symbol resolution.
- `resolved_static`: resolved through project/module semantics with documented rules.
- `framework_derived`: derived by a known framework adapter.
- `heuristic`: candidate only; must be visually distinguished.
- `user_asserted`: manually added by a user.
- `ai_suggested`: never canonical until user confirms.

Do not use one numeric confidence score as a substitute for explaining evidence type.

## Graph queries

Required operations:
- direct neighbours by direction and edge type;
- bounded breadth-first traversal;
- shortest explainable path between entities;
- cycle detection;
- module aggregation;
- subgraph extraction;
- reverse dependency lookup;
- changed-entity projection;
- test candidate lookup.

All traversals need depth/node limits, cancellation and predictable ordering.

## Map projection

The visual map is a projection of the canonical graph:
- select scope (repository/module/path/search result);
- aggregate low-level entities;
- apply filters;
- cap visible nodes/edges;
- preserve important paths;
- expand on demand;
- maintain stable entity-to-render-node mapping.

Avoid rendering every function and every edge in a large repository at once.

## Incremental analysis

- Use file hashes and metadata as hints, not sole correctness guarantees.
- Reparse changed files.
- Invalidate relationships that originate from or target changed entities.
- Re-resolve dependants when exported symbols or module boundaries change.
- Handle rename/delete operations.
- Reconcile a periodic full scan.
- Keep the last valid snapshot available if an incremental job fails.

## Language strategy

Start with languages already supported by the host repository. Add adapters based on real demand and test fixtures.

Potential first-class adapters:
- TypeScript/JavaScript;
- Python;
- Rust.

Framework-specific enrichment should be separate from language parsing, e.g. React/Next.js, Node.js, Django, Flask and FastAPI.

## Test fixtures

Maintain realistic fixture repositories with:
- nested modules;
- aliases and re-exports;
- circular imports;
- dynamic imports;
- generated files;
- ignored directories;
- symlinks;
- malformed syntax;
- duplicate symbol names;
- monorepos/workspaces;
- framework routing and dependency injection patterns.

Every extracted edge type must have positive, negative and ambiguity fixtures.
