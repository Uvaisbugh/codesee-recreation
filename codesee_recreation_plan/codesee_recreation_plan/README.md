# CodeSee-Inspired Product Recreation — Master Plan

**Project codename:** CodeAtlas / CodeSee Recreation  
**Purpose:** Build a new, independently implemented CodeSee-inspired product as a distinct project inside the existing repository, with a more precise, reliable and locally controlled developer experience.

> This plan targets functional parity with publicly documented and observable CodeSee capabilities. It does not copy CodeSee source code, proprietary implementation, branding, trademarks, or assets. Treat historical product claims as research inputs that must be verified against archived documentation, public repositories and current product materials.

## How to use this folder

1. Put this entire `codesee_recreation_plan/` folder in the root of your repository.
2. Open the repository in **Antigravity**.
3. Start with `00_PROJECT_CHARTER.md` and `01_REPOSITORY_DISCOVERY.md`.
4. Run `prompts/00_ANTIGRAVITY_PROJECT_AUDIT.md` before writing code.
5. Review and approve the architecture proposal before implementation.
6. Execute one implementation phase at a time using the prompts in `prompts/`.
7. Update `STATUS.md` and the relevant documents after every phase.

## Important project boundary

The CodeSee-inspired application is a **new, separately scoped project** inside the repository. Do not silently convert, replace, rename or destabilize the existing CodeAtlas application.

The discovery phase must determine the repository's actual structure and recommend one of these layouts:

- `apps/codesee-recreation/` — preferred for a monorepo with shared packages;
- `projects/codesee-recreation/` — preferred when the repository already uses a projects directory;
- `codesee-recreation/` — fallback for a simple repository.

The final path must follow existing repository conventions. Reuse shared libraries only through explicit, documented contracts.

## Document index

| File | Purpose |
|---|---|
| `00_PROJECT_CHARTER.md` | Product definition, goals, non-goals and success criteria |
| `01_REPOSITORY_DISCOVERY.md` | How Antigravity must inspect the host repository before deciding architecture |
| `02_PRODUCT_PARITY_SPEC.md` | Detailed CodeSee-inspired product behaviour and parity checklist |
| `03_INFORMATION_ARCHITECTURE_UX.md` | Navigation, screens, interaction patterns and visual requirements |
| `04_SYSTEM_ARCHITECTURE.md` | Proposed application architecture and subsystem boundaries |
| `05_DOMAIN_MODEL_DATABASE.md` | Domain entities, persistence model and lifecycle |
| `06_ANALYSIS_AND_GRAPH_ENGINE.md` | Repository indexing, parsing, graph construction and evidence |
| `07_FEATURE_SPECIFICATIONS.md` | Detailed functional requirements and acceptance criteria |
| `08_SECURITY_PRIVACY_PERFORMANCE.md` | Threat model, local-first privacy, performance and reliability |
| `09_TESTING_RELEASE_OPERATIONS.md` | Test strategy, quality gates, packaging and release operations |
| `10_IMPLEMENTATION_ROADMAP.md` | Phased execution plan and dependency order |
| `11_DECISIONS_AND_OPEN_QUESTIONS.md` | Architecture decisions and questions that require repository evidence |
| `STATUS.md` | Live project status and phase gate tracking |
| `prompts/` | Antigravity prompts for audit, design, implementation and verification |

## Definition of success

A developer can open a real repository, receive an automatically generated navigable codebase map, understand module and symbol relationships, inspect source evidence, create and follow onboarding tours, compare Git changes, and review evidence-backed change impact — without the application inventing relationships or requiring source-code upload to a hosted service.

The first release should deliver a coherent, high-quality core rather than a collection of incomplete screens.
