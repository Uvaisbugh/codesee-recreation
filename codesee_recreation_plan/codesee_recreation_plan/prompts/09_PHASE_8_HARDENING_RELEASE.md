# Antigravity Prompt 09 — Phase 8: Security, Performance and Release Gate

Perform a release-grade audit of the new application and host repository.

Security:
- path traversal and symlink escape;
- parser resource exhaustion;
- unsafe file handling;
- shell/process injection;
- Tauri capabilities and IPC;
- SQLite integrity;
- secret leakage;
- Markdown rendering;
- unexpected network traffic;
- AI context transmission.

Performance:
- representative small/medium/large repositories;
- scan and parse throughput;
- peak memory;
- snapshot write;
- incremental update;
- graph query;
- first map render;
- search;
- pan/zoom responsiveness.

Release:
- host regression suite;
- new app unit/integration/E2E;
- migrations;
- clean install;
- upgrade with existing data;
- uninstall/reinstall;
- crash recovery;
- packaging/signing where supported;
- release notes and known limitations.

Report exact commands, environment and outputs. Do not hide or suppress failures. Fix confirmed defects and rerun tests. Produce a release-readiness report with blockers, accepted risks and evidence. Update STATUS.md.
