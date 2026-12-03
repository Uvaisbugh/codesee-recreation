# Antigravity Prompt 01 — Architecture and Data Design

Use the approved repository audit and the plan documents.

Design the new CodeSee-inspired application as a distinct project in the approved location.

Before coding:
1. Produce a component diagram.
2. Produce repository-indexing sequence diagram.
3. Produce canonical graph ER/data model.
4. Produce map projection data flow.
5. Produce UI navigation and interaction flow.
6. Define frontend/backend IPC contracts.
7. Define parser adapter contracts.
8. Define error model, cancellation and progress events.
9. Define database migration and snapshot publication strategy.
10. Define security boundaries and network/privacy behaviour.

Map every proposed component to actual existing files or proposed new files.

Prefer reusing existing stable code through explicit interfaces. Do not copy entire subsystems or create duplicate engines.

Update:
- `04_SYSTEM_ARCHITECTURE.md`
- `05_DOMAIN_MODEL_DATABASE.md`
- `06_ANALYSIS_AND_GRAPH_ENGINE.md`
- `11_DECISIONS_AND_OPEN_QUESTIONS.md`

Create architecture diagrams using Mermaid in Markdown.

Do not implement until the design is internally consistent and the existing app's regression plan is clear. Report trade-offs and wait for approval.
