# Alpha 0.1 release plan: Educational Vertical Slice

**Purpose:** test whether real novice students complete and value an authentic, scientifically valid research workflow. A polished demo without a functioning scientific pipeline is not an Alpha release.

## 48-hour engineering budget (conditional, not a promise)

| Gate | Time budget | Deliverable | Go / No-go evidence |
|---|---:|---|---|
| G0 Repo + reuse audit | 0–4 h | Cargo/Tauri bootstrap, license and compatibility audit, CI skeleton | Builds; origin and pinned SHA of reused code recorded |
| G1 Scientific CLI | 4–16 h | real molecule import, validated descriptors, filter, meaningful trade-off report | fixture-based expected values, error conditions, replayable run |
| G2 RWIR + persistence | 16–26 h | typed DAG; SQLite/artifact cache; provenance; project save/reopen | change parameter invalidates key; corrupt artifact rejected |
| G3 Learning UX | 26–38 h | guided case, hypothesis, graph view, results, Socratic tutor, transfer assessment | one user can go end-to-end without CLI or internet |
| G4 Demand instrumentation | 38–44 h | opt-in event log, consent, tester build, feedback path and beta interest capture plan | events recorded locally; minimal consented export demonstrated |
| G5 RC verification | 44–48 h | tested installer/archive, release notes, known issues, trial instructions | P0 accepted with logs on actual OS; otherwise PRE-ALPHA |

## P0 must-have

- Fully local, real computation over curated 12–20 molecule dataset.
- Tested descriptors (MW, HBD, HBA; TPSA/logP only if verifiable).
- Typed workflow, editable constraints, explained excluded candidates.
- Scoped scientific review: descriptor filters ≠ pharmacology.
- Persistence, artifact checksums, provenance and trustworthy cache invalidation.
- Guided educational steps and **one independent transfer question**.
- Reproducible report and **at least one demonstrated desktop build**.
- Local opt-in event tracking, basic privacy statement, testing instructions.

## P1 stretch

DeepSeek integration under explicit consent/budget, stronger 2D/3D graphics, drag-and-drop DAG, another desktop OS; **not** blocking G5.

## P2 out-of-scope

Actual subscriptions, institutional LMS, Codex OAuth, full Cloud Harness, remote heavy quantum chemistry, user scripts, syncing/merging, Android/iOS production releases, multilingual curriculum at scale.

## Milestone tests

1. Given fixture SMILES and a valid parameter set, descriptors match independently sourced references in documented tolerances; unsupported values explicitly unavailable.
2. Constraint change changes shortlist predictably, and reason for every exclusion is rendered.
3. Identical computation and compatible environment gives cache hit; meaningful parameter/method change gives miss.
4. Offline close/reopen preserves hypothesis, inputs, outputs, evidence and progress.
5. Importing malicious/unexpected strings cannot trigger shell/network execution.
6. Deliberately wrong graph edge rejected with understandable reason.
7. Student can produce a report with model assumptions, provenance and unknowns.
8. Independent transfer task administered without AI answer leakage.
9. No remote data transfer before explicit opt-in.
10. Demonstrated actual release binary, not only frontend screenshot.

## Release artifacts

README, build and test logs, scientific test report, known limitations, SHA of release commit, installers or archive of supported OS, onboarding guide, consent/privacy material, feedback route, pre/post-test forms and cohort tags.

## Distribution policy

Release to controlled teacher cohort first; open beta may start in parallel as **opt-in** access with explicit PRE-ALPHA safety and capability limitations. Label what is functional, what is planned, and what is scientifically validated.

## Risk cut line

When G1 scientific core fails, stop UI broadening. When G2 fails, ship no research reproducibility claim. When G3 fails, call it engine prototype not education product. When G4 unavailable, run manual observation and consented questionnaires; don't invent analytics.
