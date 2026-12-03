# Antigravity Prompt 00 — Repository Audit Before Coding

You are working inside my existing repository. I want to add a **new, separate CodeSee-inspired application** inside this repository. Do not replace or destabilise the existing application.

Read the entire `codesee_recreation_plan/` folder before acting.

For this first task, DO NOT implement features and DO NOT modify application source code.

Perform a complete evidence-based repository audit:
1. Map the actual repository/workspace structure.
2. Identify every app, package, Rust crate, frontend, database, parser, graph, Git, task, test and packaging subsystem relevant to this product.
3. Trace implementations; do not trust filenames or comments alone.
4. Run existing baseline build, type-check, lint and test commands where practical.
5. Record exact commands, results and existing failures.
6. Recommend the correct folder for the new app based on existing conventions.
7. Identify safe reusable modules and unsafe/tightly coupled modules.
8. Propose an isolation strategy for routes/windows, persistence, configuration and build commands.
9. Map each feature in `02_PRODUCT_PARITY_SPEC.md` to current repository capabilities.
10. Identify technical risks and missing information.

Create or update:
- `codesee_recreation_plan/HOST_REPOSITORY_FINDINGS.md`
- `codesee_recreation_plan/PROJECT_PLACEMENT_DECISION.md`
- `codesee_recreation_plan/REUSE_AND_ADAPTER_MATRIX.md`
- `codesee_recreation_plan/BASELINE_TEST_RESULTS.md`
- `codesee_recreation_plan/CODESEE_EVIDENCE_REGISTER.md`
- `codesee_recreation_plan/STATUS.md`

Every significant finding must cite exact file paths and symbols, or explicitly say it could not be verified.

At the end, present:
- proposed project directory;
- proposed architecture;
- reuse decisions;
- risks;
- baseline test results;
- recommended first vertical slice;
- questions that genuinely require my decision.

Stop and wait for my review. Do not start implementation in this task.
