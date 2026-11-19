# MoleculeLab — Detailed mode business logic specification v0.1

**Status:** planned architecture, not implemented. **Owner decision baseline:** ML-001..ML-022, 2026-11-19. Primary objective: demand test, not feature count. Distinguish Alpha P0 vs future Research target.

## 0. System invariants

- Same deterministic scientific core and verification rules for both modes.
- Two independent finite-state machines: **Research project lifecycle** and **Learner session lifecycle**. UI navigation must not be confused with execution state.
- Plans vs execution: user-authored ResearchProblem + RWIR DAG separate from trusted validated ExecutionPlan.
- All scientific outputs are artifacts with hashes, algorithms/versions, units, evidence level, provenance; 'success' != 'scientifically validated'.
- Local First; cloud/storage/API calls require explicit scoped consent. Export, scientific checking and core learning remain free.
- AI makes suggestions, never establishes permissions, numeric proof or scientific validation. Educational agent does not modify DAG or launch computations for learner.
- Alpha only trusted registered nodes. User Python/AI arbitrary scripts require future isolated execution design/review.
- Persistent user identity OPTIONAL for offline student case; first-run anonymous local profile. Teacher assignment and beta source tagged without leaking PII.

## 1. Domain model / entities

Project(id, revision, mode, creator, privacy, created_at, last_opened, current_case_id)
ResearchProblem(question, hypothesis_versions, success_criteria, assumptions, constraints, scientific_scope)
MoleculeLibrary(source_uri, license, normalized_structure_set, content_hash, metadata)
WorkflowIR(schema_version, dag_nodes, typed_edges, parameters, semantic_revision)
NodeSpec(type_version, ports, parameter_schema, method_requirements, resource_limits)
ExecutionPlan(id, workflow_digest, permissions, provider_capabilities, estimate, budget)
Job(id, computation_key, state, artifact_refs, errors, execution_provenance)
Artifact(id, sha256, input_hashes, method/build/env, scientific_status, owner, scoped_checks)
LearningSession(learner_id, case_id, stage, support_level, checkpoint, consent, source_cohort)
Assessment(pre_test, task_attempts, hint_type, rubric_evidence, transfer_task, assessment_scope)
Insight(observation_refs, claim, confidence/limitations, suggested_next_action)
OfferInterest(offer_version, price, source_channel, response_kind, consent) — optional marketing-only, never confused with purchase.

## 2. Shared project state machine

NEW → PROBLEM_DRAFTED → SPECIFIED → WORKFLOW_VALID → EXECUTION_AUTHORIZED → RUNNING → EXECUTION_COMPLETED → SCIENCE_REVIEWED → REPORT_READY → ARCHIVED.

Failures: INVALID_INPUT, INCOMPATIBLE_NODE, MISSING_PROVIDER, BUDGET_EXCEEDED, PERMISSION_REQUIRED, COMPUTATION_FAILED, EVIDENCE_INSUFFICIENT, CANCELLED. Each failure has recovery action, never silently transitions to success. Reopening resumes last persisted stage. Changing hypothesis/parameters creates new project revision; report and original data retained.

Do not use terminal states to infer scientific quality. `SCIENCE_REVIEWED` may produce `INSUFFICIENT_EVIDENCE` or `OUT_OF_DOMAIN`.

## 3. Education Mode business logic (Alpha P0)

### Purpose
Develop scientific method, user independence and transferable skills, not collect chat messages or maximize app dwell time.

### Onboarding / prerequisites
1. Entry source: instructor pilot or open beta; store explicit cohort tag.
2. Choose 'Учусь' without forced registration; choose offline by default.
3. Read what a computational descriptor can/cannot establish; short baseline diagnostic; user may skip optional profile collection.
4. Pick Case 001; case package version, dataset hash and rubric version fixed for reproducibility.

### Guided session stages
E0 WELCOME → E1 PRETEST → E2 PROBLEM → E3 HYPOTHESIS → E4 METHOD_CHOICE → E5 DATA_VALIDATION → E6 WORKFLOW_REVIEW → E7 COMPUTATION → E8 INTERPRETATION → E9 SCIENTIFIC_REVIEW → E10 REPORT → E11 TRANSFER_TEST → E12 COMPLETE / RESUME.

Transitions require meaningful user action:
- Cannot claim hypothesis drafted if empty or copied from a system-generated solution; store submitted text with assistance metadata.
- Must inspect dataset and choose constraints; ask for reasoning before offering predefined suggestions.
- Computation only from validated typed DAG and action explicitly initiated by learner, or documented trusted step with learner consent.
- After execution show excluded compounds and why; if zero candidates, teach meaningful failure instead of inventing shortlist.
- Student must write an interpretation before seeing rubric answer; basic explanations available on demand.
- Transfer test uses novel molecules/constraints and disables solution-producing AI; direct accessibility aids remain available and separately recorded.
- Save checkpoint after each substantive event, including failed attempts.

### Socratic Tutor orchestrator
Classify learner state by specific observable signal: missing prerequisite, misconception, uncertainty, technical error, request for example.
Use strategy: prompt reflection → one focused question → user response → counterexample or explanation → confirm understanding → challenge on new application. Do not ask endless questions; allow 'объясни прямо'.
Tutor permissions: read scoped lesson metadata and student's chosen results, generate hints; cannot modify scientific results, rewrite student's answer, run expensive jobs or leak report solution.
Scaffold levels: GUIDED → ASSISTED → INDEPENDENT, learner can opt into expert controls; do not permanently gate tool features by a score.
Record `hint_type` and `assessment_conditions`, not just count; judge independent task separately.

### Competence rubric
Six dimensions (0..4 each): hypothesis, method selection, workflow, constraints, verification, interpretation. Total 0..24 with teacher-reviewed examples. Make no psychological trait inference. Compare baseline vs transfer only when difficulty reasonably matched. No causal impact claim without control/comparator.
Actionable, evidence-linked insights; show how to improve rather than 'skill 90%' without evidence.

### Education acceptance
Start offline, complete guided screening on real validated descriptors, save/reopen, explain limitations, export report, attempt new independent case, keep consented event log, no LLM dependency.

## 4. Research Mode business logic (target; Alpha limited)

### Purpose
Investigate question with user-controlled reproducible typed pipeline and scientifically bounded conclusions. Not fully implemented in first alpha.

### Research stages
R0 CREATE_PROJECT → R1 DEFINE_PROBLEM → R2 DATA_IMPORT → R3 ASSUMPTIONS/CONTROLS → R4 BUILD_DAG → R5 PREFLIGHT_VALIDATION → R6 PROVIDER_SELECT/ESTIMATE → R7 AUTHORIZE_EXECUTION → R8 RUN/MONITOR → R9 EVIDENCE_REVIEW → R10 COMPARE_REVISIONS → R11 REPORT/EXPORT → R12 SAVE/ARCHIVE/SHARE.

Specific rules:
- Problem must declare research question, data origin, intended outputs, measurable success and applicability limits. Hypotheses may remain tentative.
- Imported files are considered untrusted; validate schema, size, encoding, molecule identity/charge/stereo, licensing and possible malice.
- Every DAG node has typed ports, compatible units, relevant method version, deterministic or seeded semantics and validation requirements.
- Preflight must enumerate unsupported methods, under-specified goals, required external transfers, resource estimates and uncertainty.
- AI copilot produces `WorkflowProposal` and `EvidenceConcern` with justification; user sees structural diff; cannot commit or run.
- User selects local first; cloud provider optional with explicit per-job payload preview, quote and budget reservation. Cloud auth/policy rechecks on server.
- Job progress and CANCEL button; fail states have restart/fallback; duplicate exact computation may reuse artifact only after permission and integrity check.
- Scientific review checks V1 data/units, V2 numerical references, V3 method assumptions/validation scope. Unsupported biological/clinical claims flagged.
- Report includes problem, hypothesis revisions, source/limitations, DAG/params/engine version, input/output hash, accepted/rejected candidates, evidence statuses, AI contributions and future experiments.
- Draft/report revisable but previous revisions remain discoverable. Future shared/published copies require separate permission.

### Research Mode Alpha subset
Use the **same Case 001** as education but expose parameter editing, supported trusted DAG inspection, manual hypotheses, results, method provenance and report. Do not promise general DFT/docking/wet-lab/ADMET or arbitrary scripts.

### Research acceptance
Given fixed fixture library/versions/methods: same results within documented tolerance; changing constraints causes new revision; corrupted cache rejected; explicit user approval required for any remote execution; no AI-generated CLI execution.

## 5. Shared scientific functions

ImportParser → StructureValidator → DescriptorProvider → ConstraintEvaluator → OptionalPareto → ScientificReviewGate → ReportBuilder.
Types, errors, resource limits, method registry and provenance are shared. Educational policy adapts prompts/visibility; Research policy adapts user controls and permission flows.

## 6. Functional API (commands are conceptual, not implemented)

`project.create`, `project.open`, `project.checkpoint`, `project.export`;
`workflow.validate`, `workflow.propose_edit`, `workflow.apply_user_approved_edit`;
`compute.estimate`, `compute.authorize`, `compute.execute`, `compute.status`, `compute.cancel`;
`artifact.get`, `artifact.verify_integrity`, `science.review`;
`education.next_stage`, `education.request_hint`, `education.submit_answer`, `education.assess_transfer`;
`analytics.record_opt_in_event`, `ai.suggest`.

All commands include project scope, expected revision for writes (optimistic concurrency), typed params, structured errors, correlation IDs; server never trusts client-supplied authority or budget.

## 7. UX feedback states

For each high-stakes action design: IDLE, VALIDATING, READY, PERMISSION_REQUIRED, RUNNING, COMPLETED, FAILED, OFFLINE, INVALID_INPUT, UNSUPPORTED_METHOD, CACHE_REUSED, EVIDENCE_INSUFFICIENT, BUDGET_EXCEEDED, DATA_CONFLICT. UI must show which state is computational vs scientific. Show 'Проверено в заданных пределах' only with actual evidence.

## 8. KPIs / consent

Teacher cohort and independent beta must stay separated. Primary product KPI = proportion of starters who independently complete defensible report; educational transfer tracked separately. Demand = voluntary second experiment, explicit teacher commitment, genuine AI Pro 499 RUB commitment. No auto-uploaded source molecule data, transcripts or personal API keys.

## 9. Implementation gates

G0 audit/bootstrapping, G1 scientific CLI, G2 RWIR/cache/provenance, G3 Education E2E, G4 analytics/consent, G5 desktop RC. Research advanced DAG authoring, isolated user compute, AI OAuth, cloud sync and payments are future gates with explicit safety and licensing review.

## 10. Anti-scope-creep

Do not claim generic medical discovery, production-grade institutional assessment, adaptive AI correctness, whole-program pharmacology, multi-cloud orchestration or cross-platform parity without evidence. Prefer reliable single case with transparent assumptions and real data.
