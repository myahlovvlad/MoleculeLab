# Google Stitch — MoleculeLab Product App UI/UX prompt

This is a **design & clickable prototype specification**. It is NOT a backend implementation. Product truth is in [MODE_BUSINESS_LOGIC_SPEC](MODE_BUSINESS_LOGIC_SPEC.md), [E2E_USER_SCENARIOS](E2E_USER_SCENARIOS.md), [ARCHITECTURE_BASELINE](ARCHITECTURE_BASELINE.md), and [DECISION_REGISTER](DECISION_REGISTER.md).

## Copy/paste master prompt into Stitch

You are a Principal Product Designer, UX Architect and Interaction Designer specializing in scientific software, computational chemistry and evidence-based education. Create a coherent **Russian-language**, accessible, high-fidelity **desktop-first application UI** for MoleculeLab, a local-first Tauri/Rust scientific learning and research product. This is **not** only a marketing landing page. Build a **multi-screen clickable prototype** covering two complete user journeys: EDUCATION MODE and RESEARCH MODE, plus launch/onboarding, project dashboard, settings, scientific evidence, report export, recovery states, and future AI permissions.

### Product promise and primary user jobs

Product claim: **«MoleculeLab — от молекулы к обоснованному научному выводу»**.

Education Mode: a chemistry undergraduate follows the scientific method: question → own hypothesis → data → choose descriptor methods/constraints → validated computation → explain results → scientific review → reproducible report → independent transfer task. The learner must be able to complete the base case OFFLINE, with no chatbot or coding setup. Socratic tutor asks **one focused question at a time**, explains prerequisites when asked, does not solve their assessment for them.

Research Mode: a junior researcher creates a free research question, imports data, constructs a **typed computational DAG**, performs preflight validation, explicitly authorizes computation when needed, monitors execution, inspects outputs/limitations/provenance, compares revisions and exports a defensible report. An optional AI copilot can **propose** a DAG change with visible diff but can NEVER silently apply the edit or execute it.

The same scientific calculation engine/validation powers both modes. Education changes scaffolding and assessment; Research changes depth of controls. Don't visually imply that scientific truth can be decided by model confidence alone.

### Core entity model and UI states

Entities: Project, ResearchProblem, HypothesisRevision, MoleculeLibrary, WorkflowGraph/Node/TypedPort, Constraint, ExecutionPlan, Job, ScientificArtifact, VerificationFinding, EvidenceRecord, LearningCheckpoint, TransferAssessment, Insight. Show meaningful IDs/statuses/versions in details, not wall-to-wall JSON.

Execution: DRAFT → VALIDATED → AUTHORIZED → QUEUED → RUNNING → COMPLETED/FAILED/CANCELLED. Scientific review is independent after completion, may say CHECKED_FOR_SCOPE, INSUFFICIENT_EVIDENCE, REQUIRES_EXPERIMENTAL_VALIDATION or OUT_OF_DOMAIN. Visually distinguish computation success from scientific validity.

Design error and edge states: offline/no AI available, empty project, invalid SMILES, missing descriptor provider, incompatible DAG ports, impossible filter (zero candidates), low evidence, changed parameter invalidating cache, failed calculation, cancelled job, permission needed for cloud, budget exceeded, project conflict, resumed checkpoint, refused analytics consent. Include recovery instructions.

### Visual design direction

Scientifically credible and sophisticated, restrained and approachable; not an AI-chat-first interface. Clear typography (Russian readable Cyrillic), strong contrast, logical information density, progressive disclosure, reduced cognitive load. Modern scientific workbench feel with spacious layout and compact data tables. Colors from functional state semantics, accessible non-color indicators: green for verified-within-scope, blue for information/selected, amber for incomplete/evidence warning, red for blocking/error; never use color as sole signal.

Desktop 1440×900 first, then tablet 1024 and mobile 390 **responsive concept**. Desktop primary navigation: Research Projects, Learn, Research, My Evidence, Reports, Settings. Context panel right for scientific explanation or tutor; avoid monopolizing screen with chatbot. Persistent project title, scientific status, local/cloud state and save state. Support keyboard focus, reduced motion, readable formula and unit display.

### Required screens (design all with shared reusable components)

S00 — Mode picker / Welcome. Two distinct cards: «Изучать» and «Исследовать», mention offline-first and preserved work.
S01 — Projects dashboard. New/open/import/resume, recent projects, evidence status, local state, selected cohort assignment; empty state with clear first action.
S02 — Education: Case catalog. CASE-001 «Отбор молекул по физико-химическим критериям», expected outcome, prerequisites, estimated effort, verified vs educational simplification badge.
S03 — Education: baseline check. 2–3 diagnostic steps and optional skip; no punitive score.
S04 — Education: formulate question and OWN hypothesis. Example prompt and dedicated user-authored text, next step disabled only when essential input absent.
S05 — Education: dataset view. 12–20 molecule cards/table, molecular 2D thumbnail placeholder labeled DEMO, structured properties, quality/source/scope, inspection panel.
S06 — Education: method and constraints. Adjustable threshold values with units, explicit reason-for-selection text, obvious distinction between user choices and calculated descriptors.
S07 — Education: guided typed DAG. Workflow steps/import/validate/calculate/filter/review/report; highlighted current node, progressive details, optional expert view, clear forbidden incompatible connection.
S08 — Education: computation & results. Distinguish validated inputs, progress, cancel, clear calculated vs imported, filtered reasons; no simulated clinical outcomes. Include example of zero eligible candidates and how to adjust assumptions.
S09 — Education: scientific review and explanation. Findings grouped V1 structural, V2 numeric, V3 scientific scope; explicitly state «Молекулярные дескрипторы не доказывают эффективность лекарства». Provide citations/source placeholders only, never fabricate published literature.
S10 — Education: Socratic tutor. Right side panel, one question at a time, hint ladder, direct prerequisite explanation, note answers preserved and independently assessed.
S11 — Education: report. Structure, method details, source/hash/method version, accepted/excluded molecules with reasoning, conclusion drafted by student, limitations, export HTML and save locally.
S12 — Education: INDEPENDENT TRANSFER TASK. New library or different constraints; tutor answer withheld; six rubric competencies (hypothesis/method/workflow/constraints/evidence/interpretation, each 0–4). Open response flagged for human review when needed.
S13 — Education: insight + resume. Factual feedback grounded in observed choices, checkpoint summary and single next actionable study; no streaks or fake gamification.
S14 — Research: new project / research question. Title, hypothesis, controls, success criterion, scientific claims and boundaries; data ownership.
S15 — Research: import molecular dataset. Source/license, privacy, validation errors, revisions; warn on disclosure.
S16 — Research: DAG editor. Typed nodes/ports, node palette, connection errors, parameters pane, method version, unit inspection, read-only AI proposal preview.
S17 — Research: preflight validation. Missing preconditions, incompatible ports, parameter sanity, provider capabilities, predicted cost (clearly labeled estimate), cache availability, permissions.
S18 — Research: explicit execution authorization. Local vs remote provider, scoped data manifest, budget, information transfer preview and approve/reject/cancel actions.
S19 — Research: run monitor and execution states. Jobs, progress, resource limits, history, cancel and retry; real result vs mock prototype banner.
S20 — Research: artifact/evidence inspector. Compare candidates, descriptor values, provenance trace, exact cache hit with conditions, numerical reference checks, limitations and unsupported claims.
S21 — Research: revision comparison. Changes to hypothesis/parameters/DAG, re-compute requirement, old/new artifact hashes, safe branching of conflicts.
S22 — Research: report and export. Reproducible scientific export with assumptions, input metadata, tool/build, limitations and next validation plan.
S23 — AI provider and privacy settings (future-ready). Free rule-based tutor, local AI, BYO AI and managed AI Pro 499 RUB **PLANNED NOT LIVE**. Provider privacy, no pooling of personal ChatGPT subscription, secure key fields conceptual only; state external consent clearly.
S24 — Pilot feedback screen. Two distinct routes: Teacher 10–20 cohort and voluntary open beta. Consent controls for optional analytics and contact; no fictitious sign-ups.

### Required clickable prototypes

FLOW EDU-1: S00 → S01 → S02 → S03 → S04 → S05 → S06 → S07 → S08 → S09 → S10 → S11 → S12 → S13. Have 'Back', 'Save and exit', 'Resume', 'Recompute' and 'Review evidence' transitions where meaningful.

FLOW EDU-2: E08 calculation reports zero eligible compounds; return to E06, change filter, new revision, recompute, explanation of change. Separate invalid-input error variant.

FLOW EDU-3: Return after a break: S01 Resume → S13 checkpoint recap → correct saved educational step; no accidental rerun.

FLOW RESEARCH-1: S00 → S14 → S15 → S16 → S17 → S18 → S19 → S20 → S21 → S22. Show success, compute failure and evidence insufficient variants.

FLOW RESEARCH-2: Research DAG → ask copilot suggestion → visual diff shown → refuse vs accept → on accept return to validation → user manually authorizes run; AI cannot silently execute.

FLOW RESEARCH-3: Cloud execution request → consent dialog lists exact data/provider/budget → cancel gives no transmission and remains local.

FLOW PILOT-1: Teacher trial invitation vs open beta opt-in → run actual case → individual feedback. Cohort tag separate, no combined conversion dashboard.

### Components

Create: ModeCard, ProjectCard, ResearchStageStepper, MolecularStructureCard, DescriptorTable, ConstraintSliderWithUnits, HypothesisEditor, DAGNode and TypedPort, NodeParameterInspector, ValidationFindingCard, EvidenceBadge, JobProgress, CacheReuseReason, ProvenanceTimeline, SocraticTutorPanel, RubricGrid, TransferTask, ScientificReportPreview, ProviderPermissionDialog, ConsentField, ErrorRecoveryPanel, UserInsightCard, PilotFeedbackForm.

### Data and demo truth

Show **clearly labeled prototype-only values** if any sample numbers are needed. No fake experimental bioactivity, peer-reviewed source identifiers, clinical recommendations, verified calculation results or real user conversion counts. Treat scientific examples as illustrative until validated fixtures exist.

### Landing link

This is the **product app**, distinct from the marketing landing. Provide matching visual system for a public landing with only 2 primary CTAs: «Пилот для преподавателя» and «Записаться в beta» (or actual download only after build exists). AI Pro interest secondary.

### Handoff output

Deliver connected screen designs with key alternative/error/empty states, interactive Play flows, comprehensive shared component library, explicit design tokens (`DESIGN.md` or equivalent), responsive variants and exported frontend assets/code if available. Supply a screen-to-business-action map: Screen ID → primary CTA → required fields → validation → next state → failure state. Clearly separate UI appearance/prototype interaction from unimplemented Rust backend and scientific calculations.

Success means a novice can understand **why** each action is required and an investigator can inspect **what changed, who approved it, and what was actually verified**. Avoid generic dashboard-only designs, fabricated implementation claims, and chat-centric AI layout.

## After initial generation — focused iteration prompts

1. Make Education 1st-run flow simpler: reduce visible controls, one scientific question per step, preserve complete method/units in expandable details.
2. Make Research Workflow builder more precise: ports must have types; incompatible connections and cycle prevention need distinct inline messages; show scientific preflight.
3. Improve scientific reporting: distinguish computed numeric result, checked-for-scope and unverified biological activity; show provenance and source/engine versions.
4. Build dark/light + desktop/mobile variants with good Cyrillic readability, color-independent status cues and full keyboard focus design.
5. Audit all clickable actions; every CTA must have a defined destination or an explicit disabled/not-yet-available status.

## Known limitations

Stitch designs/interfaces and clickable prototypes are **not** evidence that backend, scientific workflows, payment, authentication or permission enforcement has been implemented. Codex must connect exported UI to typed Rust services and executable acceptance tests.
