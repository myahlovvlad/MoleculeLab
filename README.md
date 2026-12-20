# MoleculeLab Scientific IDE

**Rust-first, local-first, cross-platform computational chemistry and scientific research environment. TypeScript/React GUI.**

> **Desktop 0.1 development.** The first local T01 workflow includes project creation, SMILES preview and import, molecular graph inspection, plan approval, native descriptor execution, SQLite history, reproduction, and CSV/JSON/HTML export. Calculations cover the curated Phase I and II inputs and their qualified methods. See the [verification checkpoint](docs/architecture/VERIFICATION_PLAN.md) for the evidence and remaining release gates.

## Start development

Use Rust 1.100.0, Node.js 22.14.0 or the verified compatible Windows Node.js environment, and the [Tauri 2 platform prerequisites](https://v2.tauri.app/start/prerequisites/).

```bash
cargo test --locked -p ml-core -p ml-cli
cargo run -p ml-cli -- capabilities
cargo run -p ml-cli -- example > task.json
cargo run -p ml-cli -- plan < task.json
# Review the returned plan_hash; confirm only the same task:
cargo run -p ml-cli -- run PLAN_HASH < task.json
```

```bash
cd apps/desktop
npm ci --ignore-scripts
npm run typecheck
npm run tauri -- build --debug --no-bundle --ci -- --locked
```

On Windows, launch `target/debug/moleculelab-desktop.exe` from the repository root. Create a project and import `CCO` for the Phase I descriptor methods or `CCCO` for the Phase II methods. The Windows application stores workspace data and exports under its app-local data directory. The CLI uses the same Rust service through `ml-cli workspace DIRECTORY`, with one JSON request on stdin. A plain Vite browser tab requires the native shell for project data and scientific operations. The debug executable is a development build.

## Current technical structure

- `crates/ml-core`: data model, typed workflow validation, deterministic execution planning, provenance, Scientific Data Hub fixture ingestion, AI proposal boundary.
- `apps/cli`: JSON CLI over the core.
- `apps/desktop`: React/TypeScript, Tauri 2 Rust IPC commands; local explicit confirmation.
- `fixtures`: synthetic offline known-case fixture, not external database retrieval evidence.
- `docs/srd`: historical 128-requirement SRD and extended v1.1 addendum/trace register.
- `docs/audit`: historical frozen-SHA evidence and hash comparison.
- `docs/architecture`: updated architecture, intelligent compute/policy/performance, verification plan.
- `docs/research`: candidate Rust libraries, subject to qualification.
- `.github/workflows/foundation.yml`: proposed cross-platform core checks and Linux desktop compile check (not a passing CI claim).

## Requirements and decision hierarchy

1. [SRD v1.1 addendum: cross-platform, scientific AI, data hub, compute intelligence](docs/srd/MoleculeLab_SRD_v1.1_addendum.md)
2. [Master SRD v1.0 (historical audit)](docs/srd/MoleculeLab_Master_SRD_v1.0.md)
3. [Extended requirements trace](docs/srd/MoleculeLab_requirements_trace_v1.1.csv)
4. [Foundation architecture and ADR](docs/architecture/FOUNDATION_ARCHITECTURE.md)
5. [Intelligent compute and performance](docs/architecture/INTELLIGENT_COMPUTE.md)
6. [Verification and integration gates](docs/architecture/VERIFICATION_PLAN.md)
7. [Evidence ledger](docs/audit/MoleculeLab_evidence_ledger.csv) and [historical hash check](docs/audit/MoleculeLab_historical_hash_check.csv)

Existing educational Alpha scope stays intact: build a real, reproducible Case 001 with 12–20 molecules before escalating to a full research IDE. No claim of 95% coverage.

---

## Original product baseline (preserved)

### MoleculeLab

**Local-first educational research environment for computational chemistry.**

> **Status: PRE-ALPHA / PRODUCT VALIDATION.** This repository contains the product and engineering baseline. Working software, validated scientific results, hosting and user demand are **not yet demonstrated**.

MoleculeLab teaches beginning chemistry students to travel from **scientific question → hypothesis → method → typed computation workflow → validation → interpretation → reproducible report → independent transfer task**. Its initial example is *Molecular Candidate Screening*: compare 12–20 molecules using transparent, validated physicochemical descriptors and defend a shortlist for further investigation. Descriptor screening is **not** a prediction of therapeutic efficacy or safety.

## First release: Alpha 0.1

**ML-021 = Educational Vertical Slice.** Build one complete, scientifically honest, offline-capable learning experience; do not expand into a generic research IDE before observing actual users. The immediate goal is **product demand validation**.

Two complementary pilot channels:
1. **Teacher + class**: one instructor with 10–20 students; observed UX and learning outcomes.
2. **Open beta**: publicly accessible product information and opt-in beta/download; self-selected users provide evidence of voluntary demand.

The two cohorts MUST be tagged and analyzed separately. Teacher-assigned participation is not proof of organic demand.

## Key decisions

- **ML-018**: local-first, selective cloud sync, opt-in remote computation.
- **ML-019**: registered/trusted compute nodes in Alpha; future isolated user code, never arbitrary AI shell.
- **ML-020**: independent MoleculeLab monorepo, consume verified `comp-chem` components by pinned interfaces, not blind copying.
- **ML-012/014**: educational Socratic tutor with constrained privileges; research copilot with approvals.
- **ML-015/016**: independent scientific validation and genuine transfer-of-learning assessment.
- **AI monetization is a hypothesis**: Free + BYO AI + AI Pro (~499 RUB/month experimental price), with explicitly bounded paid cloud usage. No checkout in Alpha 0.1.

## Docs / source of truth

- [Vision and scope](docs/PRODUCT_BRIEF.md)
- [Architecture baseline](docs/ARCHITECTURE_BASELINE.md)
- [Decision register](docs/DECISION_REGISTER.md)
- [Alpha release plan and gates](docs/ALPHA_01_RELEASE_PLAN.md)
- [Dual-channel pilot and demand test](docs/DEMAND_VALIDATION.md)
- [Landing and Stitch handoff](docs/LANDING_STITCH_BRIEF.md)
- [Marketing experiments](docs/MARKETING_CAMPAIGN.md)
- [Data / scientific integrity policies](docs/DATA_AND_PROVENANCE.md)
- [Research validation and learning](docs/SCIENTIFIC_EDUCATION.md)
- [Codex execution brief](docs/CODEX_EXECUTION_BRIEF.md)
- [Reuse and licensing audit](docs/REUSE_AND_LICENSE_AUDIT.md)

## Code reuse candidates

- [comp-chem](https://github.com/myahlovvlad/comp-chem) — Rust chemical computation (requires source, test and license audit)
- [q2sc-platform](https://github.com/myahlovvlad/q2sc-platform) — examine for useful concepts, not wholesale migration
- [Computational-chemistry_course](https://github.com/myahlovvlad/Computational-chemistry_course) — pedagogical source material subject to provenance and permission checks

## Hosting boundaries

GitHub repository/Releases can distribute source and desktop builds. GitHub Pages can host an eligible **static** landing/beta information site, not an arbitrary Rust backend or compute workers. A later Cloud Harness needs separate hosting. Public pages from private repositories have plan/visibility constraints; confirm before deployment.

## Next move

Implement Gate 0 and Gate 1 from the release plan, draft Stitch landing in parallel, recruit an instructor and establish a public beta waitlist. Record **observed** vs **assumed** evidence separately. No unverified scientific or product claims.

