# MoleculeLab — MVP Technical Implementation Specification
Version 1.0 · Proposed · 2026-12-20

## 1. Scope and implementation policy
Normative inputs: local Master SRD v1.2, release acceptance matrix D01–D09/C01–C02, Scientific Document Model, Template Registry T01–T05, User Journey Specification, approved UX-D01–D06. CR-01–07 remain pending approval. Preserve original requirement IDs and evidence. This specification proposes engineering choices, not measured performance or current repository readiness. Audit current PR and pinned comp-chem API before implementation. Windows x64 offline first; Linux/macOS compile checks do not establish packaged acceptance. No AI, network, full editor, QM workbench or free graph editor required. Geometry optimization is an optional separately approved extension (C03), not an existing MVP gate.

## 2. Architecture and dependencies
Reuse existing ml-core, CLI and Tauri application. Rust owns scientific state and execution; React/TypeScript owns presentation. Prefer existing dependencies; candidates serde/serde_json, thiserror, sha2, rusqlite (bundled SQLite if packaging requires), bounded std threads or existing Tokio runtime, existing renderer or Three.js WebGL2. Pin versions and audit licenses before adoption. Avoid a second chemistry engine, database server, Python runtime in the package unless an explicitly qualified provider requires it. RDKit/PySCF are independent development references, not mandatory runtime dependencies.

```mermaid
classDiagram
class ApplicationService
class MoleculeRevision
class GeometryRevision
class CalculationPlan
class ScientificProvider
class JobRunner
class ProjectStore
class ResultRevision
class ReferenceHarness
ApplicationService --> ProjectStore
ApplicationService --> JobRunner
JobRunner --> ScientificProvider
JobRunner --> CalculationPlan
JobRunner --> ResultRevision
GeometryRevision --> MoleculeRevision
CalculationPlan --> MoleculeRevision
ProjectStore --> ResultRevision
ReferenceHarness ..> ScientificProvider : qualifies
```

```mermaid
sequenceDiagram
participant UI as React desktop
participant S as Rust service
participant DB as Project store
participant P as Provider
UI->>S: validate and preview revision + parameters
S->>DB: resolve immutable input
S-->>UI: plan hash + capability + limits
UI->>S: authorize exact plan hash
S->>S: revalidate and reserve resources
S->>P: execute normalized request
P-->>S: typed result or failure
S->>DB: atomic publication
S-->>UI: result ID and diagnostics
```

## 3. D01 — Rust core and contracts
Use existing comp-chem pinned commit and existing service interfaces; prefer direct Rust crate linkage if supported and license cleared; otherwise retain verified local subprocess adapter with structured JSON and bounded output. Do not assume API names. Stable atom IDs, bond endpoints/order/aromaticity, charge, isotope, stereochemistry, explicit hydrogen convention; coordinates separate with atom mapping and Å units. Reject duplicate IDs, invalid endpoints, nonfinite coordinates, unknown units, unsupported chemistry. Distinguish invalid from unsupported. Canonical serialization versioned, ordered arrays where order matters, sorted map keys, explicit float policy (reject NaN/Inf, normalize signed zero only if defined). Hash canonical bytes, not display strings. Never infer chemical identity from formula alone.

```text
normalize(request):
  resolve immutable revision; validate schema and units
  resolve capability(method, domain, provider build)
  reject unsupported or ambiguous inputs
  return canonical request + SHA256(canonical bytes)
```
Tests: CLI/Tauri identical request hash and typed output; malformed JSON, invalid units, atom mapping, unsupported isotope/stereo, stable serialization across process restarts. No iterative convergence applies. Profile parsing and serialization separately; avoid copying coordinates into each task. Gate D01 per acceptance matrix.

## 4. D02 — Project persistence
SQLite foreign keys enabled, versioned migrations, transaction per publication, immutable scientific revisions and result references; UI preferences separate. Store large artifacts by SHA-256 in project directory; write temporary file on same filesystem, flush, verify digest, atomic rename, then commit DB reference. Crash between rename and commit leaves orphan, never dangling published reference; recovery reports and garbage collection only with explicit safe policy. Single writer or serialized writes; WAL only after filesystem and backup behavior tested. Never copy a live DB without backup API or coordinated checkpoint. Validate relative paths and reject symlink escape; bounded import size.

```mermaid
erDiagram
PROJECT ||--o{ DOCUMENT : contains
DOCUMENT ||--o{ REVISION : versions
REVISION ||--o{ CALCULATION : input
CALCULATION ||--o{ RESULT : produces
RESULT }o--o{ ARTIFACT : references
```

```text
publish(result): stage_and_verify_artifacts(); begin transaction
  insert immutable result and artifact refs; commit
  on failure: rollback; retain diagnostic; recover orphan later
```
Tests: reopen exact hashes, kill at each write boundary, disk full, corrupted artifact, unsupported schema, historical result after input edit, migration backup/rollback. Optimize indexed revision lookups and batched writes; no full project deserialization on tab switch. No numerical convergence.

## 5. D03 — Molecular import and high-performance viewer
SMILES parsing through qualified provider; preserve original input and graph. 2D layout via existing qualified layout implementation or audited library; if unavailable show explicit graph inspection rather than claim chemical drawing. 3D only with valid mapped geometry; never turn 2D coordinates into a purported optimized structure. Reuse existing visualization code if compatible. Candidate Three.js WebGL2: instanced sphere meshes by element/radius, instanced cylinders for bonds, shared geometry/materials, typed Float32Array for GPU positions only (scientific coordinates remain f64). Render on demand during camera changes, requestAnimationFrame while interacting; batch GPU updates; worker for large layout/geometry preprocessing if profiling justifies. No per-atom React component. Picking via instance ID mapping; spatial index only if measured picking bottleneck. LOD by projected size, optional wireframe for large systems; disclose representation changes. Handle WebGL context loss and software GPU fallback explicitly. Avoid O(N²) bond inference; use existing bonds or qualified spatial neighbor search. Camera/selection never change scientific hash.

```text
onGeometry(revision): validate mapping; build instance buffers once
onCameraChange(): update camera; request frame
onPick(instance): resolve stable atom ID; update selection only
onCoordinateChange(newRevision): update affected buffers; retain old scientific revision
```
Tests: valid/invalid SMILES, missing coordinates, stereo/isotope policy, atom picking after reorder, resize/zoom/rotation, context loss, no revision change from camera. Benchmark 100/1k/5k/10k atoms using synthetic geometry labeled rendering-only; record bonds, resolution, GPU, driver, cold/warm upload, frame p50/p95, RSS/VRAM if available. Proposed target 1k atoms p95 frame <=33 ms and 5k <=50 ms at 1280x720 on declared baseline; not a promise of Avogadro parity. Compare instancing vs baseline before adding workers. No scientific convergence applies to rendering.

## 6. D04 — Descriptor calculations (T01)
Use pinned qualified comp-chem operations for formula, average MW, HBD/HBA, TPSA and Crippen logP only where supported. Method identity includes atomic weight table, aromaticity, hydrogen and fragment conventions. Formula/charge/counts exact; floating values compare with recorded method-matched tolerances, not arbitrary rounding. MW in Da, TPSA Å², logP dimensionless; no pKa/solubility inference. Missing values typed unavailable, not zero. Graph descriptors are not iterative; convergence is not applicable. Reject unsupported atoms, isotopes or charge states per capability. Reuse H1/H2 golden evidence only after checking hashes, provider and comparator applicability; production computes actual values.

```text
for descriptor in requested:
  if !qualified(descriptor, molecule): emit Unavailable(reason)
  else emit provider.compute(descriptor, molecule), units, method, provenance
```
Tests: exact discrete comparisons, reference numerical tolerance, atom permutation invariance, charged and stereochemical fixtures, invalid valence, nonfinite provider output, production adapter parity. Benchmark parse vs compute vs IPC, batch calls if process launch dominates; cache by full request identity. Never optimize by changing descriptor definitions.

## 7. D05 — Typed workflow, scheduler and cache
Reuse existing RWIR or typed DAG; fixed templates only. Validate node/port types, units, cardinality, acyclicity and capability. Topological order with stable tie-breaker. Local bounded CPU execution, explicit job states Draft/Validated/Approved/Queued/Running/Succeeded/Failed/Cancelled; interrupted process becomes Interrupted, not success. Plan hash binds inputs, method, provider, parameters, limits and template version. Cache identity includes all scientifically relevant versions, seed and environment where relevant; exclude camera and presentation. Distinguish cache hit from execution. Reserve memory and threads before dispatch; estimates are not hard enforcement. For external process enforce time/output limits and terminate process tree; OS memory enforcement only if implemented and tested. Avoid nested thread oversubscription. Cooperative cancellation for native algorithms; never claim cancellation if provider cannot stop.

```mermaid
stateDiagram-v2
[*] --> Draft
Draft --> Validated
Validated --> Approved
Approved --> Queued
Queued --> Running
Queued --> Cancelled
Running --> Succeeded
Running --> Failed
Running --> Cancelled
Running --> Interrupted
Approved --> Draft : scientific edit
```

```text
execute(plan, approval): assert hash(plan)==approval.hash
  validate current capability; reserve budget or reject
  if verified_cache_hit(plan): publish reuse record
  else run bounded provider; validate output; publish only on success
  finally release reservation
```
Tests: cycles, mismatched ports, stale approval, cache hit/miss/corruption, cancellation race, timeout, duplicate submission, worker crash, memory admission and no leaked reservations. Measure queue delay, actual runtime, peak RSS and cache hit rate; start with one worker on 8 GB baseline, increase only after measurements. Numerical convergence belongs to each provider, not scheduler.

## 8. D06 — Desktop workspace
Tauri 2 + React TS; typed IPC shared with Rust, minimal permissions. Document tabs, collapsible explorer and inspector, contextual toolbar, template library, wizard, optional read-only graph preview. Hide unavailable future functions. UI state separate from scientific revision. Use existing state library or React reducer, no global state framework without need. Wizard edits draft; review shows method, provider, units, limitations, resource estimate; approval invalidated on scientific edit. Keyboard focus, Escape, accessible labels, light/dark, balanced density. No fake buttons or synthetic production values.

```text
onSubmit(draft): invoke preview(draft); display diagnostics
onConfirm(plan): invoke execute(plan.hash); subscribe to job events
onResult(id): load immutable result; render typed values
```
Tests: keyboard-only J01–J04, panel collapse, focus restoration, empty/error/loading states, stale approval, unavailable engine, no duplicate jobs, actual packaged IPC. Profile React commits; virtualize tables only when measured necessary. No numerical convergence.

## 9. D07 — Screening and worksheet (T02)
Approved Case001 12–20 molecules, stable row IDs, raw input and exact revisions. Parse each row independently; compute descriptors via D04; deterministic filter operators and units; unknown never passes silently. AND/OR semantics explicit (three-valued logic). Preserve row failures and reason, stable ordering; compare unrounded values. Independent transfer exercise uses original approved assets, not invented feedback.

```text
for row in dataset: validate; compute or record error
for row in results: evaluate criteria -> Pass | Fail | Unknown
publish worksheet with all rows and rule version
```
Tests: exact expected membership, threshold equality, missing value, invalid row, duplicate molecule with distinct row ID, sort independent of scientific result, export roundtrip. Benchmark 20/100/1000 rows separately; batch provider requests and bounded concurrency, avoid recomputing when only filter changes. No iterative convergence.

## 10. D08 — Reproduce and export (T03)
Resolve immutable inputs, verify artifact hashes and exact provider/method. Reuse verified cache or execute as new run, explicitly distinguish. Compare exact discrete values and method-specific floating tolerances; no cross-platform bitwise guarantee. CSV with stable columns and units, JSON schema and HTML escaped report, manifest of hashes excluding self-hash recursion. Protect spreadsheet formula injection in human-facing CSV text fields; preserve original raw values in JSON. Atomic export staging. Missing provider or corrupt artifact blocks reproduction; no silent replacement.
Tests: historical input after edit, missing engine, corrupt data, CSV quoting/injection, HTML escaping, manifest verification, offline reproduction. Stream large exports; no unnecessary full copies. No new convergence criterion.

## 11. D09 — Packaging and release
Pin Cargo.lock and JS lockfile; clean reproducible dependency installation, license/SBOM review including comp-chem and bundled engines. Tauri capabilities least privilege, no arbitrary shell/network, restrict filesystem paths, CSP, no secrets in logs. Windows x64 installer and clean-machine offline launch; verify WebView2 prerequisite availability and offline install policy. CI Rust/TS/harness and platform compile; actual packaged J01–J04, artifact SHA256, source commit and logs. Test install/uninstall, paths with Unicode/spaces, missing runtime, restricted user, corrupt project, upgrade migration. Measure cold startup, idle RSS, package size; proposed startup <=5s and idle RSS <=500 MiB on declared 8GB machine, calibrate before acceptance. No claim of public release readiness until gates pass.

## 12. C01 — Conformer generation (conditional)
Reuse qualified native distance geometry path; RDKit ETKDG as independent comparator with distinct algorithm. Input graph, seed, count, attempt limit, stereo constraints. Validate atom mapping, finite coordinates, distance bounds, tetrahedral/E-Z preservation, clashes; report generated/accepted/rejected counts. Distinguish generation from energy minimization. Termination: requested valid count or attempt/time cap; partial result explicitly labeled. No cross-engine coordinate equality. Within-engine deterministic seed only under pinned environment. Test reported fixtures plus missing domain coverage, impossible constraints, stereo, repeated seed, partial failure. Benchmark attempts and accepted conformers/sec, avoid O(N²) work where spatial indexing is valid. Do not claim full EDT-04 closure.

## 13. C02 — Additional file formats (conditional)
Enable each separately: MOL/SDF/XYZ/MOL2/PDB only after parser qualification. Raw bytes preserved, explicit units, graph vs geometry distinction; XYZ does not inherently encode bond order; PDB connectivity/stereo may be incomplete. Reject or require explicit acceptance of documented loss; never silently invent bonds or stereochemistry. Bounded streaming parser, record line/record errors. Test semantic roundtrip only where exporter exists; mapping, isotopes, charge, stereo, coordinates, multi-record files, malformed/truncated and oversized input. No iterative convergence.

## 14. C03 — Optional interactive force-field cleanup (change request)
Avogadro-inspired workflow, not currently required by SRD 0.1. Prefer existing comp-chem UFF implementation if gradient and parameter coverage verified. Alternative audited external Open Babel UFF/MMFF94 adapter only if licensed, pinned and independently qualified. MMFF94 not interchangeable with UFF; no silent fallback. Explicit hydrogens, valid graph, initial 3D geometry, atom typing and complete parameter assignment; reject unsupported metal/coordination or missing terms. Use f64, consistent kcal/mol and Å, analytic gradients if available; validate by central finite differences across step sizes. Energy terms depend on actual provider (bond, angle, torsion, inversion, nonbonded); do not claim electrostatics if absent. Neighbor list/cutoff changes model and must be qualified, not introduced silently.

Proposed optimizer: existing validated implementation first; otherwise L-BFGS with safeguarded line search, steepest descent fallback only if explicitly part of method. Initial thresholds for qualification: RMS gradient <=1e-3 kcal/mol/Å, max gradient <=1e-2 kcal/mol/Å, relative energy change <=1e-8 for 3 accepted steps as supplementary diagnostic; 500 iterations and 10s interactive budget as proposed caps, not convergence. Frozen atoms excluded from active gradient. Reject nonfinite energy/gradient, failed line search, invalid stereo; distinguish converged, iteration limit, timeout, stalled, cancelled, unsupported. Small energy change alone is not convergence. Local minimum only; no global minimum or quantum accuracy claim. Preserve original geometry, preview intermediate coordinates as transient; commit new revision only after explicit acceptance, label unconverged geometry if user chooses to retain it.

```text
x = initial_geometry; validate parameters and constraints
for k in 0..max_iterations:
  E,g = energy_gradient(x); reject nonfinite
  if rms(g_active)<=tol_rms and maxabs(g_active)<=tol_max:
    return Converged(x,E,g,k)
  p = lbfgs_direction(g); ensure descent
  trial = safeguarded_line_search(x,p,E,g)
  if no acceptable step: return Stalled(last_valid)
  x = trial; publish throttled preview; check cancel/time
return IterationLimit(last_valid)
```

```mermaid
sequenceDiagram
participant U as Viewer
participant R as Runtime
participant F as Force field
U->>R: optimize geometry revision + method
R->>F: assign parameters and validate
loop bounded iterations
F-->>R: energy and gradient
R->>R: line search and convergence check
R-->>U: throttled transient coordinates
end
R-->>U: status + final diagnostics
U->>R: accept new geometry revision
```
Tests: analytic harmonic bond minimum, finite-difference gradients per term, rigid translation/rotation invariance, atom permutation, energy decrease on accepted steps, stereo and constraints, reference same force field/parameters/geometry (not compare UFF to MMFF), unsupported parameters, forced nonconvergence and cancellation. Benchmark 10/50/100/500 atoms with same method and thresholds; report iterations, wall time, energy/gradient and success fraction. Profile energy/gradient, reuse topology/parameter assignment, avoid allocations per iteration; parallelize independent conformers before inner reductions; deterministic reduction where required. Thousands of rendered atoms do not imply thousands of atoms optimized in seconds. C03 requires separate approval and acceptance evidence.

## 15. Reference Harness and numerical policy
Independent reference registry, pinned environments, live vs golden modes, immutable fixtures, comparators, invariants and negative tests. Golden replay is not a production engine. Preserve H1–H3 evidence and verify applicability by hashes and environment. RHF H2O AO mapping follow-up independent of MVP; no DFT/QM exposure from limited RHF evidence. For future SCF distinguish energy and density/residual convergence, max iterations, basis/charge/multiplicity and nonconvergence; not implemented here. For floating comparisons use abs(a-b)<=atol+rtol*abs(reference), with tolerances justified per quantity and method; exact for identity/counts. Never loosen tolerance to pass. Record input, method, provider commit/build, comparator, environment, units, raw output, status, timings and SHA. Conservative impact closure; mandatory packaged release checks always run.

## 16. Execution order and performance evidence
Vertical slice first: D01→minimal D02/D03/D04/D05/D06→single molecule J01; then harden each gate, D07/D08/D09. C01/C02 only after qualification; C03 separately approved. Do not create empty crates or duplicate services. For each change: inspect existing code, identify smallest delta, implement, run impacted tests, record evidence, commit, continue dependency-ready work. Use Ponytail ULTRA for consequential decisions and LITE for implementation if installed; inspect actual skill syntax, no automatic hook trust. Karpathy principles: think before coding, simplicity, surgical changes, goal-driven verification. Measure cold/warm startup, parse, provider IPC, calculation, render frame p95, persistence, export, peak RSS and package size; report hardware/OS/GPU and fixture sizes. Proposed targets are calibration hypotheses, not verified acceptance thresholds. No unsupported performance claims or historical test reruns without impact rationale.
