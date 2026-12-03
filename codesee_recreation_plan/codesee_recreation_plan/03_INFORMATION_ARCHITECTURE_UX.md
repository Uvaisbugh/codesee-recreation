# 03 — Information Architecture and UX Specification

## UX objective

The application should feel like a focused professional developer tool. The architecture map is the primary workspace, not a dashboard decoration.

## Primary navigation

1. **Overview** — repository summary, indexing state, recent maps and tours.
2. **Maps** — saved maps and map builder.
3. **Explorer** — files, directories, modules and symbols.
4. **Tours** — onboarding guides.
5. **Changes** — Git references, diffs and change maps.
6. **Impact** — impact reports and affected entities.
7. **Search** — global repository search.
8. **Settings** — indexing, privacy, editor, appearance and diagnostics.

Only expose navigation items whose underlying feature is implemented. Disabled future features must be labelled as planned, not made to look functional.

## Main map workspace

### Top bar
- repository selector;
- current branch / Git reference;
- indexed snapshot indicator;
- map title and save state;
- global search;
- indexing status and command palette.

### Left panel
- repository tree;
- module hierarchy;
- map layers and filters;
- saved maps;
- search results.

### Centre canvas
- interactive graph;
- zoom and fit controls;
- minimap only where it helps;
- selection and multi-selection;
- grouping and progressive expansion;
- clear legend for node/edge semantics.

### Right inspector
For a selected node:
- name and entity type;
- path and source location;
- language/module;
- direct dependencies and dependants;
- related symbols;
- annotations;
- actions: open source, expand, trace path, add to map, add to tour.

For a selected edge:
- source and target;
- relationship type;
- evidence and source location;
- confidence/support classification.

### Bottom panel
- diagnostics;
- indexing events;
- graph query/path results;
- errors and warnings;
- optional diff preview.

## Core workflows

### Workflow 1 — First repository
1. Welcome screen.
2. Select local folder.
3. Validate folder and Git status.
4. Explain indexing scope and privacy.
5. Start indexing with progress and cancel.
6. Show summary and first generated map.
7. Let user expand a module or inspect a node.

### Workflow 2 — Explore a dependency
1. Search for a file or symbol.
2. Select result.
3. Focus corresponding map node.
4. Display direct relationships.
5. Expand upstream/downstream.
6. Open source at exact line.
7. Return to map without losing context.

### Workflow 3 — Create an onboarding tour
1. Create tour.
2. Add stops from map nodes.
3. Reorder stops.
4. Add explanation and source references.
5. Preview.
6. Save.
7. Resume later and persist progress.

### Workflow 4 — Review a Git change
1. Select base and target refs.
2. Compute changed files.
3. Overlay changes on map.
4. Inspect changed module and diff.
5. Run impact analysis.
6. Export report if requested.

## Visual design direction

- Dense but readable desktop layout.
- Strong typography hierarchy.
- Neutral surfaces and restrained accent colour.
- Clear graph node and edge semantics.
- No excessive cards, gradients or decorative animation.
- Keyboard-first workflows.
- Accessible focus, contrast and hit targets.
- Dark/light themes only if the host design system supports them cleanly.

## UX quality requirements

- Every asynchronous action has loading, progress, success and failure states.
- Every empty state explains what the user can do next.
- Long operations can be cancelled safely.
- Unsaved changes are not silently discarded.
- Selection and viewport are restored when returning from source inspection.
- Search results identify the entity type and file path.
- Errors include actionable detail without exposing secrets or stack traces unnecessarily.
