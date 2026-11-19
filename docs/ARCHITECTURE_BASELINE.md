# MoleculeLab — Architecture baseline v0.1

## Monorepo

```text
moleculelab/
  apps/
    desktop/                # Tauri 2 + React/TypeScript shell
    cloud-harness/          # future optional Rust service; initially contract/docs
  crates/
    ml-domain/              # research question, hypothesis, molecule, constraints
    ml-chem/                # thin adapter to audited comp-chem crates
    ml-workflow/            # versioned RWIR, typed DAG and execution plan
    ml-verification/        # independent scientific and numerical checks
    ml-storage/             # SQLite, content-addressed artifacts, provenance
    ml-providers/           # scientific and AI provider interfaces, policy
  content/case-001/         # curated molecules, lessons, transfer task
  tests/fixtures/           # known-answer and negative cases
  docs/
```

Do not create empty crates purely to satisfy a diagram. Initial vertical slice may consolidate implementations provided module boundaries remain explicit.

## Research Workflow IR (RWIR)

Versioned, explicit, serializable domain format; separate **research plan** (question, hypothesis, constraints, dataset, DAG, parameters) from **execution plan** (provider, budget, permissions, runtime).

Nodes for Case 001:
`molecule.import` → `molecule.validate` → `descriptor.calculate` → `candidate.filter` → `candidate.pareto` (only meaningful with explicit competing objectives) → `evidence.review` → `report.generate`.

Typed input/output ports, immutable node IDs, method versions, units, provider capability declarations. Validate acyclic structure, type compatibility, scientific preconditions, supported descriptor availability, and required approvals before execution.

## Execution lifecycle

DRAFT → VALIDATED → AUTHORIZED → QUEUED → RUNNING → COMPLETED / FAILED / CANCELLED. Review scientific claims **after** computation. `job_id` unique to user execution, `computation_key` stable for genuinely equivalent computation. Cache reuse must not skip fresh permission or scope checks.

## Local storage

SQLite metadata + content-addressed immutable artifact bytes + append-only event log. Keep old revisions; never silently overwrite conflicting scientific DAG edits. Export a portable project with RWIR, molecule library, provenance, checksums and report. Secrets excluded.

## Scientific and AI providers

Scientific trait: capabilities, accepted typed inputs, estimated cost, execute, cancel, result artifact. Trusted node registry only for alpha. No AI shell, process spawn, arbitrary script, unknown network destinations or file traversal.

AI adapter separate from scientific execution: request may produce a **proposal**, not executable permission. Educational mode tools primarily read/scoped explanation and scenario feedback; Research mode may propose DAG changes. User action + policy verification required to run expensive/remote operations.

DeepSeek as optional managed/own API, local model later, Codex/ChatGPT account connection only when terms and architecture allow. Never silently send proprietary molecule data to AI.

## Optional cloud harness (future)

Gateway/authn+object authz → RWIR validator → budgets → cache resolver → job queue → isolated trusted worker → scientific verification → artifact/provenance store. For eventual user code, isolated per-task VM/microVM with quotas, egress controls, no credentials, immutable image and independent security review; do not mark implemented in alpha.

## Security invariants

- Deny by default for capabilities and network; typed allowlist on every node.
- End-user confirmation is not a substitute for worker isolation.
- Client-side restrictions cannot enforce cloud billing: validate server-side.
- Single user can never read another's cache/provenance without explicit public sharing.
- Prompt injection in imported papers, molecule annotations and tool outputs is untrusted text.
- No arbitrary code execution in the app's privileged Tauri process.
- Dependencies pinned and checked (cargo lock, JS lock, license audit).
- Report reproducibility conditions and known scientific limitations.

## UI approach

Student-first screens: research question → hypothesis → molecule collection → constraints → visual workflow → compute → compare candidates → scientific review → report → transfer test. Avoid overwhelming beginner with tool names. Expert view is opt-in, not locked by a skill score.

## Platform release reality

Initial verified Windows or Linux desktop binary. Tauri mobile is a later target; iOS build needs compatible macOS/Xcode setup. Static landing is separate from backend execution.
