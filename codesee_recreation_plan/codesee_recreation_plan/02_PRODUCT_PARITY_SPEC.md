# 02 — CodeSee-Inspired Product Parity Specification

## Scope and research discipline

This is a functional recreation plan based on publicly observable/documented product concepts. CodeSee's commercial product changed over time and its historical features may not all have existed simultaneously. Before asserting exact historical parity, verify each item against archived official documentation, public demos, public repositories and acquisition-era materials.

Do not present a feature as “original CodeSee functionality” unless a source supports it. Maintain a `research/PRODUCT_EVIDENCE.md` file with:
- capability;
- evidence URL;
- date accessed;
- product/version era;
- confidence;
- implementation interpretation;
- unresolved questions.

## Product capability groups

### A. Codebase maps
- Automatically derive a map from repository structure and dependencies.
- Show logical components and their connections.
- Allow pan, zoom, fit-to-view and selection.
- Expand/collapse nodes and groups.
- Search, filter and highlight.
- Save user-created map views.
- Add, remove and reposition map items.
- Persist map layout separately from canonical graph data.
- Display useful map legend and relationship semantics.

### B. Dependency exploration
- Navigate upstream and downstream.
- Filter edge types.
- Inspect relationship evidence.
- Reveal paths between two entities.
- Show circular dependencies.
- Show external packages separately from internal code.
- Support module, file and symbol granularity according to parser capability.

### C. Code navigation
- Open the selected file and line.
- Inspect symbol definitions and references.
- Preview source without executing it.
- Show path, language, module and snapshot.
- Handle deleted/moved files and stale graph data.

### D. Guided codebase tours
- Create a tour from selected map nodes.
- Define ordered stops and explanatory content.
- Attach source references.
- Play, pause, move forward/backward and resume.
- Track completion locally.
- Duplicate and edit tours.
- Generate suggested tour drafts, clearly labelled as suggestions.

### E. Git-aware maps
- Select base and target references.
- Identify added, modified, deleted and renamed files.
- Overlay changes on the map.
- Group changes by module.
- Inspect diffs.
- Show commit metadata and contributors where available.
- Do not equate file churn with risk without evidence.

### F. Architecture knowledge
- Add annotations to nodes, edges or maps.
- Store human-written descriptions.
- Link architecture notes to source entities.
- Identify stale references after a new snapshot.
- Export maps and documentation.

### G. Impact intelligence — CodeAtlas extension
- Trace reverse dependencies from changed entities.
- Identify potentially affected modules and tests.
- Show complete paths and supporting evidence.
- Distinguish direct impact from transitive candidates.
- Explain uncertainty and dynamic-language limitations.

### H. AI assistant — optional extension
- Ask natural-language questions about the repository.
- Retrieve relevant indexed evidence.
- Answer with file path, symbol and line references.
- Suggest maps and tours.
- Never silently write to files or execute commands.
- Never create canonical edges from an LLM response.

## Parity classification

For every capability, record:
- `P0`: required for a credible core product;
- `P1`: required for full workflow parity;
- `P2`: advanced differentiator;
- `NOT_IN_SCOPE`: explicitly deferred.

A parity checklist is maintained in `STATUS.md`.
