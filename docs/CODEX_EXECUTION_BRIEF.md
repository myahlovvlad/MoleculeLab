# Codex execution brief — MoleculeLab Product Validation Alpha 0.1

Repo: `https://github.com/myahlovvlad/MoleculeLab`
Baseline: ML-001 through ML-022 in DECISION_REGISTER and linked docs.

## Mission

Build an actual **offline-capable Educational Vertical Slice** for beginner computational chemistry: a reproducible molecular candidate screening research exercise from hypothesis to scientific limitations and report, then a **new independent transfer task**.

The objective of the alpha is to **test product demand and learning feasibility**. A detailed architecture document, mock UI or untested binary alone is NOT acceptable as implemented alpha.

## Work contract

- Inspect repository first and respect existing docs.
- Review source trees and tests of `comp-chem`, `q2sc-platform` and `Computational-chemistry_course`. Record legal/technical provenance before reuse. Do not change upstream.
- Commit in small auditable changes, link to corresponding Gates/issues.
- Document assumptions and blockers; no fake successful commands, test summaries, benchmark numbers, time savings or customer evidence.
- No hidden telemetry; local by default; user opt-in for any upload.
- Never generate claims of therapeutic effects from only physicochemical descriptors.
- Keep AI optional; user consent and typed capabilities; no arbitrary AI-run shell.

## Implementation sequence

**Gate 0** (0–4h): setup Rust workspace + Tauri frontend starter and CI baseline; audit source and pin selected dependency.
**Gate 1** (4–16h): command-line real molecule import/validation/descriptors → selection + transparent results; golden tests and unsupported status.
**Gate 2** (16–26h): versioned typed RWIR/DAG, data persistence, checksum, provenance, exact cache and invalidation tests.
**Gate 3** (26–38h): functional guided UX with hypothesis, constraints, science review/report and Socratic learning prompts, plus independent transfer assessment.
**Gate 4** (38–44h): opt-in analytics instrumentation, class/open-beta cohort attribution and consent; beta onboarding.
**Gate 5** (44–48h): real desktop build, offline E2E, security regression, honest release notes and scientific limitations.

If G1 fails, reduce scope of UI instead of inventing numbers. If no tested release build, mark PRE-ALPHA, never imply public beta ready.

## Key method rules

- Real numeric calculations, no mocked descriptor outputs masquerading as real.
- Supported methods only, proven with independent fixtures and tolerances.
- Small library 12–20 compounds with traceable sources.
- Pareto only with justified multiobjective problem.
- Distinguish computational result, scientific verification and external experimental evidence.
- Cache never implies validation, inputs/versions/units all in key/provenance.

## Teacher + open beta simultaneously

Provide tester README, sample task, independent task, bug/feedback form, opt-in telemetry and two source tags `teacher`, `open_beta`. Track actual completion, transfer and voluntary return independently. No fabricated testimonials, pilot outcomes or prices. For paid AI Pro 499 RUB offer, explicitly label it planned and collect genuine nonbinding interest only until legal payment setup exists.

## Never block core education behind managed AI

Free verified scientific calculators, local projects, report export and scripted tutor. DeepSeek optional later. BYO model possible without charging rent for own ChatGPT plan; comply with current provider auth terms.

## Done criteria

One novice can complete one valid screening case, justify why candidates were included/excluded, name limitations, export/reopen report, and independently attempt changed problem with offline software. Logs of tests and platform build are stored.

## Report output

Produce `docs/ALPHA_RELEASE_REPORT.md` with sections IMPLEMENTED / TESTED / VERIFIED FOR SCOPE / PARTIAL / NOT IMPLEMENTED, commit SHA, OS build evidence, scientific benchmark results, blockers, security notes, and explicit readiness decision. List no untested implementation as complete.
