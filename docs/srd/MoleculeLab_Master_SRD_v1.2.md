# MoleculeLab — Master SRD v1.2 consolidation
Status: Proposed release baseline; UX-D01–D06 approved. Date: 2026-12-20.

## 1. Normative baseline
This is a consolidated addendum, not a replacement for the historical Master SRD v1.0 or v1.1 addendum. The accompanying v1.2 trace retains every original field and requirement. Original stages and dependencies are historical normative scope until a release change is approved. Full-target labels are indicative planning categories, not a topologically validated release schedule. The slice graph is the proposed Desktop 0.1 execution baseline. A slice does not satisfy its parent in full. No evidence is promoted by this document.

## 2. Source inventory
- `Desktop_Design_System.md` — SHA-256 `5c98e3f5643e6c4f230136be39c1361a181dd921d7bc255c9e0c170899867ce6`
- `Information_Architecture.md` — SHA-256 `69179a41eb5a3a750b236c33f2e3072ce009fe9313ed5ba72dd0dae07c6caf63`
- `Interaction_Reference_Matrix.md` — SHA-256 `dd470974170cb8c720019713747ac077ab9eb2763de6a3f88fbc86d4a59e45ed`
- `Product_Vision_v2.md` — SHA-256 `900f69d679733acd228b8c99b9bc3c382115ea3a204df3bb11bbd39013841934`
- `Scientific_Document_Model.md` — SHA-256 `09430d082ecd965d2e40b241b09e361ceb1c8b98b538684c8ce2ffb99cecd25c`
- `Scientific_Template_Registry.md` — SHA-256 `5a41bfebfdd6585f07e87623197413c14c5baf35f24ac33818fbe2c709a7c24d`
- `UX_Interaction_Specification.md` — SHA-256 `5ce0e8953290d4ba7062599aeef8fb953cf951344a64968eb51bac62f8df5d19`
- `User_Journey_Specification.md` — SHA-256 `1467e75fada1697d51e5f571f3dd43decb771778bad1c8cf776f62dfb76bf520`
- `MoleculeLab_requirements_trace_v1.1.csv` — SHA-256 `80fe33523e025f28dbc4dcd94895430ae5da1a8459bcff656bfd0da3b5ba5533`

## 3. Change decisions requiring approval
- CR-01: Separate historical S0–S4 scope from product release slices. Do not delete or downgrade requirements.
- CR-02: EDT-01/06/07 full editing is not a prerequisite for read-only import/view. D03 uses bounded parsing and inspection; full EDT dependency edges remain.
- CR-03: QM-01 full quantum workbench is deferred from Desktop 0.1; retain H3 evidence and H2O follow-up independently.
- CR-04: WF-03 editable graph and GUI-02 full modes deferred; fixed typed templates and wizard required. Graph preview optional, never a fake executable editor.
- CR-05: AI-01 and HUB-02 live AI/network retrieval not release gates; offline local operation required. No public REST/MCP requirement for the desktop slice of ARC-01.
- CR-06: Pull bounded DES-04/DAT-07/WF-05, packaging, security and accessibility into 0.1; do not claim full parent closure.
- CR-07: Conformer and extra file imports conditional; explicit absence of coordinates is valid, fabricated geometry is not.

## 4. Approved UX constraints
UX-D01 document-centric; D02 collapsible panels; D03 minimalist scientific editor; D04 template → wizard → graph (full graph later); D05 optional contextual Copilot (later); D06 balanced density. Apply actual controls and keyboard routes; future capabilities hidden. Exact visual tokens remain proposed.

## 5. Desktop 0.1 release slices
### D01 — Shared Rust service and versioned molecule/task contracts; pinned local provider
Parents: ARC-01 ARC-02 ARC-03 ARC-04 XPL-01. Slice prerequisites: -. Scope: required.

Acceptance: CLI and Tauri use identical normalized request; invalid units and unsupported capability blocked.

### D02 — Local project, immutable revisions, artifacts and manifest
Parents: DAT-01 DAT-02 DAT-03. Slice prerequisites: D01. Scope: required.

Acceptance: Save/reopen exact hashes; interrupted write and corrupt artifact tests; historical result retained.

### D03 — SMILES import, validation and structure inspection; 3D only with valid coordinates
Parents: EDT-02 EDT-03 VIZ-01. Slice prerequisites: D01 D02. Scope: required.

Acceptance: Valid/invalid fixtures; explicit geometry absence; selection and camera do not alter revision.

### D04 — T01 qualified descriptor calculation through production provider
Parents: DES-01 NFR-01 NFR-05. Slice prerequisites: D01 D03. Scope: required.

Acceptance: Compare supported descriptors against independent harness; record method units versions and limitations.

### D05 — Fixed typed workflow, review, local bounded execution and exact cache
Parents: WF-01 WF-02 WF-04 WF-07 CPU-01 NFR-02 NFR-03 API-01. Slice prerequisites: D01 D02 D04. Scope: required.

Acceptance: Reject stale approval; enforce supported resource limits; failure/cancel not success; cache invalidation tested.

### D06 — Document shell, collapsible panels, contextual commands and template wizard
Parents: GUI-01 GUI-02 GUI-03 GUI-04 XPL-01. Slice prerequisites: D03 D05. Scope: required.

Acceptance: UX-D01–D06 applicable scope; keyboard, focus, light/dark, error and empty states; no future placeholders.

### D07 — T02 curated dataset screening and basic worksheet
Parents: DES-04 DAT-07 WF-05 VIZ-03. Slice prerequisites: D04 D05 D06. Scope: required.

Acceptance: Approved 12–20 molecules; per-row errors unknown; expected filter membership; Case001 and independent transfer.

### D08 — T03 reproduce, compare and export CSV/JSON/HTML with manifest
Parents: DAT-03 DAT-04 GUI-05 WF-04. Slice prerequisites: D02 D05 D07. Scope: required.

Acceptance: Exact input revision and provider; stale/corrupt/missing provider handling; verified exported hashes.

### D09 — Pinned dependencies, security and Windows x64 package
Parents: NFR-04 NFR-06 GUI-06 XPL-02 XPL-03. Slice prerequisites: D01 D06 D08. Scope: required.

Acceptance: Lockfiles, license/SBOM review, CI matrix, clean packaged offline J01–J04, artifact SHA and source commit.

### C01 — T04 conformers within qualified domain
Parents: EDT-04. Slice prerequisites: D03 D05. Scope: conditional.

Acceptance: Seed/count, mapping, stereo and geometry invariants; no optimization claim.

### C02 — T05 additional local file formats
Parents: EDT-03. Slice prerequisites: D03. Scope: conditional.

Acceptance: Per-format import and explicit loss policy; raw source preserved.

## 6. New requirements
- **UX-01** (0.1): Document context and collapsible panels; minimalist balanced density. Dependencies: GUI-01. Acceptance: UAT-06/07; UX-D01/02/03/06.
- **UX-02** (0.4): Template/wizard/graph share typed workflow identity; graph round-trip lossless or blocked. Dependencies: WF-01 WF-07. Acceptance: UAT-02/08; editable graph later.
- **UX-03** (0.9): Optional contextual Copilot; explicit revision attachment and restore inspector. Dependencies: AI-01 GUI-01. Acceptance: UAT-09; no mandatory AI.
- **TPL-01** (0.1): Versioned capability-filtered scientific template registry. Dependencies: WF-01 ARC-03. Acceptance: T01–03 executable; conditional and future hidden until qualified.
- **RXN-01** (0.2): Reaction document participants, stoichiometry, arrows, conditions and annotations. Dependencies: EDT-01 EDT-02. Acceptance: Balance fixtures; drawing distinct from feasibility.
- **DOE-01** (0.7): Experiment design factors, levels, responses, constraints, blocks, replicates and seed. Dependencies: DAT-07 WF-05. Acceptance: Deterministic factorial matrix; invalid combinations rejected.
- **DOE-02** (0.7): Design analysis ANOVA/regression, response surfaces and uncertainty. Dependencies: DOE-01 VIZ-03. Acceptance: Independent statistical fixtures; assumptions and missingness explicit.
- **LAB-01** (0.8): Apparatus drawing with equipment identity and typed connections. Dependencies: ARC-02 RXN-01. Acceptance: Round-trip diagram; drawing-only objects cannot execute.
- **LAB-02** (0.8): Qualified physical model binding, units, balances and simulation. Dependencies: LAB-01 THM-05. Acceptance: Independent conservation and analytical fixtures; invalid connections blocked.
- **LAB-03** (0.8): Virtual experiment sensor outputs, errors and raw observations. Dependencies: LAB-02 SPC-06. Acceptance: Reference sensor models and reproducible seed; simulated vs observed labeled.
- **EDU-01** (0.1): Case001 and independent transfer with separate reasoning evidence. Dependencies: DES-01 DAT-02. Acceptance: Approved original assets and rubric; no fabricated feedback.

## 7. Scientific and engineering acceptance
Preserve H1–H3 and existing F0–F8/G0–G5 gates; do not substitute this matrix for their original definitions. D01–D09 are all required. C01/C02 may be omitted with capability disabled and reason recorded. T01–T03 and J01–J04 are the required user journeys; T04/T05 and J05/J06 conditional. Qualification is method/domain-specific, not a global engine claim. Golden data never used as production output. Reuse evidence only when input, method, provider, comparator and environment remain applicable; conservative impact closure and mandatory release checks. Distinguish implementation, integration, scientific qualification and packaged acceptance. Record actual run status, logs, source commit, artifact hash and limitations. No fabricated user feedback or timing. Missing original Case001 assets block formal acceptance. No public distribution until license/security/package gates pass.

## 8. Execution and change control
Approve CR-01–07 before treating slices as release baseline. Audit current GitHub branch/PR and reconcile any newer trace rows/evidence before committing. Implement dependency-ready D01–D09, reuse existing services, test changed scope, update evidence and continue. No parallel scientific model, new framework or upstream modifications without approval. Do not mark parent complete from slice evidence. Future full-target labels must be reconciled with original dependency graph before each release; cross-release prerequisites can require earlier bounded slices. Current local source snapshot only; no repository mutation or live scientific test performed.
