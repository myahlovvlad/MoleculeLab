# MoleculeLab — Reference Harness & Numerical Verification Specification
Version 1.0 | Proposed | 2026-12-20

## 1. Authority and scope
Refines D04 (DES-01, NFR-01, NFR-05), supports D01–D09 and conditional C01/C02. Read with Master SRD v1.2, MVP Implementation Specification §15, Canonical Molecular Data Model, Scientific Compute Runtime and Renderer specifications. CR-01–07 remain proposed. Preserve historical requirements and evidence. Mandatory Desktop 0.1 qualification covers T01–T03, not full quantum chemistry. C01 conformers and C02 extra formats require independent qualification; C03 optimization is separately proposed. Future methods below are extension policies, not release commitments.

Reported existing H1–H3 evidence includes RDKit descriptor/graph comparisons, conformer and format tests, PySCF RHF H2 and HeH+, rigid transforms and nonconvergence. H2O AO mapping remains open in the last reported baseline. These are historical reports, not a fresh repository audit. Recover exact case IDs, environment locks, evidence hashes and current PR before implementing. Do not regenerate valid references merely to reorganize them.

## 2. Scientific assurance model
Separate software correctness, numerical verification, independent differential comparison, empirical validation and regression. A pass in one layer cannot substitute for another. Reference implementations can share algorithms, parameters or upstream libraries; record independence and common-mode risk. Analytical solutions and physical invariants supplement, not replace, independent comparisons. Experimental validation requires measurement conditions, uncertainty, sample identity and applicability; do not compare an isolated gas-phase prediction to an arbitrary solution spectrum as if equivalent.

Qualification is a bounded assertion about a provider fingerprint, operation, method contract, parameter domain, platform/numerical environment and evidence set. No global `scientifically_valid=true`. Production registry admits only applicable qualified capabilities. Distinguish implementation, integration, numerical qualification and release acceptance.

## 3. Implementation architecture and dependencies
Reuse existing `verification/harness.py`, case manifests, adapters, golden artifacts and H1–H3 evidence. Inspect actual paths first. Keep Python standard library orchestration and offline comparators where practical; NumPy only for matrix operations requiring it, in a pinned optional environment. RDKit/PySCF isolated live reference environments, not mandatory desktop dependencies. Rust cargo tests for native invariants and application integration; existing Python runner for harness tests. No new server, database, plugin framework or duplicated production numerical implementation. JSON contracts, SHA-256, immutable artifact storage, GitHub Actions. Pin versions, wheels/build hashes and licenses; record platform, compiler, BLAS and thread settings. Never install unreviewed engines automatically.

```mermaid
classDiagram
class CaseRegistry
class MethodContract
class VerificationRunner
class CandidateAdapter
class ReferenceAdapter
class AnalyticalOracle
class Comparator
class InvariantChecker
class EvidenceStore
class QualificationManifest
CaseRegistry --> MethodContract
VerificationRunner --> CaseRegistry
VerificationRunner --> CandidateAdapter
VerificationRunner --> ReferenceAdapter
VerificationRunner --> AnalyticalOracle
VerificationRunner --> Comparator
VerificationRunner --> InvariantChecker
VerificationRunner --> EvidenceStore
EvidenceStore --> QualificationManifest
```
Logical components, not required new classes. Candidate adapter invokes the actual pinned production service for release qualification; low-level CLI probes are supporting evidence only. Reference adapter must not import the candidate algorithm. Comparators must not call either engine to decide a verdict.

## 4. Case, method and evidence contracts
Every case has stable ID/version, SRD links, method contract ID/version, input artifact hashes, expected outcome, applicability predicate, candidate/reference adapters, reference provenance, comparator and tolerance policy, invariant IDs, resource budget, seed/repetition policy and dependency fingerprints. Explicit charge, multiplicity, isotope convention, hydrogen handling, units, basis, force-field variant and numerical controls as applicable. Unknown is not zero. Raw input/output retained separately from normalized values. No silent defaults across engines. Stable atom IDs and explicit permutations; reject ambiguous mappings rather than optimizing agreement.

```rust
// Illustrative contract; reuse existing types.
struct QualificationScope {
    provider: ProviderFingerprint,
    method: MethodContractId,
    domain: DomainPredicate,
    environment: EnvironmentFingerprint,
    evidence: Vec<ContentHash>,
    policy: ContentHash,
}
enum Verdict { Pass, Fail, Blocked, NotRun, NotApplicable }
```
Execution termination (converged, nonconverged, cancelled, timeout, unsupported, invalid input, crashed) is separate from verdict. Expected rejection can PASS a negative case but cannot qualify a successful scientific result. Missing reference or corrupt evidence is BLOCKED, not PASS. NotApplicable only for a declared pre-run domain exclusion; required coverage cannot disappear through exclusion. Preserve raw stderr, exit code, elapsed time and structured termination. No NaN/Inf in accepted numeric results.

Evidence manifest: case and contract versions, input hashes, source commit, dirty-tree status, candidate/reference executable or library hashes, dependency locks, environment, comparator and tolerance hashes, raw/normalized output hashes, alignment mapping, each observed error and threshold, invariants, termination, verdict, resource measurements, run timestamp. Hash canonical bytes with domain separation; avoid self-referential hashes. Store raw objects immutably; verify integrity on read. Qualification manifest references exact evidence, scope, reviewer and decision; no automatic promotion from a test count.

## 5. Numerical comparison policy
For scalar reference r and candidate x, after dimensional normalization, require finite values and `abs(x-r) <= atol + rtol*abs(r)`. Absolute tolerance has quantity units; relative tolerance is dimensionless. Near zero use an absolute floor. For vectors/matrices compare shape, labels, units, maximum element error and declared norm; aggregate RMS alone cannot hide a local outlier. Report worst index, signed difference and normalized error. Exact comparisons for discrete graph properties, charge, counts, schema and termination. No rounding before comparison. ULP comparison only for explicitly same floating-point operation/environment, not general scientific equivalence.

Tolerance policy must be frozen before evaluation and justified by reference accuracy, numerical conditioning, algorithm error and scientific use. Separate numerical agreement from experimental uncertainty and from optimizer termination. Existing qualified thresholds remain authoritative; examples here are provisional. Never widen tolerance after a failure without a reviewed scientific rationale, versioned policy and requalification. Reject incompatible units or missing quantities before arithmetic.

```python
def compare_scalar(x, r, policy):
    require_same_dimension(x, r)
    x, r = normalize_units(x, r, policy.unit)
    if not finite(x, r): return FAIL('NONFINITE')
    limit = policy.atol + policy.rtol * abs(r)
    error = abs(x-r)
    return verdict(error <= limit, error=error, limit=limit)
```
For geometry use fixed chemically valid atom mapping, proper rotation Kabsch alignment (det R=+1), RMSD and maximum displacement; do not permit reflection to erase chirality. Symmetry-equivalent permutations allowed only if declared by graph automorphism policy. For periodic systems use explicit cell and minimum-image/unwrapping convention. For eigenvectors compare phase-invariant overlap; near-degenerate eigenspaces compare projectors/principal angles in the correct metric, not arbitrary individual vectors. Compare spectra on declared units/grid/broadening; report peak errors, integrated intensity and shape separately; do not fit away shifts unless explicitly testing a calibrated model.

## 6. Reference hierarchy and method matrix
| Domain | Independent candidate reference | Required checks | Scope |
|---|---|---|---|
| Graph/import | RDKit, Open Babel when appropriate | graph isomorphism, isotope/charge/stereo, explicit format loss | D03/C02 |
| Descriptors | RDKit + independent composition arithmetic | average vs exact mass, HBD/HBA/TPSA/logP definitions, discrete counts | D04 |
| Screening | independently authored expected membership | thresholds, boundary, missing/error rows, order independence | D07 |
| Conformers | RDKit ETKDG + geometry invariants | seed repeat within engine, stereo, count, diversity, constraints | C01 |
| UFF/MM | RDKit/Open Babel or independent same-parameter oracle | term energies, analytic gradient vs finite differences, convergence | future/C03 |
| RHF/UHF | PySCF, Psi4 candidate | AO mapping, integrals, density, energy, residual, spin | future; preserve H3 |
| DFT | PySCF/Psi4 with same functional/grid/basis | grid convergence, XC convention, SCF invariants | future |
| xTB | pinned official xTB executable | exact model/version, charge/spin, energy/gradient | future |
| Vibrations | analytic harmonic oscillator, independent Hessian | symmetry, mass weighting, translation/rotation, imaginary modes | future |
| Thermodynamics | analytical ideal models, Cantera where equivalent | mass/energy balance, equilibrium residual, units | future |
| Kinetics | analytical first-order/reversible systems, independent ODE solver | positivity, conservation, step refinement | future |
| Spectroscopy | analytic Beer–Lambert/line shapes, independent QM, experimental data | axes/units, intensity, conditions, uncertainty | future |
| MD | OpenMM/GROMACS matched force field | forces, ensemble statistics, timestep refinement, drift | future |
| Docking | Vina matched scoring; independent benchmark datasets | pose mapping, score terms, success rate and coverage | future |
| ML/QSAR | frozen independent splits and baseline | leakage, scaffold/OOD, calibration, uncertainty, coverage | future |
| DoE/lab | analytical balances, independently calculated designs | rank, aliasing, conservation, uncertainty, model limits | future |
References are candidates, not verified installed or interchangeable. Experimental sources require licensing and condition metadata. Distinct force fields, conformer algorithms, DFT grids or docking scores must not be treated as identical methods.

## 7. Physical invariants and analytical cases
Graph: exact atom/element/isotope inventory, formal charge, connected components, cycle rank E−V+C, declared stereochemistry and stable mapping. Molecular weight: independently sum the pinned isotope/average atomic mass table; test isotope-labelled molecules separately. Descriptor definitions and hydrogen conventions must match; unsupported chemistry rejects explicitly.

Geometry: finite coordinates, correct count and IDs, distance symmetry, nonnegative distances, rigid-transform invariance of distance-dependent energy, stereo signed-volume/dihedral checks for nondegenerate geometry. Degenerate stereocentres are inconclusive, not silently accepted. Conformer generation compares validity and diversity distributions, not exact coordinates across algorithms.

MM: harmonic bond oracle E=k(r−r0)^2/2, derivative k(r−r0); check factor-of-two conventions. Central difference gradient `(E(q+h)-E(q-h))/(2h)` at several h values, avoiding discontinuities and singularities. Check translational invariance and net force for isolated systems without external fields; torque invariance when applicable. Separate parameter assignment, energy terms, gradient and optimizer tests. A stationary point is not necessarily a minimum.

RHF: compare S,T,V,ERI,Hcore,F,P and total/electronic/nuclear energies with explicit AO mapping. Check S symmetry and positive definiteness for well-conditioned cases, C^T S C=I, Tr(PS)=Ne, closed-shell PSP=2P under spin-summed density convention, F/P symmetry, SCF commutator FPS−SPF, energy identity Eelec=Tr[P(H+F)]/2. UHF uses separate spin densities with Pσ S Pσ=Pσ and declared spin diagnostics. Check basis normalization, contraction and spherical/cartesian convention. Do not force H2O mapping by minimizing numerical difference. Identify AO by atom, shell, angular momentum, contraction and component; if unresolved, BLOCKED.

Thermo/kinetics: closed-system element conservation, nonnegative concentrations within numerical tolerance, equilibrium residual, analytical first-order decay c=c0 exp(−kt), reversible equilibrium and limiting cases. MD: compare initial energy/forces before trajectories; chaotic trajectories diverge, use matched ensemble statistics and uncertainty, NVE energy drift only for appropriate ensemble. Spectroscopy: Beer–Lambert A=εlc under ideal assumptions; T=10^(−A), explicit fractional vs percent transmission. These analytical fixtures verify mathematical implementation, not general experimental validity.

## 8. Convergence and numerical stability
Method-specific termination contract includes residual definitions/units, thresholds, iteration limits, accepted state and diagnostics. No universal epsilon. RHF example provisional |ΔE|<=1e-8 Eh, RMS ΔP<=1e-6 in declared AO convention, plus declared commutator residual; actual existing policy takes precedence. Require all configured criteria, not energy alone. UFF uses RMS/max gradient in declared units, step/energy diagnostics and iteration cap; reject false convergence from tiny steps with large gradient. ODE/MD use method-specific step refinement and conservation; MD is not an optimization convergence problem. DFT additionally tests grid refinement. Conformer generation has validity/completion criteria rather than SCF convergence.

For discretized algorithms test h,h/2,h/4 or grid levels, compare against analytical/high-accuracy reference, estimate observed order log(e_h/e_h2)/log(2) only in asymptotic regime and nonzero errors. Detect roundoff floor, ill-conditioning, singular matrices, overflow, underflow, cancellation, NaN and oscillation. Stress tests include near-degenerate geometry, invalid valence, unsupported elements, wrong multiplicity, max-iteration=1, zero/negative step, interrupted process. Nonconverged outputs may be retained as diagnostics but never published as qualified final values. No hidden retry with changed scientific method.

## 9. Golden Master lifecycle
Live mode executes candidate and independent reference; golden mode executes candidate against previously approved reference artifacts without reference engine. Neither mode may use stored candidate output as a substitute for execution. Explicit evidence reuse mode may skip an unchanged test, labelled REUSED with original run ID, never fresh PASS. Golden creation requires live independent evidence or analytical derivation, all applicable invariants, method equivalence, reviewer approval and immutable hashes. A reference update creates a new version; preserve prior version and reason, review numerical diff and affected requirements. No automatic golden regeneration in CI or after failures. Missing/corrupt artifact blocks. Reference drift triggers investigation, not blind acceptance. Golden records reference uncertainty and environment; platform applicability must be justified.

```mermaid
stateDiagram-v2
[*] --> Proposed
Proposed --> LiveChecked
LiveChecked --> Reviewed
Reviewed --> Approved
Approved --> Superseded
LiveChecked --> Rejected
Reviewed --> Rejected
Approved --> Revoked
```

## 10. Execution and failure handling
```text
run(case, mode):
  validate_manifest_and_dependencies(case)
  validate_method_equivalence_and_domain(case)
  reference = live_reference(case) if live else verified_golden(case)
  candidate = execute_actual_candidate(case, bounded_budget)
  check_expected_termination(candidate, reference, case)
  normalize_and_align_without_fitting_agreement()
  evaluate_comparators_and_independent_invariants()
  persist_raw_outputs_and_evidence_atomically()
  return deterministic_verdict()
```
For expected negative cases compare termination and absence of prohibited result, not missing numeric values. Timeout terminates external process tree; native cancellation is cooperative and resource lease remains until actual stop. Use isolated temp dirs, explicit argv, no arbitrary shell, bounded output and input sizes. Fail closed on parser ambiguity. Distinguish reference failure from candidate failure; reference failure cannot establish candidate correctness. Capture crash evidence without publishing incomplete artifact as complete. Runtime qualification manifest is consumed by Capability Registry, not dynamically generated by untrusted project data.

## 11. Regression selection and CI
Dependency fingerprint includes candidate source/build, transitive dependencies, fixture, adapter, comparator, invariant, policy, reference/golden and relevant environment. Compute conservative impact closure through method→case→requirement→release slice. Unknown impact means rerun broader suite. Reuse only intact evidence with matching relevant fingerprints and approved applicability; never infer unchanged behavior from filename alone. Changes to shared normalization, units, atom mapping, numerical libraries or comparator invalidate all affected cases. Golden-only CI default offline; optional live qualification job with pinned environment. Required release suite always runs on actual release candidate, including production service and packaged offline J01–J04. Preserve historical results without rerunning unrelated expensive reference generation. Report fresh/reused/blocked/not-run separately. No pass-rate denominator manipulation.

Suggested CLI (adapt existing commands): `python verification/harness.py list`, `run --case ID --mode live|golden`, `report`, `golden update --reason ...` with explicit review gate. Nonzero exit for required FAIL/BLOCKED/NOT_RUN; no success on empty selection. Keep machine-readable JSON report and compact human summary. Test comparator with deliberately corrupted references, units, sign, atom permutations, NaN, threshold boundaries and expected rejection; a harness that never fails is not qualified.

## 12. Performance and computational optimization
Profile reference startup, candidate startup, parsing, numerical kernel, comparison, serialization, artifact I/O, peak RSS and wall time separately. Record hardware, OS, compiler, BLAS, threads, input size and cold/warm distinction. Use fixed seeds and deterministic ordering where applicable; repeat timings (proposed >=5 warm samples; report sample count and median/range, p95 only with sufficient samples). Do not claim speedup across different methods or hardware. Limit concurrent processes and BLAS threads to resource budget; avoid nested oversubscription. Reuse parsed immutable inputs and exact reference artifacts, batch independent cases only if isolation and provenance remain intact. Stream large matrices/artifacts where useful; avoid duplicate copies. For ERI use small qualified fixtures; do not allocate dense K^4 tensors without checked resource estimate. For stochastic tests predeclare sample size, metric, confidence interval and equivalence margin; failure to reject difference is not equivalence. Performance regression threshold calibrated from repeated baseline, separate from scientific pass. Never loosen numerical accuracy to meet timing without a separately qualified method.

## 13. Verification matrix
| ID | Test and acceptance |
|---|---|
| RHV-T01 | Registry schema, unique IDs, SRD links and dependency closure |
| RHV-T02 | Method mismatch (basis/charge/units/variant) rejected before comparison |
| RHV-T03 | Exact graph/discrete comparisons, explicit format loss |
| RHV-T04 | Scalar tolerance boundary, near-zero, negative values, unit mismatch |
| RHV-T05 | Matrix shape, worst element and norm; local error cannot hide in RMS |
| RHV-T06 | Proper rotation alignment, reflected chiral geometry rejected |
| RHV-T07 | Eigenvector phase and degenerate subspace equivalence |
| RHV-T08 | Independent analytical mass and harmonic energy/gradient |
| RHV-T09 | Rigid transform and atom permutation metamorphic tests |
| RHV-T10 | SCF integral mapping and density/energy/residual invariants |
| RHV-T11 | Max iterations and false convergence rejected |
| RHV-T12 | Step/grid refinement and ill-conditioning diagnostics |
| RHV-T13 | Stochastic seed/repetition and distribution policy |
| RHV-T14 | Golden hash corruption and missing artifact block |
| RHV-T15 | Golden update cannot overwrite approved evidence silently |
| RHV-T16 | Live vs golden agreement on same qualified fixture |
| RHV-T17 | Reference unavailable and incompatible version block |
| RHV-T18 | Candidate timeout/cancel/crash and process cleanup |
| RHV-T19 | NaN/Inf, malformed output, truncation and invalid schema |
| RHV-T20 | Impact closure and stale evidence invalidation |
| RHV-T21 | Empty selection and missing required case fail release gate |
| RHV-T22 | Actual production provider vs independent reference |
| RHV-T23 | Cache and fresh execution distinguished; corrupt cache rejected |
| RHV-T24 | Screening boundary, unknown rows, Case001 and independent transfer |
| RHV-T25 | Resource/performance measurement reproducibility |
| RHV-T26 | Packaged offline release and provenance manifest |
RHV-T06–13 are activated when relevant capabilities are qualified; future method-specific tests do not block unrelated Desktop 0.1. Existing H1–H3 tests retain original IDs; map rather than rename. Each test records observed outcome, fixture, source commit and artifact hashes. No tests executed by this specification.

## 14. Implementation sequence and acceptance
RHV-01 audit current harness/PR, map existing H1–H3 evidence and requirements; preserve valid artifacts. RHV-02 consolidate contracts and deterministic comparators; test harness itself. RHV-03 formalize golden integrity, review and evidence reuse. RHV-04 qualify T01 production provider with existing descriptor references and independent arithmetic. RHV-05 qualify T02 screening with approved 12–20 molecule dataset, boundary and unknown rows, independent transfer. RHV-06 verify T03 reproduction, cache, exports and provenance. RHV-07 conditional C01/C02 qualification only if exposed; H2O follow-up independently, no QM release gate. RHV-08 CI impact selection and full release suite; packaged Windows x64 offline acceptance. RHV-09 future force-field/optimizer qualification using same contracts. Keep minimal changes; no new crates or framework without measured need. Use existing Ponytail/Karpathy workflow if installed; no automatic hook trust.

Definition of done for mandatory slice: all required cases have fresh release-candidate evidence, independent references with integrity and method equivalence, deterministic verdicts, negative tests, no unresolved required failures, bounded execution, production path verified, exact evidence linked to SRD and release matrix. Conditional capabilities absent or explicitly disabled until qualified. Future methods require method-specific qualification plan before exposure. Historical H1–H3 results are not automatically promoted to full SRD closure. Proposed tolerances and resource targets require calibration/review. Repository and current CI were not inspected or modified in this document preparation.
