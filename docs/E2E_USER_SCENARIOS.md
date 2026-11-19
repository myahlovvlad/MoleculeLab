# Reproducible E2E scenarios — MoleculeLab

**Status:** specifications / acceptance tests, not execution results. Every test should be automatable as an integration/E2E scenario after the implementation exists.

## Test fixture contract

- `CASE-001-A`: curate 12–20 rights-cleared molecules with stable IDs and a fixture manifest containing chemical identity, structure hash, normalization rules, descriptor reference values/method, tolerance, provenance and license.
- `CASE-001-B`: *different but difficulty-calibrated* transfer library or altered constraints, separate golden outputs hidden from tutoring UI.
- `METHOD-V1`: pinned scientific engine SHA + descriptor versions.
- `CONFIG-V1`: explicitly specified constraints, algorithm/filter and tie-breaking rules.
- `RWIR-V1`: versioned serialized typed DAG.
- `PROVENANCE-V1`: original inputs, method/env/version, cache status, review checks, report hash.

Do not invent fixture chemical numeric expected results. Build golden truth from independent implementation/reference and confirm tolerances.

## E2E-E01 — New learner offline

**Given** verified desktop build, network disabled, fresh user profile and CASE-001-A installed.
**When** learner chooses education, reads scope, completes or skips optional profile, submits own hypothesis, chooses constraints, runs calculation, inspects excluded candidates and submits interpretation, scientific review and report.
**Then** real descriptor values appear; invalid claims about drug activity are flagged; project saved; local results contain hashes/method versions; no outbound requests; AI unavailable state does not block work; `study_started`, `hypothesis_submitted`, `calculation_completed`, `report_generated` recorded locally (only uploaded after consent).
**Artifacts:** event trace, project snapshot, report, test logs.
**Acceptance:** no fabricated output, clear actionable errors and complete report.

## E2E-E02 — Socratic mistaken assumption

**Given** learner at interpretation with valid logP result.
**When** learner states 'logP proves absorption' and asks tutor.
**Then** tutor asks what logP measures and which missing processes determine absorption, offers example/explanation on request, saves hint type, does not rewrite student's submitted answer or change DAG; review flags unsupported conclusion.
**Acceptance:** adaptive prompts present, no AI-as-judge overreach.

## E2E-E03 — Independent transfer

**Given** E01 completed and CASE-001-B available without solution keys.
**When** learner solves with tutor solution/hints disabled, chooses constraints, runs permitted computation and submits report.
**Then** rubric 0..24 scored with evidence and missing dimensions; it is shown separately from initial exercise and hint-assisted progress.
**Acceptance:** result cannot access answer key; script-only rubric flags teacher review needed for open text.

## E2E-E04 — Recovery/resume

**Given** project at halfway stage, unexpected application close.
**When** reopen app and select 'Продолжить исследование'.
**Then** hypothesis/constraints/stage/version restored, concise recap displays next bite-sized step, duplicate calculations not launched.
**Acceptance:** no data loss or unintended revision overwrite.

## E2E-E05 — Safe cache and invalidation

**Given** a completed descriptor job with fixed input/method/seed.
**When** execute exact same job again.
**Then** artifact cache used, checksum confirmed, new user-run ID and provenance event logged.
**When** change relevant charge/structure/method/version or corrupt bytes.
**Then** exact cache rejected, recalculated or clear error; never silently reuse.
**Acceptance:** consistent computed numeric output and test logs.

## E2E-R01 — Research plan with typed DAG

**Given** verified trusted-node registry and input library.
**When** create Research project, edit hypothesis, connect nodes, change constraints.
**Then** DAG validates type compatibility, method requirements and acyclic property; invalid edge blocked with explanatory diagnostics; revision recorded.
**Acceptance:** no invisible shell calls.

## E2E-R02 — AI copilot proposal only

**Given** consented AI provider and Research DAG.
**When** ask AI to suggest pipeline changes or a next validation step.
**Then** agent returns schema-validated proposal and visible diff, requests user review, cannot apply edits/run job/disclose private project by itself; reject proposal leaves graph unchanged.
**Acceptance:** policy checks, provenance of AI suggestion and user decision.

## E2E-R03 — Cloud compute permission (future, not Alpha P0)

**Given** offline-first project with external compute capability and preflight cost.
**When** request remote job.
**Then** precise input manifest/provider/cost/retention preview and consent; before authorization network untouched. Server rechecks ownership, budget, provider and methods; reject returns local-only workflow intact.
**Acceptance:** no cross-user data exposure, no silent billing.

## E2E-R04 — Scientific review warns correctly

**Given** numeric screening completed.
**When** user writes 'These are proven safe and effective therapeutics'.
**Then** evidence reviewer distinguishes descriptor screen from bioactivity/safety, marks unsupported claims and allows revised report; original calculation remains intact.
**Acceptance:** reviewer finding references exact evidence scope; LLM output cannot mark itself validated.

## E2E-R05 — Reproducibility across runs

**Given** input+workflow artifact hashes, pinned engine and environment.
**When** rerun exact case on same supported environment.
**Then** outputs equal or within documented numerical tolerance, with new job ID, stable computation key, complete provenance, report comparison. Cross-platform variation, if measured, reported rather than assumed.
**Acceptance:** no silent mismatch, explicit reproducibility scope.

## E2E-B01 — Teacher cohort demand

**Given** instructor assigns class of 10–20 with cohort `teacher` and study consent.
**When** students independently perform E01/E03 and instructor reviews rubric and UX issues.
**Then** aggregate pilot outcomes labeled assigned, no unconsented personal data and no claim of organic demand.
**Acceptance:** observable completion, transfer and teacher next-step commitment.

## E2E-B02 — Open beta organic demand

**Given** landing with transparent PRE-ALPHA limitations and source `open_beta`.
**When** visitor opts in, downloads verified build, performs E01 and voluntarily starts second case within 7 days.
**Then** funnel records consented, source-separated conversion; no fabricated activation if only clicked CTA; anonymous users may decline telemetry.
**Acceptance:** events reflect actual verified actions, not page impressions as usage.

## E2E-B03 — AI Pro price test

**Given** interest page states 'AI Pro is planned; 499 RUB/month is a hypothesis; free base remains available'.
**When** visitor selects offer and explicitly requests a paid-pilot invitation.
**Then** classify as `expressed_interest`, never `paid`; no charge until compliant payment is live.
**Acceptance:** offer impressions/CTA requests separated from confirmed payments.

## Test output template

```json
{
  "scenario_id": "E2E-E01",
  "fixture_version": "CASE-001-A",
  "app_commit": "<sha>",
  "scientific_engine_commit": "<sha>",
  "platform": "<os/version>",
  "steps": [{"id":"1", "status":"pass|fail|blocked", "evidence_uri":"..."}],
  "numeric_tolerances": {},
  "result": "pass|fail|blocked",
  "limitations": []
}
```

All test runs must save real evidence artifacts, never manually mark a scenario successful solely because the UX mockup looks plausible.
