# 07 — Feature Specifications and Acceptance Criteria

## F01 — Repository management (P0)

Requirements:
- add local repository;
- validate directory;
- list recent repositories;
- reopen and remove from recent list;
- configure exclusions;
- display Git branch and indexing status.

Acceptance:
- invalid paths are rejected safely;
- no source file is modified;
- reopening restores prior state;
- duplicate canonical paths do not create accidental duplicate repositories.

## F02 — Automatic codebase map (P0)

Requirements:
- generate an initial high-level map;
- group by module/directory;
- show typed connections;
- expand/collapse;
- search and filter;
- fit/zoom/pan;
- persist layout.

Acceptance:
- map nodes resolve to canonical entities;
- edge inspector shows evidence;
- layout survives restart;
- large repositories use bounded projections.

## F03 — Dependency explorer (P0)

Requirements:
- upstream/downstream navigation;
- edge filters;
- path between nodes;
- cycles;
- external/internal distinction.

Acceptance:
- results are deterministic for a fixed snapshot;
- every result has a support level;
- traversal limits prevent UI freezes.

## F04 — Source inspector (P0)

Requirements:
- file preview;
- symbol details;
- exact line navigation;
- open in configured editor;
- stale path handling.

Acceptance:
- path is contained within the repository unless the user explicitly follows an external dependency;
- line range is valid or clearly marked stale.

## F05 — Custom maps (P0/P1)

Requirements:
- create from current selection;
- add/remove entities;
- pin and arrange nodes;
- save, rename, duplicate and delete;
- preserve filters and viewport.

Acceptance:
- custom layout never mutates canonical graph data;
- map survives snapshot refresh with stale-item warnings.

## F06 — Guided tours (P1)

Requirements:
- ordered steps;
- explanations;
- map focus;
- source links;
- resume progress;
- edit/duplicate.

Acceptance:
- deleted entities show a repair prompt;
- progress survives restart;
- tours do not depend on a transient graph node ID.

## F07 — Git change maps (P1)

Requirements:
- compare refs;
- classify added/modified/deleted/renamed files;
- map overlay;
- module grouping;
- diff preview.

Acceptance:
- dirty working-tree state is explicit;
- missing refs and shallow clones are handled;
- Git operations are read-only.

## F08 — Impact analysis (P1)

Requirements:
- changed file/symbol input;
- reverse dependency traversal;
- impacted module/test candidates;
- evidence paths;
- direct/transitive distinction.

Acceptance:
- report records snapshot and algorithm version;
- no claim of guaranteed runtime breakage;
- uncertain/dynamic edges are labelled.

## F09 — Architecture notes (P1)

Requirements:
- annotate entities and maps;
- Markdown content;
- stale reference detection;
- export.

Acceptance:
- annotations persist through re-index;
- user text is never overwritten by generated content.

## F10 — AI repository assistant (P2)

Requirements:
- optional provider configuration;
- retrieval from indexed evidence;
- citations to paths/lines;
- explicit user consent;
- no automatic source upload.

Acceptance:
- answer can return “insufficient evidence”;
- citations resolve to current snapshot;
- AI cannot mutate canonical graph or execute tools without a separate explicit permission flow.
