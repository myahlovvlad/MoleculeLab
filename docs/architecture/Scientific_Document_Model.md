# MoleculeLab — Scientific Document Model

**Status:** Proposed logical contract, not implemented schema | **Date:** 2026-12-20

## SDM-01 — Purpose and constraints
Provide shared scientific identity across GUI, CLI, workflows and future REST/MCP/AI. Reuse existing ml-core domain, workflow, compute and provenance contracts. Introduce fields only when needed by real consumers. This specification is not a mandate to create a crate or database table for every type.

## SDM-02 — Identity and revision
A Project groups documents. A Document has stable ID, type, title, project ID and current revision reference. A Revision is immutable scientific content with schema version, parent revision(s), creation metadata and content hash. Editing creates a revision; renaming or camera changes need not change scientific content. Artifacts are immutable bytes identified by SHA-256. Hashes establish integrity, not authentication. Use deterministic canonical serialization with explicit rules for numbers, ordering and units; reject non-finite values unless explicitly supported. Preserve raw input separately.

```text
Project ── Document ── Revision ── Artifact
                         │
                         ├── typed dependency → other Revision
                         └── Calculation → Result → Evidence
```

## SDM-03 — Scientific objects
| Type | Required logical content | Important constraints |
|---|---|---|
| Molecule | Stable atom IDs, elements, bonds, charges, isotope/stereo annotations, hydrogen convention | Unsupported fields explicit; graph identity not raw SMILES equality |
| Geometry | Molecule revision, atom mapping, coordinates, units, frame, origin/method | Finite coordinates; generated ≠ optimized |
| ElectronicState | Charge, multiplicity, electron count, state specification | Validate method-specific compatibility |
| ScientificMethod | Method ID/version, parameters, basis/force field, approximations, convergence | No silent substitution |
| Reaction | Participant revision refs, roles, coefficients, conditions, optional atom mapping | Diagram does not prove balance or feasibility |
| LaboratorySetup | Equipment instances, typed ports, connections, parameters, model refs | Drawing-only equipment not executable |
| ExperimentalDesign | Factors, levels, units, constraints, responses, randomization, blocks, replicates, seed | Preserve generated run order and design version |
| Dataset | Typed columns, units, missingness, row IDs, source and license | Observed/simulated/predicted/derived distinction |
| Spectrum | Axis quantities/units, samples, resolution, origin and conditions | Preserve raw and processed variants |
| Trajectory | Atom mapping, frames, time, units, boundaries, topology ref | Chunked artifacts if justified by size |
| ScalarField | Grid origin, axes, dimensions, units, values, geometry/state ref | Explicit grid convention |
| Workflow | Typed nodes/ports, edges, parameters, capability requirements, version | Validate DAG and supported operations |
| Calculation | Immutable input revisions, method, provider, environment, execution plan | Separate plan, job and result |
| Result | Outputs, units, status, convergence, limitations, artifact refs | No successful scientific value for failed execution unless explicitly typed partial output |
| Report | Referenced results, figures, text, generation metadata | Historical snapshot remains reproducible |
| Conversation | Messages, explicitly attached context, proposal refs | Not a source of verified scientific values |

## SDM-04 — Typed dependencies
References include document/revision ID, expected type and role (input, geometry, method, source, derived-from, evidence). Calculations resolve exact immutable revisions, not mutable document pointers. Current-view dependency index identifies stale descendants when a scientific input changes. Historical results remain available and retain their original status; staleness is a separate relation to current inputs. Deletion must not silently orphan retained evidence. Reject cycles in executable workflow graphs; document cross-references that are not execution dependencies may be cyclic.

## SDM-05 — Example logical payload
Illustrative only; adapt names to existing contracts rather than creating parallel schemas.

```json
{
  "schema_version": 1,
  "document_id": "mol-001",
  "revision_id": "rev-001",
  "type": "molecule",
  "payload": {
    "atoms": [{"id": "a1", "element": "O", "formal_charge": 0}],
    "bonds": [],
    "hydrogen_convention": "implicit",
    "source": {"format": "SMILES", "value": "O"}
  },
  "dependencies": []
}
```

This example describes a representation of water only if the declared parser and hydrogen convention assign two implicit hydrogens. Do not infer chemistry from JSON shape alone. Production revisions require actual computed hashes and validated content.

## SDM-06 — Units and normalization
Represent quantities as value plus unit and quantity kind. Canonical units are defined per scientific contract; adapters perform explicit conversion. Distinguish average molecular weight from monoisotopic mass, temperature from temperature difference, energy from energy per mole, and wavelength from wavenumber. Preserve original units and conversion provenance where needed. Do not silently discard stereo, atom maps, isotopes or charges during import. Record declared format losses. Unknown units and incompatible dimensions are errors.

## SDM-07 — Execution and provenance
Calculation plan binds exact input hashes, method parameters, provider identity, environment, resource policy and required permissions. Approval binds the plan hash. Jobs record queued/running/succeeded/failed/cancelled/blocked states and actual timestamps. Results record engine version/revision, relevant binary/environment identity, seed, numerical settings, input/output hashes, convergence, units, limitations and evidence links. Estimated resources are not measured resources. Reference artifacts are separate from production outputs. Scientific qualification records method, tested domain, reference, comparator, tolerances and invariants; they do not imply universal validation.

## SDM-08 — Cache and invalidation
Cache key includes operation/schema version, normalized scientific inputs, method parameters, provider revision, relevant environment and seed. Reuse only if applicability and integrity are established. Never cache an unqualified failure as a successful result. UI layout and camera changes do not affect scientific cache identity. Changes to a scientific input invalidate dependent current results, not immutable historical artifacts. Golden Master identity is independent of the system-under-test revision; updates require explicit reason and qualification.

## SDM-09 — Persistence and recovery
Use existing local SQLite architecture for metadata and indexes and content-addressed files for artifacts where justified. Publish artifacts before committing references; use atomic writes and transactions appropriate to the platform. On interruption, detect missing/corrupt artifacts and recover or report explicitly. Do not delete historical data automatically. Project export includes a manifest, required artifacts, hashes and provenance; import validates paths, sizes, schema and hashes before publication. Never execute imported content. Version migrations are deterministic, tested and preserve originals or backups; unknown newer schemas fail safely or open read-only when supported.

## SDM-10 — Security and AI boundary
External data and project files are untrusted. Validate schemas, size limits, paths and scientific constraints. Keep credentials outside project exports and logs. AI proposals are typed candidate changes or workflows, never direct authoritative results. User approval and deterministic validation precede side effects. Network egress is explicit. Future API/MCP use the same application services and permission checks.

## SDM-11 — Incremental implementation
| Milestone | Introduce or extend only as needed |
|---|---|
| Desktop 0.1 | Project, Document, Revision, Molecule, Geometry where used, Method, Calculation, Result, Dataset/report, minimal workflow and provenance |
| Molecular/Reaction | Editing commands, stereo and reaction contracts, format-loss metadata |
| Quantum | ElectronicState, basis conventions, scalar fields and convergence details |
| Workflow/Data | General typed ports, expressions, dataset lineage |
| Physical Chemistry/Simulation | Spectrum, trajectory, physical models and conditions |
| Experiment/Laboratory | ExperimentalDesign, equipment ports, observed/simulated data links |
| AI/API | Structured proposals and scoped service interfaces |

## SDM-12 — Acceptance and traceability
| Test | Expected result |
|---|---|
| Save/reopen | Scientific identity and artifact hashes preserved |
| Edit molecule | New revision; affected results stale; historical results intact |
| Camera change | No scientific hash or cache invalidation |
| Change method/provider | New cache identity and provenance |
| Invalid atom mapping/units | Explicit rejection |
| Interrupted write | No published dangling result; recovery diagnostics |
| Corrupt artifact | Integrity failure, not silent recomputation |
| Unsupported schema | Safe rejection or declared read-only behavior |
| Golden replay | Reference validity independent of production result identity |
| AI proposal edit | Previous approval invalidated |

Map implemented contracts and tests to existing SRD IDs (notably ARC-02, DAT-01, WF-04 and applicable provenance requirements) after checking the current matrix. Do not mark requirements accepted solely because this document exists. Existing scientific qualification boundaries remain unchanged. Related documents: `Product_Vision_v2.md`, `UX_Interaction_Specification.md`.
