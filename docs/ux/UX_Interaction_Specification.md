# MoleculeLab — UX Interaction Specification

**Status:** Proposed | **Date:** 2026-12-20 | **Companion:** Product_Vision_v2.md

## UX-01 — Interaction architecture
A stable desktop shell hosts typed scientific documents. The active document and selection determine available commands. Avoid a permanent ribbon containing every scientific feature. Use a central canvas, compact top command bar, collapsible project tree, contextual inspector and on-demand jobs/results drawer. Copilot is a dismissible side panel, never the default main workspace.

```text
 Menu / command search / current document actions
 ┌───────────┬──────────────────────────────┬─────────────┐
 │ Project   │ Document tabs                │ Inspector   │
 │ tree      │                              │ (on demand) │
 │           │ Active scientific canvas     │             │
 │           │                              │             │
 └───────────┴──────────────────────────────┴─────────────┘
 Status / jobs / results / provenance (expandable)
```

Default opening: recent projects or a new project, then the active document. Restore layout per user; do not persist transient selection as scientific data. At narrow widths collapse side panels before reducing canvas usability. No fixed requirement to show all panels simultaneously.

## UX-02 — Navigation and commands
| Mechanic | Expected behavior |
|---|---|
| Project tree | Open documents, rename, group, inspect dependencies; deletion warns about dependents |
| Tabs | One active document; dirty marker; close prompts for unsaved changes |
| Command palette | Search only available commands; disabled commands explain prerequisites |
| Context menu | Actions relevant to selected object; no hidden destructive defaults |
| Inspector | Properties and applicable parameters; advanced settings collapsed |
| Jobs drawer | Actual status, progress if measurable, cancellation capability, errors |
| Undo/redo | Supported document edits only; never pretend to undo an executed external calculation |

Proposed shortcuts: Ctrl/Cmd+N/O/S, Ctrl/Cmd+Z, platform redo convention, Ctrl/Cmd+K command palette, Escape cancel active tool. Respect text input focus and OS conventions. Destructive actions require appropriate confirmation. Keyboard focus is visible; tooltips and accessible names accompany icons.

## UX-03 — Molecular interaction
Inspired by Avogadro, ChemDraw and ChemSketch. 0.1 provides import, inspect, selection and viewing; editing is incremental in 0.2.

| Action | Interaction | Scientific rule |
|---|---|---|
| Import | Paste SMILES or choose supported file | Preview identity and loss warnings before commit |
| Select | Click atom/bond; later multi-select and marquee | Stable atom IDs across views |
| Navigate 3D | Drag rotate, pan gesture, wheel zoom, fit command | Camera changes do not modify coordinates |
| Draw atom/bond | Contextual element and bond tools | Validate valence; unsupported chemistry explicit |
| Change stereo | Explicit wedge/dash or stereo command | Preserve or flag stereochemical information |
| Clean 2D | Separate layout command | No change to chemical identity |
| Generate conformer | Method/seed dialog or template | New geometry revision; not labelled optimized |
| Optimize | Select qualified method, review, run | New geometry with convergence status |

2D and 3D views share selection and molecular identity. A graph edit invalidates dependent geometry unless compatibility is established. A 3D camera operation never invalidates calculations. Distinguish imported, generated and optimized coordinates.

## UX-04 — Reaction and laboratory documents
Reaction canvas supports reactants/products, arrows, conditions, coefficients, annotations and templates. Balance checking is separate from drawing. Curved arrows and annotations are not evidence of mechanism. Laboratory canvas supports equipment palette, drag/drop, ports, connections and parameter inspector. Distinguish drawing-only components from executable models. Validate connection compatibility, units, boundary conditions and missing parameters before simulation. Do not show animation as physical prediction unless backed by a qualified model. Simulated measurements are labelled and never overwrite real observations.

## UX-05 — Calculation setup
Use three levels with one underlying workflow representation:
1. Template: choose a qualified task and required input; show method and defaults.
2. Wizard: input → method → parameters → applicability → resource review → run.
3. Graph: edit typed nodes, ports and dependencies; inspect node parameters and validation errors.

The wizard and graph edit the same revision where representable. Advanced graphs that cannot be represented by a wizard must remain intact; never silently discard nodes. Preview identifies exact inputs, method, provider, resources and external data transfers. Editing a preview invalidates its approval. No silent method substitution. Show queued/running/succeeded/failed/cancelled/blocked and stale results separately. Nonconvergence is not success. Results include units, method, limitations and provenance.

## UX-06 — Data and experiment design
Worksheet uses typed columns, explicit units, missing values, selection, sorting, filters and charts. Formula evaluation uses a bounded deterministic expression language, not arbitrary code. Preserve raw data; derived columns record expressions and dependencies. Experiment Designer wizard: question → factors/levels → responses → constraints → design → randomization/replicates → review → export or execute. Show run count and design limitations before generation. Start with simple factorial designs when the module is implemented; add response surfaces and Bayesian optimization only after qualification. Observed, simulated and predicted responses are distinct.

## UX-07 — Copilot interaction
ChatGPT-inspired conversation is contextual to explicitly selected project documents. Show attached context, allow removal, and distinguish explanation from proposed action. Structured proposals appear as editable previews with a diff, method, cost/resource estimate and egress notice. Approval applies to the exact immutable plan. AI cannot directly mutate scientific results, execute shell commands or bypass validation. No AI is required for core tasks. Unavailable providers yield a clear error and deterministic alternatives where available.

## UX-08 — Template registry
Each template declares ID/version, purpose, input contract, workflow, defaults, applicability, required capabilities, expected outputs, evidence references and limitations. Initial templates: molecular properties and molecular screening. Later: conformer search, single point, optimization, spectra, calibration, kinetics, DoE. Hide unavailable templates by default or clearly label them as unavailable; never present future features as working.

## UX-09 — Visual and accessibility rules
Use compact typography, consistent spacing, restrained semantic colors, text labels for ambiguous icons, light/dark support where existing design system permits, and scalable canvas controls. Color alone must not communicate errors or molecular identity. Provide keyboard alternatives for essential actions and accessible tables. Preserve scientific notation and units. Long-running tasks must not freeze the UI. Show progress only when measurable; otherwise show indeterminate state.

## UX-10 — Acceptance scenarios
| ID | Scenario | Observable acceptance |
|---|---|---|
| UX-A01 | Open project and import SMILES | Actual structure appears; invalid input has actionable error |
| UX-A02 | Calculate properties | Production service executes; values and units match applicable Golden references |
| UX-A03 | Save/reopen | Same document revisions and results are restored |
| UX-A04 | Change input | Dependent results become stale; unrelated results remain valid |
| UX-A05 | Navigate canvas | Camera manipulation leaves scientific input hash unchanged |
| UX-A06 | Offline session | Core workflow completes without AI/network |
| UX-A07 | Case001 transfer | User can apply reasoning to unseen molecules; actual assessment evidence retained |
| UX-A08 | Unsupported format | Loss or rejection is explicit; no false round-trip claim |
| UX-A09 | Job failure | Error and recovery path shown; no fake successful result |
| UX-A10 | Future workflow/AI | Stale approval rejected; graph/wizard preserve semantics; no unapproved side effects |

UX-A01–09 apply where relevant to Desktop 0.1; UX-A10 is conditional on future features. Test actual packaged UI, not only screenshots. Record task success, time, errors and observed confusion in pilot sessions; thresholds require a measured baseline and approval.

## UX-11 — Implementation boundary
Extend existing React/TypeScript/Tauri components and Rust services. Do not duplicate scientific algorithms in frontend code. No custom renderer, generalized command framework or complete design system without a demonstrated need. The interaction references are conceptual; verify specific gestures and shortcuts during prototype review. Related model: `Scientific_Document_Model.md`.
