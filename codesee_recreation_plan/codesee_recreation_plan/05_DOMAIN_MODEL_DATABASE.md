# 05 — Domain Model and Database

## Modelling principles

- Canonical code entities are separate from visual nodes.
- Relationships are typed and evidence-backed.
- Every analysis result belongs to a repository snapshot.
- Maps are user-owned views over one or more snapshots.
- Tours refer to stable entity identifiers where possible and record stale references.
- User annotations survive re-indexing.

## Core entities

### Repository
- `id`
- `canonical_path`
- `display_name`
- `created_at`
- `last_opened_at`
- `settings_json`
- `status`

### Snapshot
- `id`
- `repository_id`
- `created_at`
- `analysis_version`
- `git_ref`
- `content_fingerprint`
- `status` (`running`, `complete`, `partial`, `failed`, `cancelled`)
- `diagnostics_json`

### FileEntity
- `id`
- `snapshot_id`
- `relative_path`
- `language`
- `file_kind`
- `content_hash`
- `size_bytes`
- `mtime`
- `parse_status`

### SymbolEntity
- `id`
- `snapshot_id`
- `file_id`
- `stable_key`
- `name`
- `qualified_name`
- `kind`
- `start_line`
- `start_column`
- `end_line`
- `end_column`
- `signature`
- `visibility`

### ModuleEntity
- `id`
- `snapshot_id`
- `stable_key`
- `name`
- `module_kind`
- `root_path`
- `description`

### GraphNode
- `id`
- `snapshot_id`
- `entity_type`
- `entity_id`
- `attributes_json`

### GraphEdge
- `id`
- `snapshot_id`
- `source_node_id`
- `target_node_id`
- `relationship_type`
- `evidence_id`
- `support_level`
- `confidence`
- `attributes_json`

### Evidence
- `id`
- `snapshot_id`
- `evidence_kind`
- `file_id`
- `start_line`
- `end_line`
- `extractor_id`
- `extractor_version`
- `details_json`

### CodeMap
- `id`
- `repository_id`
- `name`
- `description`
- `created_at`
- `updated_at`
- `snapshot_id`
- `map_config_json`

### MapItem
- `id`
- `map_id`
- `entity_type`
- `entity_id`
- `position_x`
- `position_y`
- `collapsed`
- `style_json`
- `pinned`

### Tour
- `id`
- `repository_id`
- `name`
- `description`
- `created_at`
- `updated_at`

### TourStep
- `id`
- `tour_id`
- `position`
- `entity_type`
- `entity_id`
- `title`
- `content_markdown`
- `source_reference_json`

### TourProgress
- `id`
- `tour_id`
- `last_step_id`
- `completed_steps_json`
- `updated_at`

### GitReference / ChangeSet / ChangeItem
Represent local Git references and comparison results without duplicating the repository's Git object database.

### Annotation
- `id`
- `repository_id`
- `entity_type`
- `entity_stable_key`
- `title`
- `body_markdown`
- `created_at`
- `updated_at`
- `author_kind` (`user`, `assistant_draft`)

### ImpactReport / ImpactItem
Store snapshot-bound, reproducible impact results and the dependency paths/evidence used to derive them.

## Persistence rules

- Use migrations; never mutate production schema ad hoc.
- Enable foreign keys.
- Index common lookup and traversal columns.
- Use transactions for snapshot publication.
- Do not expose partial snapshots as complete.
- Retain prior successful snapshots according to a configurable retention policy.
- Detect stale map/tour/annotation references.
- Avoid storing full source text unless there is a justified, privacy-reviewed need.
- Use content hashes and relative paths for incremental invalidation.
- Define stable identity strategy for files and symbols; do not rely solely on line numbers.

## Required schema tests

- fresh database creation;
- upgrade from previous schema;
- interrupted migration recovery;
- referential integrity;
- snapshot rollback;
- duplicate repository handling;
- stale entity handling;
- deletion and retention behaviour;
- map/tour persistence across restart.
