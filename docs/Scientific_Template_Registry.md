# MoleculeLab — Scientific Template Registry
**Version:** 1.0 | **Date:** 2026-12-20 | **Status:** Proposed release scope; UX-D01–D06 approved

## STR-01 — Purpose
A template is a versioned scientific workflow, not a screen, a prompt or a separate calculation engine. Templates, wizard and graph share the same typed workflow identity. The registry exposes only capabilities supported by the installed, qualified production path. A template definition is not evidence of implementation or scientific acceptance.

Sources: Product_Vision_v2.md, UX_Interaction_Specification.md, Scientific_Document_Model.md, Information_Architecture.md v1.1, Interaction_Reference_Matrix.md v1.1, Desktop_Design_System.md v1.1, local MoleculeLab_requirements_trace_v1.1.csv. Current repository HEAD and qualification artifacts have not been rechecked.

## STR-02 — Registry and execution contract
Each template declares stable ID/version, title, scientific question, input types and cardinality, required capabilities, parameter schema with units/defaults/constraints, typed DAG, output types, applicability, failure policy, resource policy, qualification evidence references, release eligibility and SRD mappings. Resolve existing Rust contracts before adding fields. No second scheduler or chemistry implementation in TypeScript.

Lifecycle: select → instantiate draft → bind exact document revisions → configure → validate → preview method, provider, resources and limitations → authorize plan hash → execute → inspect → persist/export. Editing scientific parameters invalidates approval. Opening a graph never discards unsupported nodes; wizard becomes read-only if it cannot represent the graph. Camera/panel changes are not scientific edits.

Eligibility: REQUIRED = proposed Desktop 0.1 acceptance scenario, not current availability; CONDITIONAL = enable only after explicit capability and integration gates; FUTURE = hidden from production catalogue. Missing evidence/provider blocks execution. No fallback to illustrative data, silent method substitution or AI-generated numerical outputs.

## STR-03 — Catalogue
| ID | Task | Eligibility / proposed increment | SRD anchors |
|---|---|---|---|
| T01 | Molecular properties | REQUIRED 0.1 | DES-01, EDT-03, ARC-03 |
| T02 | Molecular screening / Case001 | REQUIRED 0.1 | DES-01, DAT-01, WF-01, WF-07 |
| T03 | Reproduce and export result | REQUIRED 0.1 | DAT-02, DAT-03, WF-04 |
| T04 | Generate conformers | CONDITIONAL 0.1 | EDT-04, VIZ-01 |
| T05 | Import structure file | CONDITIONAL 0.1 | EDT-03, NFR-04 |
| T06 | Reaction drawing and balance | FUTURE 0.2 | EDT-01, EDT-02, EDT-09; balance extension |
| T07 | Geometry optimization | FUTURE 0.2/0.3 | EDT-05, QM-04 |
| T08 | RHF single point | FUTURE 0.3 | QM-01, NFR-02 |
| T09 | UHF/DFT/xTB single point | FUTURE 0.3 | QM-02, QM-03 |
| T10 | Orbitals and density | FUTURE 0.3 | QM-06, VIZ-04 |
| T11 | Frequencies and IR | FUTURE 0.3/0.5 | QM-05, SPC-03 |
| T12 | Batch workflow and parameter sweep | FUTURE 0.4 | WF-03, WF-05, WF-06 |
| T13 | Similarity and clustering | FUTURE 0.4 | DES-02, DES-03 |
| T14 | UV-Vis prediction | FUTURE 0.5 | SPC-01, SPC-02 |
| T15 | Experimental spectrum analysis | FUTURE 0.5 | SPC-06, SPC-07 |
| T16 | Calibration and uncertainty | FUTURE 0.5 | SPC-08, NFR-02 |
| T17 | Thermochemistry and equilibrium | FUTURE 0.5 | THM-01, THM-03, THM-06 |
| T18 | Reaction / enzyme kinetics | FUTURE 0.5 | THM-04, THM-05 |
| T19 | Molecular dynamics | FUTURE 0.6 | MD-01, MD-02, MD-03 |
| T20 | Docking and pose analysis | FUTURE 0.6 | BIO-01, BIO-03, BIO-04 |
| T21 | Factorial experiment | FUTURE 0.7 | DAT-07, WF-05; DoE extension |
| T22 | Response surface / optimization | FUTURE 0.7 | DAT-07, DES-06; DoE extension |
| T23 | Virtual titration | FUTURE 0.8 | THM-06; laboratory extension |
| T24 | Virtual UV-Vis experiment | FUTURE 0.8 | SPC-06, SPC-08; instrument model extension |
| T25 | Apparatus and reactor simulation | FUTURE 0.8 | THM-05; equipment model extension |
| T26 | AI-assisted research plan | FUTURE 0.9 | AI-01, AI-03, AI-06 |

Release numbers are proposals, not replacements for SRD stages. Anchors indicate related requirements, not complete coverage. New reaction balance, DoE and laboratory requirements need explicit SRD additions.

## STR-04 — Desktop 0.1 executable specifications
### T01 — Molecular properties
Question: what are the declared molecular descriptors of this structure? Input: one validated Molecule revision, explicit hydrogen convention. DAG: Validate → Calculate → Result. Parameters: descriptor set (formula, average MW Da, HBD/HBA counts, TPSA Å², Crippen logP dimensionless only if qualified); method definitions read-only in basic mode. Provider: pinned qualified comp-chem operation. Output: typed values, method IDs, units, diagnostics, provenance. No inferred pKa, solubility or pharmacological activity. Acceptance: production path agrees with applicable reference cases under recorded tolerances; invalid or unsupported inputs rejected; unavailable values are not zero. Reported H1/H2 evidence is candidate evidence, not fresh verification.

### T02 — Molecular screening / Case001
Question: which molecules meet explicit descriptor criteria? Input: approved 12–20 molecule dataset with stable row IDs, raw source and exact revisions. DAG: Import → Validate → Calculate per row → Filter → Worksheet → Report. Wizard: dataset, descriptors, comparison operators and thresholds, missing-value policy (default unknown, never pass silently), review. Use approved Case001 criteria; do not invent them if unavailable. Output: per-row values, pass/fail/unknown and reason, retained failures, report and independent transfer exercise. Acceptance: deterministic membership and ordering, same result on reopen, no hidden exclusion, offline completion, independently interpreted transfer task. Thresholds are screening rules, not clinical conclusions.

### T03 — Reproduce and export
Input: immutable Result/Calculation revision. DAG: Resolve inputs → Verify hashes → Resolve exact provider/method → Preview → Reuse valid cache or execute → Compare → Export. Explicitly distinguish cache reuse from new execution; no promise of bitwise equality for floating point across platforms. Missing engine or artifact blocks reproduction, never silently replaces it. CSV/JSON and report manifest include units, parameters, provenance and missingness; historical results retained. Acceptance: export/import integrity, corruption rejection, exact historical input resolution, separate new run identity.

### T04 — Conformer generation (conditional)
Input: qualified molecule revision; parameters algorithm/version, seed, count, constraints where supported. Output: mapped Geometry revisions, origin generated, diagnostics, optional qualified energy only. Gate: actual integration and applicable reference scope; reported six-fixture checks do not close full EDT-04. Compare identity, stereo, distances, clashes and within-engine reproducibility, not coordinate equality across different algorithms. Unsupported chemistry blocks. No optimized label without optimization evidence.

### T05 — Structure file import (conditional)
Input: local file and declared/detected format; preview parser, units, atom mapping and loss report. Preserve raw bytes; validate paths/size/schema. Explicitly distinguish geometry-only import from chemical graph import. SDF stereo/map losses and unsupported native exporters must not be concealed. Enable each format separately after production integration and qualified semantic checks. Output: molecule/geometry revision or explicit rejection.

## STR-05 — Future scientific contracts
| IDs | Key parameters and outputs | Qualification before exposure |
|---|---|---|
| T06 | Participants, coefficients, atom/charge balance, annotations | Drawing separate from balance; balance not feasibility |
| T07–T10 | Geometry, charge, multiplicity, basis, method, thresholds; energies, convergence, fields | Method-matched reference, AO mapping, invariants, explicit nonconvergence; RHF small-system evidence does not qualify DFT or arbitrary molecules |
| T11 | Hessian, mass convention, frequencies, intensities, scaling | Reference frequencies and imaginary-mode handling; no fabricated spectra |
| T12–T13 | Typed ports, sweep values, fingerprints, similarity metric | DAG validation, row-level failures, deterministic seeds and cache identity |
| T14–T16 | Excited states/oscillator strengths, line shape; raw spectra; calibration model and residuals | Correct axis transforms and units; preserve raw; independent calibration/validation; no HOMO–LUMO gap as UV-Vis spectrum |
| T17–T18 | T, p, standard state, activities, rate law, initial conditions | Mass/charge conservation, analytical cases, solver tolerance, model applicability |
| T19–T20 | Force field, topology, box, seed, timestep; receptor, ligand, docking box | Energy/trajectory invariants, sampling uncertainty, benchmark coverage; score not binding free energy |
| T21–T22 | Factors, levels, units, constraints, blocks, replicates, seed, responses | Known design matrices, rank/aliasing, randomization, residual diagnostics; observed vs simulated labels |
| T23–T25 | Equipment ports, reagents, physical models, sensor settings | Conservation, analytical limits, independent instrument/experimental references; drawing-only equipment cannot simulate |
| T26 | Attached revisions, proposed typed plan, provider/egress budget | Deterministic validation, explicit authorization, no shell or fabricated values |

## STR-06 — UI and evidence acceptance
Catalogue groups by scientific question, not engine. Search and recent templates; no permanent tile wall in document view. Basic wizard exposes required parameters; advanced values remain reviewable. Show unavailable reason and recovery only for supported release capabilities. Each template has positive, negative, stale-plan, persistence and applicable scientific reference tests. Record exact source revision, provider, comparator, evidence hashes and production integration separately. Never regenerate valid golden references merely to pass. No popularity ranking is asserted without usage research.
