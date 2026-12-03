# Antigravity Prompt 08 — Phase 7: Architecture Documentation and Optional AI

Implement annotations and documentation first:
- annotations on maps/entities;
- Markdown descriptions;
- source links;
- stale reference detection;
- export;
- user content preservation.

Then implement AI as an optional adapter:
- disabled by default;
- explicit provider configuration and consent;
- retrieval from indexed repository evidence;
- answers with path/line citations;
- clear uncertainty;
- redaction of secrets and excluded paths;
- no canonical graph mutation;
- no command execution or file writes without a separate explicit approval workflow.

Test AI-off core functionality. Test unsupported question, insufficient evidence, stale citation, provider failure and privacy opt-out. Update docs and STATUS.md.
