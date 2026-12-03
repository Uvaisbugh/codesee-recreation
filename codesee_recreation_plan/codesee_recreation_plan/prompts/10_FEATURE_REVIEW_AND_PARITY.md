# Antigravity Prompt 10 — Independent Feature Parity Review

Act as an independent principal product and engineering auditor.

Compare the running implementation against:
- `02_PRODUCT_PARITY_SPEC.md`
- `07_FEATURE_SPECIFICATIONS.md`
- `STATUS.md`
- `CODESEE_EVIDENCE_REGISTER.md`

For every capability:
1. inspect the actual UI;
2. trace frontend action to backend service;
3. trace backend service to persistence/analysis;
4. verify error and empty states;
5. inspect tests;
6. run the workflow;
7. classify as COMPLETE, PARTIAL, MISSING, BROKEN or NOT APPLICABLE;
8. cite exact files and test evidence.

Identify:
- fake or hardcoded data;
- buttons with no real action;
- UI that is disconnected from persistence;
- graph edges without evidence;
- stale references;
- performance bottlenecks;
- security gaps;
- regressions to the host application.

Do not implement changes during the first review. Produce a prioritised defect list and a truthful parity score by capability group. Wait for approval before remediation.
