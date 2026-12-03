# Antigravity Prompt 06 — Phase 5: Git Change Maps

Extend verified Git infrastructure.

Implement:
- base and target ref selection;
- working tree state visibility;
- added/modified/deleted/renamed file classification;
- diff preview;
- changed-file and changed-module overlays;
- mapping changed entities to canonical graph entities;
- handling missing refs and shallow clones;
- cancellation and diagnostics.

Use safe process/library APIs. Never concatenate user-controlled values into shell commands. Do not run hooks or scripts.

Test branches, commits, dirty working tree, rename, delete, binary file, missing ref and shallow clone.

Do not label churn as risk without evidence. Update docs and STATUS.md.
