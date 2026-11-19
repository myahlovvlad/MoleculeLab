# Architecture / product decision register

**State:** decisions captured from planning discussion, not proof of implementation. **Date:** 2026-11-19.

| ID | Decision | State |
|---|---|---|
| ML-001 | First users: novice undergraduate chemistry students; pedagogy first | Accepted |
| ML-002 | End-to-end research-design learning, not point-and-click | Accepted |
| ML-003 | Unified research workflow as hypothesized differentiator | Accepted, market unvalidated |
| ML-004 | First screening case in computational drug design; narrow controlled problem | Accepted |
| ML-005 | Separate Educational / Research modes | Accepted |
| ML-006 | Require sufficiently specified problem before computation | Accepted |
| ML-007 | Scaffolding and gradual withdrawal of help | Accepted |
| ML-008 | Scientific claims bounded by evidence, not disclaimer-only | Accepted |
| ML-009 | Regional accessibility / offline-first learning | Accepted |
| ML-010 | Restore learning context and manageable continuation | Accepted |
| ML-011 | Local-first core and optional compute providers | Accepted |
| ML-012 | AI teacher in education; permissioned scientific copilot in research | Accepted |
| ML-013 | Progressive DAG authoring: guided → assisted → independent; expert override | Accepted |
| ML-014 | Socratic teaching: questions, counterexamples, diagnostics; direct explanation on demand | Accepted |
| ML-015 | Independent scientific verification, separate from LLM opinion | Accepted |
| ML-016 | Composite competency measurement; independent transfer is primary outcome | Accepted |
| ML-017 | Free + BYO AI + optional AI Pro/institutional pricing | **Business hypothesis**, not confirmed willingness to pay |
| ML-018 | Local First + selective opt-in cloud sync / compute | Accepted |
| ML-019 | Future trusted nodes + sandboxed user computations; Alpha trusted only | Accepted |
| ML-020 | New independent MoleculeLab monorepo; audited pinned reuse from comp-chem | Accepted |
| ML-021 | Alpha target Educational Vertical Slice, not full cross-platform showcase | Accepted |
| ML-022 | **Dual recruitment**: instructor cohort (10–20) PLUS open beta | Accepted 2026-11-19 |

## Evidence vocabulary

- **DECIDED**: design choice accepted by product owner.
- **PROPOSED**: subject to product review.
- **IMPLEMENTED**: code exists and runs.
- **TESTED**: specific tests executed with recorded logs.
- **SCIENTIFICALLY VERIFIED FOR SCOPE**: method checked against specified reference/criteria.
- **VALIDATED WITH USERS**: actual observed participant outcomes; not projected metrics.
- **PAID DEMAND OBSERVED**: payment or credible binding commitment; not survey enthusiasm.

Never conflate these statuses.

## Architecture guardrails

1. Scientific core independent of frontend, AI and tariffs.
2. A model's text is never authorization, proof of correctness or safe executable code.
3. Input data is scoped to current user/project by default; cloud export is explicit.
4. Every scientific artifact has input/parameter/method version provenance and a validity scope.
5. A cache hit means equality of relevant inputs, not scientific truth.
6. No untrusted execution in Alpha; future sandboxes require isolation threat review.
7. Beginner experience and reproducibility outrank breadth of methods.
8. Any claim of market demand must cite actual observed actions by real users.

## Deferred choices

Cloud hosting/provider; rights/licensing of individual reused modules and third-party assets; paid billing and tax regime; SaaS terms for Codex/ChatGPT integration; mobile build schedule; research-grade method coverage; exact product conversion benchmarks and pricing.
