# MoleculeLab — User Journey Specification
**Version:** 1.0 | **Date:** 2026-12-20 | **Status:** Proposed acceptance journeys; UX-D01–D06 approved

## UJ-01 — Interaction baseline
One active scientific document; contextual toolbar; collapsible project explorer; inspector and Copilot share optional right region; results/jobs drawer closed until requested or a result requires attention. Balanced density, minimalist editor. Templates → wizard → graph share workflow identity. No AI required. Future features hidden in production. Use existing design tokens and keyboard conventions from Desktop_Design_System.md v1.1. Companion: Scientific_Template_Registry.md. This is a testable design specification, not a report of executed usability tests.

## UJ-02 — Journey map
| ID | User goal | Template | Release gate | SRD anchors |
|---|---|---|---|---|
| J01 | Create project and inspect molecule | T01 input | Required 0.1 | GUI-01, DAT-01, EDT-03, VIZ-01 |
| J02 | Calculate and understand properties | T01 | Required 0.1 | DES-01, ARC-03, WF-07 |
| J03 | Screen dataset and complete Case001 | T02 | Required 0.1 | GUI-02, DES-01, WF-01, DAT-03 |
| J04 | Save, reopen, reproduce and export | T03 | Required 0.1 | DAT-01–03, WF-04 |
| J05 | Inspect conformers | T04 | Conditional | EDT-04, VIZ-01 |
| J06 | Import structure file | T05 | Conditional | EDT-03, NFR-04 |
| J07 | Draw molecule and reaction | T06 | Future | EDT-01, EDT-02, EDT-09 |
| J08 | Configure quantum calculation | T08–T11 | Future | QM-01–06, VIZ-04 |
| J09 | Build reusable pipeline | T12 | Future | WF-01, WF-03, WF-05, WF-06 |
| J10 | Analyze scientific data | T15–T16 | Future | SPC-06–08, VIZ-03 |
| J11 | Design experiment | T21–T22 | Future | DAT-07, WF-05; new DoE requirements |
| J12 | Construct and simulate apparatus | T23–T25 | Future | THM-05–06; new laboratory requirements |
| J13 | Request AI assistance | T26 | Future | AI-01, AI-03, AI-06 |

## UJ-03 — Required journeys (Given / When / Then)
### J01 — First project
Given a clean offline packaged application, user chooses New Project, local location and title; opens a molecule document, pastes SMILES, previews parsed identity, confirms import, switches 2D/3D where geometry is available, selects atom and inspects properties. Then project contains validated immutable input revision and source; no network or AI required. No geometry: show explicit absence and qualified generation action only if available. Invalid input: retain editable text and diagnostic, publish no invalid revision. Camera/selection changes do not change scientific hash. Save/reopen preserves identity. Acceptance: keyboard route and mouse route, actual local persistence, no fake 3D coordinates.

### J02 — First scientific result
Given J01 valid input, choose Calculate or T01 template; wizard binds input, displays method, selects supported descriptors, reviews provider, units, limitations and local resource estimate; user confirms. Job drawer shows actual status; result document opens with values, methods, units and provenance. Unsupported provider: block before run with actionable reason. Failure/cancel: no successful numerical result; preserve diagnostics. Editing scientific input after review invalidates plan. Acceptance: actual Rust path, matching qualified reference, immutable result, no silent substitutions. Graph not needed for completion.

### J03 — Case001 screening and independent transfer
Given approved curated dataset (12–20 molecules) and original Case001 criteria, open dataset, select T02, review columns/thresholds/missingness, confirm, inspect per-row results, sort/filter, explain inclusion/exclusion and export report. Use separate transfer dataset/task without revealing answer before submission. Record learner reasoning and observed completion separately from scientific correctness. If original case assets missing, block formal Case001 acceptance rather than inventing replacement. Partial row failures remain visible as unknown; table sort is view state. Acceptance: expected reference membership, deterministic filter, raw data retained, independent transfer rubric from approved case, offline packaged end-to-end evidence. No invented learner feedback.

### J04 — Reproducibility
Given saved project and result, close/reopen; navigate from result to exact input revision, method and provider; choose Reproduce, review whether cache or fresh execution, confirm, compare and export. Edit molecule via supported replacement/import: new revision, old result stays historical and current dependent view marked stale. Corrupt artifact: integrity error, no silent replacement. Missing provider: explicit blocked state. Acceptance: hashes, provenance and result identity preserved; export manifest verified; interrupted write recovery; no dangling result. Save failure retains dirty state and actionable error.

## UJ-04 — Conditional journeys
J05: choose T04 → set seed/count → review → execute → compare generated geometries → inspect origin and atom mapping → save. Gate each supported chemistry domain; no claim of optimization or cross-engine coordinate equality. J06: choose local file → format/size checks → parse preview → explicit loss review → confirm → inspect. Reject unsupported formats or loss outside allowed policy; preserve raw source. Neither journey is required to fake functionality for release.

## UJ-05 — Future journeys and interaction patterns
J07: draw atoms/bonds/rings with contextual tools, undo/redo, validate stereo and valence, arrange participants and arrows, review balance; export drawing separately from scientific graph. J08: choose geometry and electronic state, method/basis, convergence and resources, run, inspect convergence and qualified orbital fields. J09: open template in wizard then graph, add typed nodes, connect compatible ports, validate and review execution; return to wizard only if lossless. J10: import raw spectrum/table, choose preprocessing/calibration, review units, inspect residuals/uncertainty, export derived revision. J11: define question, factors/levels/constraints, responses, replicates/blocks/seed, generate run matrix, review feasibility, link observations or simulation, analyze and report. J12: draw apparatus, connect typed ports, assign qualified models, review balances and conditions, run virtual experiment, inspect sensor outputs; drawing-only objects cannot execute. J13: open optional Copilot, attach explicit document revisions, request plan, review typed proposal and egress, approve validated action or dismiss; restore inspector. None of these routes implies implementation readiness.

## UJ-06 — State transitions and recovery
| State | User-visible behavior | Required invariant |
|---|---|---|
| Empty | Explain next relevant action | No fake project/results |
| Invalid | Inline diagnostic and correction | No execution |
| Blocked | Missing capability/evidence and recovery | No silent fallback |
| Queued/running | Actual job state and supported cancel | Duplicate submission prevented |
| Failed/nonconverged | Diagnostic and method context | No success values |
| Cancelled | Terminal status after confirmed stop | No partial output labeled success |
| Stale | Current input differs; historical result accessible | Original result unchanged |
| Corrupt | Integrity failure and recovery options | No silent recomputation |
| Dirty/save failed | Unsaved marker and close protection | User edits retained |

## UJ-07 — Acceptance matrix for UX testing
| Test | Journey | Observable pass condition |
|---|---|---|
| UAT-01 | J01 | New/open/import/inspect offline; valid and invalid paths |
| UAT-02 | J02 | Complete wizard without AI or graph; review all scientific defaults |
| UAT-03 | J02 | Actual result matches qualified production contract; blocked and failed paths |
| UAT-04 | J03 | Approved Case001 and transfer completed; row failures visible |
| UAT-05 | J04 | Reopen exact historical result; export integrity; stale and corrupt states |
| UAT-06 | J01–04 | Explorer and inspector collapse/restore; keyboard access; visible focus |
| UAT-07 | J01–04 | Context commands follow active document; no future placeholders in production |
| UAT-08 | J02/J09 | Wizard/graph share revision and parameters; no lossy conversion (graph conditional) |
| UAT-09 | J13 | Copilot optional, context explicit, restores inspector (future) |
| UAT-10 | J01–04 | Windows x64 packaged clean launch and offline execution, artifact/source hash |

Measure task completion, time to first valid result, errors/recovery, unnecessary panel switches, startup and memory on recorded hardware. Establish baseline before setting performance thresholds; no invented usability scores. Proposed viewport checks: 1280×800 and 1920×1080, keyboard-only and light/dark. Record screen evidence and exact build. Distinguish prototype, integration and packaged acceptance. Map to existing F0–F8/G0–G5 gates without replacing them.

## UJ-08 — Handoff
Implement J01–J04 vertical slice first. J05/J06 only after capability evidence. Use existing Rust services and Tauri/React shell, no parallel scientific model. Keep one SRD trace and reference harness. Reconcile any stage conflicts (e.g. S1 full editor, graph, QM, AI requirements vs bounded Desktop 0.1) in decision register; do not silently downgrade or close them. Next: SRD v1.2 addendum and release acceptance matrix after scope approval and current repository audit.
