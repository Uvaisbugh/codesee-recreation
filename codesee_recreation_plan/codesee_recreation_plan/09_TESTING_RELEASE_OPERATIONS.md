# 09 — Testing, Release and Operations

## Test pyramid

### Unit tests
- path validation;
- ignore rules;
- language detection;
- parser adapters;
- symbol extraction;
- edge resolution;
- graph traversal;
- map projection;
- impact calculations;
- database repositories;
- Git diff classification.

### Integration tests
- repository open/index/persist;
- incremental update;
- failed snapshot rollback;
- map CRUD;
- tour CRUD and progress;
- Git comparison;
- impact report persistence;
- schema migration.

### UI tests
- add repository;
- first indexing flow;
- map interactions;
- node inspector;
- search and navigation;
- map save/reopen;
- tour playback;
- Git overlay;
- cancellation and error recovery.

### End-to-end tests
Run the critical journeys against real fixture repositories using the packaged desktop app where possible.

## Required regression suite

1. Existing host application still builds.
2. Existing host application tests still pass.
3. New app builds independently.
4. New app can index a fixture repository.
5. First map renders.
6. Node and edge inspectors show evidence.
7. Source navigation opens correct path/line.
8. Maps persist across restart.
9. Tours persist across restart.
10. Git comparison handles added/modified/deleted/renamed files.
11. Impact report shows traceable paths.
12. Failed indexing preserves prior snapshot.
13. Cancellation leaves consistent state.
14. No unexpected network transmission.
15. Installer launches on a clean test machine.

## Quality gates

A phase cannot be marked complete until:
- implementation exists end-to-end;
- automated tests pass;
- type/lint/build checks pass;
- failure states are tested;
- persistence is verified;
- security implications are reviewed;
- docs and status are updated;
- known limitations are listed.

Do not claim “100% test coverage” unless measured and substantiated. Report exact commands and outputs.

## Release operations

- version and migration compatibility;
- signed/verified installers according to platform capability;
- clean-machine install/uninstall test;
- upgrade test with existing user data;
- crash/log collection policy;
- backup/recovery instructions;
- release notes;
- known limitations;
- rollback plan.
