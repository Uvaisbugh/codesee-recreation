# Antigravity Prompt 03 — Phase 2: Real Indexing and Canonical Graph

Implement repository scanning, parsing and graph creation using the approved architecture.

Requirements:
- safe filesystem scanner;
- `.gitignore` and product exclusions;
- file size/count limits;
- language detection;
- reuse verified parser adapters;
- extract file, symbol and module entities;
- extract typed relationships only when supported;
- evidence records with source locations;
- explicit support levels;
- graph validation;
- transactional snapshot publication;
- cancellation and progress;
- incremental invalidation;
- last-good snapshot retention.

Do not execute repository code, build scripts or Git hooks.

Create realistic fixture repositories and positive/negative/ambiguous tests for every relationship type.

Do not use LLM output to create canonical graph facts.

Acceptance:
- index a real local fixture;
- inspect graph entities and evidence;
- repeat indexing deterministically;
- modify one file and verify incremental update;
- cancel indexing safely;
- simulate failure and verify prior snapshot remains valid.

Update all relevant docs and STATUS.md. Do not start Phase 3 until tests pass.
