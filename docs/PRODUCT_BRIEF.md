# MoleculeLab — Product brief (baseline 2026-11-19)

## Mission and customer problem

Enable a beginning student to **design, execute, verify, explain and defend** a computational-chemistry research exercise instead of merely clicking through individual tools or copying an AI-generated answer. Current alternatives include standalone molecular editors, notebooks, ChatGPT, Colab and existing chemistry platforms. Superiority over these alternatives is an **untested hypothesis**.

**Primary learner**: early-stage chemistry/biotechnology undergraduate.
**Future**: school students, teachers, junior researchers; do not dilute Alpha to cover all audiences.
**Buyer hypothesis**: individual AI Pro buyers and institutions/educators; validate separately from actual learner usage.

## Product differentiation: integrated research loop

Problem statement → own testable hypothesis → choose method/constraints → design typed DAG (Research Workflow IR) → execute verified scientific method → analyze uncertainty and evidence → defensible report → independent next task.

### Alpha Case 001 — Molecular Candidate Screening

The learner screens a curated 12–20-molecule library against physicochemical criteria (MW, HBD, HBA, and TPSA/logP **only when implementations are tested**). The system exposes rejected molecules and why, possible Pareto trade-offs when mathematically justified, and a shortlist of 3–5 for **future** investigation. A valid result can also be 'insufficient evidence' or 'no candidates'. No synthetic potency, ADMET or clinical claims.

Independent follow-up transfer test: new library or changed research constraints; student must apply the same reasoning without live coaching.

### Two modes

- **Educational**: initially guided workflow; gradually reveal node/edge editing. Socratic questions and examples; student may request direct explanation; do not hide expert mode permanently. Without cloud LLM the exercise must remain fully usable via curated content and rules.
- **Research**: AI suggests hypotheses/graph edits, cannot silently commit, execute expensive runs, expose files or alter records. Typed tools and explicit user consent; separate verification.

## Business model to test, not implement yet

- **Free**: editor/workflow, verified core computations, save/export, reproducibility, scientific review, rule-based tutor and local AI.
- **BYO AI**: user's supported API/provider or local model; no cross-user pooling; comply with provider terms.
- **AI Pro ~499 RUB/month**: optional managed cloud AI/copilot with budget limit, provisional maximum API cost of 100 RUB/user/month; needs actual margins and billing tests.
- **Institutional**: educator workflows, cohort management, analytics and service; no confirmed sales.

No paywall for basic scientific validity or export. Avoid claim that a ChatGPT subscription is a freely resellable general-purpose API.

## User value propositions to test

Student: 'From structure to defensible research conclusion, without configuring a stack of tools.'
Teacher: 'One transparent, repeatable experiment with evidence of students’ reasoning.'
Independent learner: 'Try an actual research problem and see where your reasoning needs work.'

## Key falsifiable hypotheses

H1: Students can independently finish a real workflow and explain its limits.
H2: They can transfer their approach to a new problem after guided practice.
H3: Some voluntarily return for a second case **without class assignment**.
H4: Teacher is willing to invest class time and adopt a pilot.
H5: A subset makes a real commitment at 499 RUB/month for managed AI, beyond generic chatbot access.

## Non-goals for Alpha

Universal scientific IDE, DFT/docking/ADMET pipeline without validation, cloud VM fleet, unsandboxed code execution, mobile distribution, payments, cloud project syncing, unrestricted Codex OAuth, exhaustive translations, enterprise LMS.

## Acceptance

At least one validated Windows or Linux desktop build; fully offline first case from problem/hypothesis to report, reproducible results, saved/reopened project, independent transfer task, opt-in local telemetry and a recruitment/testing pathway. If science validation fails, mark PRE-ALPHA and block public scientific claims.
