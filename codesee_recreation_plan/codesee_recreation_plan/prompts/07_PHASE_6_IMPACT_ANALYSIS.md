# Antigravity Prompt 07 — Phase 6: Evidence-Backed Impact Analysis

Implement deterministic impact analysis.

Inputs:
- changed file;
- changed symbol where supported;
- changed module;
- Git ChangeSet.

Outputs:
- direct dependants;
- bounded transitive candidates;
- affected modules;
- related test candidates;
- dependency paths;
- evidence and source ranges;
- support level and uncertainty;
- snapshot and algorithm version.

Distinguish:
- direct impact;
- transitive candidate;
- heuristic candidate;
- unsupported dynamic relationship.

Never claim a runtime failure is certain from a static dependency alone.

Test cycles, depth limits, duplicate paths, dynamic imports, unresolved symbols and missing evidence. Persist reports reproducibly. Update docs and STATUS.md.
