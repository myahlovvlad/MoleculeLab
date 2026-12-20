# Foundation architecture and decisions

## Context
```mermaid
flowchart LR
 U[Chemist / instructor / student] --> D[Desktop React TypeScript]
 D --> T[Tauri typed commands]
 CLI[CLI] --> C[ml-core]
 T --> C
 M[MCP adapter planned] -.-> C
 R[REST adapter planned] -.-> C
 C --> P[Pure planner / domain validation]
 P --> E[Bounded local operation]
 C --> W[Typed DAG validator]
 C --> H[Offline Data Hub parser]
 C --> A[AI proposal review]
 E --> F[Result / provenance]
 H --> F
 C -.-> X[Engine adapters / isolated workers planned]
 C -.-> S[SQLite + artifact store planned]
```
Physical structure is deliberately three packages (core, CLI, desktop), not empty crates for every domain. Domain modules live in core until a real dependency or separate release cadence warrants extraction.

| Component | Contract | State owner / current boundary |
|---|---|---|
| domain | TaskSpec v1, inventory, budget, Operation | Immutable inputs; limited element inventory only |
| workflow | Workflow v1 typed graph, validate → order | No persistent DAG executor, typed ports and graph validation only |
| compute | capabilities, plan, execute_confirmed | Pure plan checks, native count; no subprocess or workers |
| scheduling | pure choose / ResourcePool | Exact operation, heuristic budget, deterministic ranking and logical reservation helper; no active workers |
| provenance | raw/typed SHA-256 | No persistent artifact store or signed receipt |
| data | pubchem_url, parse_pubchem_properties | Bounded offline raw input; no network |
| ai | ResearchProposal → ProposalReview | Does not execute; no LLM transport |
| cli | example/plan/run/capabilities/pubchem-parse | Explicit local human CLI path |
| GUI | get_capabilities / plan_task / execute_confirmed_task | local IPC only; no shell/network plugin |
| REST/MCP | same service, scopes/status/async jobs | planned; no protocol implementation |
| engines | pinned adapter request/result | native formula only; external missing shown honestly |

## ADR amendments
| ID | Decision / tradeoff | Rejected or deferred / rollback |
|---|---|---|
| ML-022 | Rust-first, TypeScript/React Tauri 2. Shared core and frontend; Windows/Linux/macOS launch gates. | Rust-only GUI rewrite not needed; switch render adapter if webview limitations measured. |
| ML-023 | Use existing pinned scientific providers; engine version and capabilities explicit. | No universal SCF/DFT/MD rewrite. Remove a provider without changing domain contract. |
| ML-024 | Native operation first, deterministic planner with scoped task budget; real metrics later. | No LLM as resource authority, no scheduler fleet; revert optimization by provider/profile pin. |
| ML-025 | Scientific Data Hub: API adapters and source-first parser/revision model. | No general crawler or cross-dataset untraceable enrichment. Disable connector per source. |
| ML-026 | Scientific AI proposer; approval and deterministic validation before execution; local or BYO API only as opt-in. | No autonomous shell/egress; disable AI without disabling calculations. |
| ML-027 | Three package workspace, modular internals; expand when necessary. | No microservices/event broker/database fleet. Split module with contract tests later. |
| ML-028 | Standard MCP SDK and REST optional adapters, no duplicate kernel. | Do not copy custom Q2SC MCP-like routes as valid MCP. Pin version by interoperability. |
| ML-029 | Separate scientific execution acceptance and measured efficiency; no auto method change. | Revert optimized code/profile if differential gate fails. |
| ML-030 | Externally supplied candidate crate list is research backlog, not approved dependencies. | Audit license, tests, platform and reference accuracy before dependency. |

These decisions apply to this branch's foundation; previous ML-018–021 retained. Open: exact distribution license, binary packaging and lockfile resolution, target MCP clients/spec, scope of remote security, owner review of requirements, audited engine versions and fixtures. Tauri GUI approved by earlier recommendation and user TypeScript instruction; first renderer not implemented. Branch review, then merge only after gates.

## Invariants
- Pure typed molecular input and parameters; finite numbers, explicit units when introduced; no chemical claims outside declared scope.
- Every change in TaskSpec changes hash (typed deterministic serialization); not a general canonical JSON spec. Plan hash pins exact provider and estimate; not an authentication token.
- No hidden fallback from unsupported method, no fabricated calculation from missing backend.
- Raw external response hashed, source-reported properties labelled, no AI rewrite of raw.
- Future mutable storage transactions, cancellation/retry/restart and security requirements are tracked separately as not implemented.
- Scientific source validation, numerical acceptance and functional completion separate.
