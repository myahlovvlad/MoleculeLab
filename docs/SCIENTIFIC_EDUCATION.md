# Scientific validation and pedagogical evaluation

## Scientific principles

AI is tutor/copilot, **not scientific evidence**. Numerical completion does not equal method validity; method validity does not mean experimental confirmation. Only describe justified, scoped chemical claims. Molecular screening based on MW/logP/TPSA/HBD/HBA does **not** establish target binding, activity, ADMET, clinical safety or potency.

## Case 001 — benchmark requirements

Curate 12–20 molecules with known structure, identities and licensing. Record compound source/citation and standardized representation. Select a coherent research question and explicit comparator/constraints (not a purely arbitrary 'drug-like' score). Use tested `comp-chem` descriptors with known references and numerical tolerances; where unverified, mark unavailable.

Expected golden fixtures: correct molecule parsing/charges/stereo; numeric descriptor values with tolerances; rejection reasons; repeated exact calculations; changed filter alters ranking; invalid parameter leads to interpretable failure; report includes limitations.

Pareto analysis only when ≥2 meaningful objectives with declared monotonic direction; otherwise use simple constraint filter + ranked explanation, not artificial optimization.

Scientific checks:
V1 structural/types/units/inputs,
V2 numerical/known-answer/regression/precision,
V3 methodological scope/reference evidence/uncertainty and limits.
LLM can suggest potential caveats but cannot automatically mark V3 passed.

## Socratic tutoring policy

1. Ask learner's hypothesis before supplying an answer.
2. Identify misconception vs lacking prerequisite vs UI/runtime error.
3. Ask one productive question, request justification, use relevant counterexamples.
4. Allow immediate clear explanation on request, especially for prerequisites/accessibility.
5. Do not endlessly interrogate or grade based on chat length.
6. On user submission, differentiate unsupported claim from defensible inference.
7. Retire hints gradually; allow expert-mode override.
8. Final transfer task without online LLM or ready-made solutions.
9. Do not equate AI-generated polished text with independent reasoning.

Example misconception: "Low logP proves high absorption" → ask what logP measures, and which missing factors govern absorption.

## Learning rubric (6 competencies, 0–4 each)

- Testable hypothesis.
- Choice of method.
- Workflow construction.
- Constraints and assumptions.
- Verification / evidence quality.
- Interpretation and limitations.

Total 0–24; score is a criterion-referenced **learning task score**, not a validated psychological trait or global 'scientific IQ'. Record evidence, prompts used, task difficulty and grader. Build reference answer examples and human cross-rating before automating open-response grading.

Pre-test and transfer-test should have comparable difficulty or counterbalanced order. Learning gain alone without comparator **does not establish causal educational impact**. Report uncertainty, attrition and small-n constraints.

## User insights

Actionable, evidence-linked: "You changed constraints without explaining why", "The shortlist uses unverified TPSA values", "You used hints to pick a method; try independent selection next", "Your result has no external comparator". Every insight should point to observed events/artifacts, not infer deep traits from a single chat.

## Reproducibility and scope

A research report has hypothesis, molecule IDs, input files/hashes, parameters/methods, software versions, selected/removed candidates with reasons, limitations, evidence record, student-authored conclusion and an explicit next validation step. Preserve original/updated hypotheses with version history.
