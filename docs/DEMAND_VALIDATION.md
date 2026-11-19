# First demand test — dual-channel pilot (ML-022)

## Why two channels?

**A. Instructor cohort**: one teacher, 10–20 chemistry students, guided classroom session. Measures usability, pedagogical transfer, institution adoption constraints.
**B. Open beta**: landing/GitHub release and voluntary sign-up/download with no teacher mandate. Measures genuine interest, installation friction, voluntary retention and willingness to opt into more cases.

Do **not** aggregate A and B into one "organic demand" conversion. Source channel must persist across events/reports.

## Cohorts and eligibility

Focus on undergraduate chemistry/biotech novices; document prior Python/RDKit/quantum chemistry exposure. Adult participants preferred for first unsupervised beta; for minors follow institution/guardian and applicable consent requirements. No personal research files or transcripts collected by default.

### Practical recruitment

- Teacher: find 1–2 instructors willing to allocate a full session and let students complete a short task independently.
- Open beta: landing CTA for waitlist and for actual release download; share via relevant chemistry student/educator channels and personal project portfolio without unsolicited spam.
- Add a "came from" question and a coarse skill baseline; avoid unnecessary personal data collection.

## Interview script (without leading)

1. Describe the last time you needed to understand or perform molecular/computational chemistry.
2. Which tools did you open? What went wrong and how did you recover?
3. Show (if comfortable) an old assignment and the time spent configuring tools vs reasoning.
4. How did you check numerical and scientific validity?
5. What would happen if this problem remained unsolved?
6. Which existing resources (ChatGPT, Colab, tutorials, RDKit, editors) would you choose for the next task?
7. After demo: which part produced an independent useful outcome; which part is replaceable by existing tools?
8. Without a course requirement, would you start another experiment, and which one?
9. For teacher: what evidence would justify class time, curriculum integration, a pilot agreement or budget?
10. If relevant, present specific AI Pro 499 RUB offer with precise limits, ask for actual pilot/signup/payment commitment.

Do not lead with "Would you use our revolutionary AI app?"

## UX study sequence

1. Baseline diagnostic task and prior experience.
2. Silent think-aloud first-run: time to first computation; confusion; support requests.
3. Guided screening Case 001; count real completion and failure reasons.
4. Independent transfer task on different library/criteria with no live AI.
5. Scientific explanation: why descriptors cannot prove activity, what else would be validated.
6. Observe intent: return for optional second experiment, request access or decline.
7. Exit interview + short actionable feedback.

## North Star / metrics

**Primary**: share of participants who start the case and independently complete a defensible report (define rubric level ahead of testing).
**Learning outcome**: independent transfer score 0–24, alongside pre-test; do not attribute causality without an adequate comparator.
**Demand**: self-initiated second task within 7 days; confirmed teacher session or pilot; voluntary beta download-and-completion; price test real commitment.
**Diagnostics**: first-run success, step completion, time-to-value, blocking bugs, hint types, save/reopen, error rate, reported scientific misunderstanding.

Separate exploratory thresholds to pre-register:
- 70% of starters complete first workflow;
- 60% of those attempting transfer reach pre-defined adequacy threshold;
- 30% of those with second task available return within 7 days;
- zero repeating critical scientific/UX blockers before widening beta;
- at least 3 serious teacher pilot discussions or 5 concrete AI Pro expressions at actual listed price.

These are planning thresholds, not benchmark facts or statistically established effects.

## Minimal event taxonomy (local by default)

`study_started`, `hypothesis_submitted`, `workflow_modified`, `calculation_completed`, `mentor_hint_requested`, `verification_failed`, `report_generated`, `transfer_test_completed`, `study_resumed`, `second_case_started`, `offer_viewed`, `paid_pilot_interest_submitted`.

Event fields: schema_version, anonymous/session ID, consent status, timestamp, cohort=`teacher|open_beta`, case ID, product version, coarse outcome, origin channel. Never log source molecule collections, personal API keys or full dialogue by default.

## Willingness to pay at 499 RUB

Price 499 RUB/month, hybrid model with optional own providers and capped included cloud AI budget. Explicitly state that basic scientific verification and report export remain free. Do not call click-through "paid conversion". A waitlist sign-up is weaker than deposit, paid reservation or completed charge; collect refundable deposits only after commercial/legal setup. Interview 299/499/699 RUB price points on separate random groups if sample permits; do not claim statistical significance with small n.

## Decision after pilot

GO: completed scientifically valid experience, evidence of transfer, organic cohort returns and meaningful next-step commitment.
ITERATE: science works but UX/pedagogy obstructs first-run.
PIVOT: class use strong, voluntary demand weak → institutional go-to-market; or vice versa.
STOP/REASSESS: no differentiated value vs ChatGPT + Colab + free editor despite attempts to improve onboarding.

## Study ethics

Participants know product is experimental; consent to optional analytics; can withdraw and request deletion of collected personal data. Don't use an undisclosed academic grade or compulsory use as a marketing metric. Teacher evaluates work independently where appropriate.
