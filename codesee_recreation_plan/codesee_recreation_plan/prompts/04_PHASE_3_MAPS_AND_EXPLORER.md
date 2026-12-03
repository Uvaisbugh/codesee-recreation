# Antigravity Prompt 04 — Phase 3: Automatic Maps and Code Explorer

Build the real CodeSee-inspired mapping workflow on top of the canonical graph.

Implement:
- automatic high-level map projection;
- directory/module grouping;
- typed edge rendering;
- pan, zoom, fit-to-view;
- selection and multi-selection;
- expand/collapse;
- search and filters;
- progressive graph expansion;
- contextual node and edge inspectors;
- source preview and exact line navigation;
- open in configured external editor;
- saved map layouts.

Critical:
- visualization nodes must reference canonical entities;
- React Flow is a rendering layer, not the source of truth;
- map layout must be persisted separately;
- edge inspector must expose evidence and support level;
- large repositories must not render every entity at once;
- no hardcoded demo data in production paths.

Test first-run indexing to map, search to node, node to source, map save/reopen and stale snapshot handling.

Update docs and STATUS.md. Do not start Phase 4 until this workflow is complete.
