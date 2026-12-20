# MoleculeLab — Product Vision v2

**Status:** Proposed for approval | **Date:** 2026-12-20

## PV-01 — Purpose
MoleculeLab is a local-first desktop scientific workspace for chemistry. It connects molecular construction, computational chemistry, experimental design, laboratory simulation, data analysis and scientific communication in a reproducible project. It is not a collection of independent applications, a chatbot with a viewer, or a replacement for every specialist engine.

## PV-02 — Users and value
| User | Job to be done | Value |
|---|---|---|
| Student | Explore structures and explain properties | Guided, inspectable calculations |
| Teacher | Prepare repeatable practical exercises | Templates, transfer tasks, offline use |
| Chemist | Draw, calculate, compare and report | Fewer manual transfers and conversions |
| Researcher | Design experiments and reproduce results | Explicit methods, provenance and dependencies |
| Developer | Automate qualified operations | Shared typed services, later API/MCP |

Demand and learning effectiveness remain hypotheses until tested with real users.

## PV-03 — Product principles
1. The scientific document is the primary interaction unit; a project groups related documents.
2. Direct manipulation first; contextual commands second; guided setup for complex operations; AI optional.
3. Show only relevant controls. Preserve a stable shell and predictable navigation.
4. Scientific execution is deterministic where the method permits; stochastic methods record seeds and statistical criteria.
5. Scientific claims are bounded by qualification evidence. Unsupported inputs are explicit, never silently coerced.
6. Offline operation is the default. External data and AI egress require explicit scope and consent.
7. Reuse existing qualified engines before writing replacements. Rust-first does not mean Rust-only.
8. Prefer complete user journeys over feature counts.

## PV-04 — Interaction references
Avogadro informs direct molecular manipulation and computational setup; ChemDraw and ChemSketch inform chemical notation, reaction drawing and templates; ChatGPT informs contextual conversational interaction; Excel informs worksheets and formulas; KNIME informs typed pipelines; JMP/Design-Expert inform experimental planning. These are conceptual references, not an audited feature inventory or permission to copy assets.

## PV-05 — Product capabilities
| Capability | User outcome | Boundary |
|---|---|---|
| Molecular Studio | Construct and inspect 2D/3D structures | Shared graph and geometry, explicit stereo support |
| Reaction Studio | Draw and balance reaction schemes | Drawing does not imply predicted feasibility or mechanism |
| Quantum Workbench | Configure, run and inspect electronic structure calculations | Method/basis/state-specific qualification |
| Physical Chemistry | Model equilibria, kinetics and spectra | Explicit assumptions and units |
| Molecular Simulation | Explore mechanics, dynamics and biomolecular structures | Force-field and statistical applicability |
| Laboratory Studio | Draw apparatus, connect equipment and simulate experiments | Diagram, configuration and physical simulation are distinct |
| Experiment Designer | Plan factors, responses, randomization and analysis | Statistical assumptions and experimental constraints |
| Workflow Studio | Build reusable computational processes | Templates, wizard and graph share one executable representation |
| Data & Analysis | Inspect tables, formulas, charts and uncertainty | Typed quantities, missingness and provenance |
| Scientific Copilot | Explain, propose and edit plans through conversation | No fabricated results or unapproved execution |
| Scientific Data Hub | Retrieve and curate external scientific records | Official APIs, licensing, raw snapshots and normalization |

## PV-06 — Primary journeys
**Desktop foundation:** create project → import molecule → validate → inspect structure → calculate descriptors → compare → save → reopen → export report.

**Research:** construct molecule → select method → configure parameters → review applicability and resources → execute → inspect results → reproduce.

**Experiment:** define question → select factors and responses → generate design → connect simulation or real observations → analyze → report. Real experimental observations must never be confused with simulated data.

**Automation:** choose template → configure wizard → optionally edit graph → validate → approve → execute → inspect evidence. All three views use the same workflow identity and revision.

## PV-07 — Release strategy
| Proposed release | Product increment | Exit condition |
|---|---|---|
| 0.1 | Desktop Scientific Foundation | Packaged local application completes the approved Case001 and basic molecular workflow |
| 0.2 | Molecular & Reaction Studio | Verified editing, stereo, templates and declared format round-trips |
| 0.3 | Quantum Workbench | Complete qualified calculation-to-visualization journey |
| 0.4 | Workflow & Data Studio | Editable pipelines, worksheets and reusable templates |
| 0.5 | Physical Chemistry | Qualified models with plots and reproducible parameters |
| 0.6 | Molecular Simulation | Qualified mechanics/dynamics and trajectory inspection |
| 0.7 | Experiment Designer | Reproducible designs and statistical analysis |
| 0.8 | Laboratory Studio | Apparatus drawing followed by bounded physical simulations |
| 0.9 | Scientific Copilot and automation | Approved structured proposals, API/MCP conformance and privacy |
| 1.0 | Integrated workspace | Accepted scope and measured scenario coverage |

Ordering is proposed; dependencies and approved release decisions override numbering. Basic workflows, tables and visualization belong in 0.1. REST/MCP and AI contracts may be preserved without implementing servers now.

## PV-08 — Desktop 0.1 scope
Reuse existing Rust application services, comp-chem, React TypeScript, Tauri 2 and reference harness. Deliver local project persistence, SMILES import, qualified molecular viewing, MW/HBD/HBA and other descriptors only where qualified, comparison, report and independent transfer exercise. Use the approved 12–20 molecule dataset. Expose conformers and file imports only within their documented capability boundaries. Do not require full drawing, quantum GUI, laboratory simulation, general DoE, AI or cloud services for this release. Windows x64 is the proposed first packaged target; Linux/macOS readiness requires separate evidence.

## PV-09 — Scientific and product acceptance
Use existing SRD and F0–F8/G0–G5 gates. A harness pass is not application acceptance. Verify the actual production execution path, persistence, offline operation, negative cases and packaged launch. Reference agreement is not proof of general scientific validity; check invariants and applicability. Measure task completion, errors, time to first result, independent transfer, startup, memory and reproducibility. No invented adoption, performance or 95% coverage claims.

## PV-10 — Governance
Preserve existing approved decisions and requirements. Resolve conflicts explicitly through the existing decision register; do not silently supersede the educational acceptance scenario. Maintain one SRD trace and evidence system. New capabilities are proposals until approved. Related documents: `UX_Interaction_Specification.md`, `Scientific_Document_Model.md`.
