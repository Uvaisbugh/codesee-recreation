# 11 — Decisions and Open Questions

Antigravity must answer these using repository evidence, not assumptions.

## Required decisions

1. Where should the new app live in this repository?
2. Is this repository a monorepo, multi-app repository or single app?
3. Which existing Rust crates can be reused without coupling?
4. Which frontend packages/design tokens can be shared?
5. Is there an existing graph model? What are its semantics?
6. Is Tree-sitter already integrated? Which grammars and versions?
7. Is there a symbol resolver or only syntax extraction?
8. What SQLite strategy is already used?
9. Is the existing database shared or app-specific?
10. What Git library/API is used?
11. What background task and cancellation mechanism exists?
12. What desktop permission model is configured?
13. What test and packaging commands work today?
14. What existing features must remain backward-compatible?

## Product decisions requiring validation

- Which historical CodeSee capabilities can be evidenced from public sources?
- Which capabilities are explicitly part of first-release parity?
- Which languages are supported at launch?
- What is the initial benchmark repository set?
- Is AI required for launch? Default answer: no.
- Is export required for launch? Decide based on implementation cost.
- Is collaboration in scope? Default answer: no.
- What is the exact definition of “map” in the product: generated architecture view, editable curated view, or both? Recommended: both, backed by one canonical graph.

## Decision record format

For every significant decision record:
- ID;
- date;
- context;
- options;
- decision;
- rationale;
- trade-offs;
- affected modules;
- migration/rollback implications.
