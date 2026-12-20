# MoleculeLab — Scientific Compute Runtime Specification
Version 1.0 | Proposed | 2026-12-20 | D05 / Desktop 0.1

## 1. Authority and scope
Refines D05 (WF-01, WF-02, WF-04, WF-07, CPU-01, NFR-02, NFR-03, API-01), with D01/D02/D04 dependencies and D06–D09 consumers. Read alongside Master SRD v1.2, MVP Implementation Specification §7, Scientific Document Model, Canonical Molecular Data Model, Renderer Specification §7 (frame protocol), Template Registry T01–T05 and J01–J06. CR-01–07 remain pending formal approval. C01/C02 are conditional; C03 optimizer is proposed, not a mandatory gate. Existing historical requirements and evidence remain intact. This is a design, not an implementation or measured benchmark.

MVP: offline local CPU, T01 descriptors, T02 screening, T03 reproduction, fixed typed workflows, explicit review, bounded jobs, exact cache, immutable results, cancellation and recovery. C01 conformers only within qualified domain. QM, MD, external providers, GPU and remote workers are extension contracts, not deliverables. Never require Python, AI or internet for the mandatory path.

## 2. Reuse and technology
Inspect current PR, lockfiles, ml-core compute/scheduling/workflow/provenance modules and pinned comp-chem before coding. Prefer existing Rust services, serde, sha2, SQLite transaction service, std threads and bounded channels or existing Tokio runtime. CPU-heavy work must not occupy async/UI executor. If Tokio exists, use bounded admission before spawn_blocking; aborting its handle does not stop a running blocking task. Rayon only after profiling; one shared bounded pool, no nested unrestricted pools. Candidate external adapter uses std::process with explicit argv and controlled environment; Windows Job Objects / Unix process groups are conditional platform mechanisms, verify actual tree termination. No new orchestration framework, broker, database server, dynamic plugin loader or separate crate without evidence. Pin dependencies and audit licenses. RDKit/PySCF remain independent reference tools, not automatic production fallbacks.

```mermaid
classDiagram
class ApplicationService
class ScientificRequest
class CapabilityRegistry
class ComputePlanner
class ApprovedPlan
class JobRunner
class ResourceLedger
class ScientificProvider
class ResultValidator
class ProjectStore
class FrameMailbox
ApplicationService --> ComputePlanner
ComputePlanner --> CapabilityRegistry
ComputePlanner --> ScientificRequest
ComputePlanner --> ApprovedPlan
ApplicationService --> JobRunner
JobRunner --> ApprovedPlan
JobRunner --> ResourceLedger
JobRunner --> ScientificProvider
JobRunner --> ResultValidator
JobRunner --> ProjectStore
JobRunner --> FrameMailbox
```
Logical responsibilities, not mandatory classes. Use existing types when equivalent.

## 3. Typed contracts and scientific identity
```rust
// Pseudocode; adapt existing API rather than duplicate it.
struct ScientificRequest {
    operation: OperationId,
    schema_version: u32,
    inputs: Vec<RevisionRef>,
    method: MethodSpec,
    parameters: TypedParameters,
    seed: Option<u64>,
    limits: ExecutionLimits,
}
struct ProviderCapability {
    provider: ProviderFingerprint,
    operation: OperationId,
    method_contract: MethodContractId,
    qualified_domain: DomainPredicate,
    evidence: EvidenceRef,
    cancellation: CancellationMode,
    enforcement: EnforcementCapabilities,
}
struct ComputePlan {
    request_hash: ContentHash,
    workflow_revision: RevisionRef,
    provider: ProviderFingerprint,
    estimate: ResourceEstimate,
    reservation: ResourceBudget,
    policy_version: u32,
    plan_hash: ContentHash,
}
struct Approval { plan_hash: ContentHash, principal: LocalPrincipal }
```
Method includes explicit units, conventions, algorithm/version, requested accuracy and relevant numerical controls. RHF example includes basis, charge, multiplicity, spherical/cartesian convention and SCF policy. Descriptor example includes MW average vs exact, HBD/HBA definition, TPSA/logP variant. No generic string tolerance shared across methods. Validate finite values, sizes, dimensional units, required fields, schema and revision integrity. Unknown is not zero. No implicit hydrogen duplication. Scientific identity includes geometry only when the method uses it; full plan still binds exact document revisions. Stable serialization, domain-separated hashes and canonical ordering follow MDM. Separate request, cache and approval identities. Approval binds resource limits and provider; edits invalidate approval. Do not hash self-referential plan_hash. Recheck provider availability, qualification and input integrity at dispatch. Historical immutable input can be reproduced explicitly even if current document has changed; stale interactive draft cannot execute silently.

## 4. Capability registry and deterministic selection
Provider registration records exact build/version, executable or library fingerprint, supported methods, domain restrictions, independent evidence, resource model, licensing and cancellation/enforcement capabilities. Availability and qualification are separate. Qualification is scoped to method, parameters, domain and environment; a passing RHF fixture does not qualify DFT or arbitrary molecules. Runtime must not accept arbitrary user commands or discover executables from untrusted project paths.

```text
plan(request, inventory, policy):
    validate_schema_and_inputs(request)
    candidates = registry.match_exact_method_contract(request)
    candidates = filter(qualified_domain && available && license_allowed)
    candidates = filter(required_enforcement_supported && policy_allowed)
    for p in candidates:
        estimate = estimate_resources(p, request)
        reject if estimate unknown and no safe bounded policy exists
        reject if reservation cannot fit configured maximum budget
    rank remaining by explicit policy and stable provider ID tie-break
    return immutable plan + rejected reasons, or BLOCKED
```
Default MVP has one qualified local provider, no elaborate scoring. Future ranking: scientific equivalence first, then policy (offline/privacy, budget), measured runtime/RSS for comparable workloads, stable tie-break. Estimates do not prove equivalence. Do not silently change basis, functional, precision, seed, cutoffs or convergence controls. Provider fallback requires a new reviewed plan unless an exact qualified alternative was explicitly authorized; MVP requires new approval. Missing provider yields actionable blocked status, not a fabricated result. Record selection and rejected reasons. Historical benchmark data must match provider/build/hardware/workload before reuse.

## 5. Resource estimation and admission
Budget dimensions: CPU threads, estimated peak RAM bytes, wall deadline, temporary disk/output bytes; GPU/VRAM and network/cost disabled in MVP. Distinguish configured capacity, current reservations, measured usage and enforceable limits. Probe OS available memory, logical CPUs and disk; account for UI and other processes. Proposed 8 GiB baseline: one active CPU job, one thread initially, reserve at least 1 GiB available-memory headroom, configurable runtime memory ceiling 2 GiB, bounded queue 32 jobs, no automatic resource expansion. These are calibration starting points, not guaranteed safe OS limits. Effective budget is min(configured cap, available minus headroom, remaining reservation capacity), with checked arithmetic. If no safe estimate, block or use separately qualified small-domain cap. Recheck at dispatch; avoid busy polling.

Resource models: graph descriptors O(N+B) storage plus provider-specific temporary allocations (not all descriptors linear); batch cost sum of item estimates, peak bounded by active items; conformers scale with atom count, number of conformers and actual distance matrix/algorithm; dense RHF AO matrices ~8K² bytes each, conventional full ERI tensor ~8K⁴ bytes before symmetry/compression, not total process memory. For K=100 full ERI alone ~763 MiB; K=200 ~11.92 GiB. Direct/DF algorithms differ and must have distinct measured models. Never estimate QM solely from atom count. Use checked multiplication and reject overflow before allocation. No automatic switch to direct/DF or another basis. For future GPU, include device capability and VRAM separately; no assumption shared RAM equals free VRAM.

Estimate from measured envelopes per provider/domain: baseline overhead + algorithmic allocation estimate + calibrated safety margin. Record predicted vs observed peak RSS and duration; retain sample count, environment and confidence/unknown. Do not train ML estimator in MVP. Logical memory reservations are admission controls, not hard memory enforcement. Native allocation limits require bounded algorithm/data sizes; native thread timeout cannot forcibly stop arbitrary Rust code safely. If strict hard limit required and unsupported, block. External process memory limits only advertised if implemented and tested on target OS. Disk/output limits enforced during writing, not just estimated.

## 6. Scheduler, workflows and concurrency
Use existing typed RWIR/DAG; fixed T01/T02/T03 templates. Validate unique nodes, acyclic dependencies, port types/units/cardinality, immutable input references and qualified capability. Stable topological order; independent nodes may run concurrently later under the same resource ledger. T01 import/validate/calculate/result; T02 validate dataset/calculate per row/filter/report; T03 verify prior result/review/reuse or rerun/compare/export. No free graph editor in MVP. Failed required dependency blocks descendants; independent branches may proceed under explicit policy. Screening row failure is Unknown, not false or zero. Preserve stable input row ordering regardless of completion order. Aggregate status Partial if permitted and rows failed; never label complete success. Case001 requires approved expected membership and missingness policy.

```text
submit(plan, approval, idempotency_key):
    verify_approval_and_current_context(plan, approval)
    transaction: insert unique job or return existing matching job
    enqueue_bounded(job)
worker():
    take_next_eligible_job_in_stable_order()
    revalidate_inputs_provider_and_limits()
    acquire_resource_lease_atomically_or_wait()
    try:
        transition(Queued, Running)
        if verified_cache_hit and reuse_allowed: publish_reuse_atomically()
        else: run_provider_and_validate_then_publish()
    finally: release_lease_once()
```
Use transactional job state plus in-memory bounded dispatch, not two independent authoritative queues. On restart reconcile durable queued/running records; do not silently rerun interrupted jobs. Queue full returns explicit rejection. Duplicate submission with same key and different plan is conflict; repeated identical request may intentionally create new run with new key. FIFO eligible order initially; avoid starvation with bounded wait/explicit blocked reason, no complex priority system. Resource acquisition atomic across dimensions, release via RAII; no hold-and-wait deadlock. Reserve before worker spawn. Set provider thread count explicitly; external OMP/MKL/OpenBLAS limits where supported and verify, avoid nested oversubscription. UI thread remains responsive; batch parallelism only after profiling.

## 7. State machine and cancellation
```mermaid
stateDiagram-v2
[*] --> Draft
Draft --> Validated
Validated --> Approved
Approved --> Queued
Queued --> Running
Queued --> Cancelled
Queued --> Blocked
Running --> Cancelling
Running --> ValidatingResult
Running --> Failed
Running --> Interrupted
Cancelling --> Cancelled
Cancelling --> Failed
Cancelling --> Interrupted
ValidatingResult --> Succeeded
ValidatingResult --> Partial
ValidatingResult --> Failed
ValidatingResult --> Cancelled
ValidatingResult --> Interrupted
Approved --> Draft: edit invalidates approval
```
Blocked is not success; retry creates a new attempt after review. Succeeded includes verified cache reuse with explicit origin. Terminal states immutable; diagnostics include reason codes (INVALID_INPUT, UNSUPPORTED, PROVIDER_MISSING, RESOURCE_LIMIT, NON_CONVERGENCE, NUMERICAL_ERROR, TIMEOUT, CANCELLED, CORRUPT_ARTIFACT, IO_ERROR, INTERNAL_ERROR). Distinguish status from error code. Progress is measurable count/iteration only, otherwise indeterminate. Cancellation token checked at bounded safe points; report Cancelling until actual stop. Deadline monotonic; timeout requests stop, never claim worker terminated until confirmed. External adapter terminate process tree, drain bounded stdout/stderr concurrently, grace period then kill where supported, verify exit and cleanup. Native uncooperative worker retains lease and remains cancelling/overdue; do not free budget or launch replacement while still active. Strict deadline needs process isolation if provider cannot cooperate. Define atomic publication race: cancellation accepted before commit prevents successful publication; after commit return already completed. No terminal event before durable transaction. Crash recovery marks orphaned running/validating/cancelling jobs Interrupted, checks external processes before reclaiming resources, preserves logs and staged artifacts, no automatic success.

## 8. Method-specific convergence and result validation
Runtime orchestrates; provider owns algorithm and reports diagnostics. Independent qualification validates method implementation; runtime validates every result contract, finiteness, dimensions, identity, applicability and termination. No generic tolerance, no success from process exit code alone. Descriptor methods noniterative: exact discrete counts, method-matched numerical tolerance in harness, unsupported values explicit. Conformer generation: requested/actual count, seed, topology/stereo/distance invariants; partial generation explicit, not energy convergence. C03 UFF proposed: RMS gradient <=0.001 and max component <=0.01 kcal/(mol Å), energy change diagnostic, max 500 iterations/10 s proposed; qualify thresholds and gradient convention, line search, parameter coverage and stereo preservation. Stagnation, iteration limit and timeout are not convergence. Geometry result requires user review before new geometry revision. Future RHF: explicit SCF energy and density/residual criteria (e.g. candidate 1e-8 Eh energy, 1e-6 density RMS, method-defined residual threshold), max iterations, overlap conditioning, electron count Tr(PS), C^T S C, finite energies; thresholds provisional and not inherited from unrelated fixtures. Unconverged orbitals/energies diagnostic only. MD is time integration, not minimization; validate timestep, ensemble, drift/statistics separately. No method exposed until corresponding reference qualification.

## 9. Exact cache and reproducibility
Cache key = domain-separated SHA-256 of normalized operation/schema, scientific input content identity, method/parameters/units, provider build and relevant dependency/environment fingerprints, seed and numerical settings. Include thread count/backend/precision when affecting results; conservatively include unknown relevant environment until equivalence proven. Exclude camera, UI layout, queue position and display rounding. Exact revision refs remain in provenance even if scientifically equivalent inputs reuse cache. Never reuse across method/provider versions without explicit qualified equivalence policy (not MVP). Stochastic unseeded runs noncacheable. Resource limits affecting scientific outcome included; conservative inclusion of all execution limits acceptable initially. T03 user chooses fresh execution or verified reuse; fresh bypasses lookup, does not erase old result.

```text
lookup(key):
    entry = index.find(key)
    if absent: MISS
    verify schema, qualification, artifact hash, result contract
    if invalid: quarantine index entry; report integrity failure
    return immutable result reference + original execution provenance
publish(job, result):
    validate output; stage artifacts; compute hashes
    durably finalize artifact files
    transaction: check cancellation/state; insert result revision,
        provenance, cache index and terminal state atomically
    emit terminal event after commit
```
Use existing ProjectStore protocol; filesystem and SQLite not one atomic transaction. Write temporary files, flush as supported, atomic rename within filesystem, commit DB references only after artifacts finalized. Orphans cleaned by explicit recovery after reachability check; never delete referenced historical results during cache eviction. Corrupt cache never silently reused; explicit fresh run may recover. Cache failure/cancel/nonconvergence not successful entries. Single-flight optional after profiling; duplicate suppression at submission sufficient MVP. No caching golden fixtures as production results. Provenance: input revisions/hashes, normalized method, provider build, environment, seed, limits, timings, convergence, warnings, output hashes, cache origin, source commit and qualification evidence reference.

## 10. Renderer and event transport
Use Renderer Specification FrameDelta contract: jobId, topologyRef, baseGeometryRef, sequence, origin identity, positions or changed dense indices, optional iteration/energy/gradient with units. For MVP descriptors no geometry frames. Synthetic stream tests qualify transport only; C03 real optimization requires separate acceptance. Separate reliable terminal/state channel from lossy preview channel. Bounded latest-wins mailbox one pending full frame per active stream; rate limit 10–20 Hz proposed, no unbounded IPC queue. Full frames first; sparse deltas only with explicit base sequence and reconstruction before coalescing, otherwise dropped delta corrupts geometry. Reject wrong job/revision/origin, stale sequence, invalid size/nonfinite values. Full snapshot on topology/origin change. Use existing Tauri IPC; benchmark JSON vs supported binary transport before adding complexity. UI receives sequence and generation, ignores stale frames after switching documents or terminal event. Final authoritative geometry comes from Rust f64 result, never from preview f32. On failure/cancel restore committed geometry; success shows final candidate, user accepts via revision service. No auto commit of intermediate frames.

```mermaid
sequenceDiagram
participant U as UI
participant R as Runtime
participant P as Provider
participant M as Preview mailbox
participant S as ProjectStore
U->>R: Preview request
R-->>U: Plan + limits + hash
U->>R: Approve exact plan
R->>P: Execute bounded request
loop Optional geometry updates
P->>M: Full preview frame
M-->>U: Latest valid frame
end
P->>R: Final result + diagnostics
R->>R: Validate result and cancellation
R->>S: Publish immutable result transaction
S-->>R: Committed result reference
R-->>U: Reliable terminal status
```

## 11. Security, isolation and errors
No shell interpolation, arbitrary executable paths, implicit downloads, network or AI calls. Validate untrusted file size, path traversal, symlinks, schemas, numeric bounds and output limits. External adapters future: allowlisted executable fingerprint, controlled working directory, minimal environment, no secrets in logs, explicit argv, bounded stdout/stderr, process tree cleanup; do not call this a sandbox unless OS isolation verified. Local principal/project scope checked at application service. Tauri commands narrowly allowlisted. Error payload includes stable code, safe user message, diagnostic reference, retryability and affected input/node; no raw secrets or full environment dumps. Retry only transient I/O or explicitly approved interrupted attempt, bounded count; never retry nonconvergence by silently changing method. Preserve original diagnostics and attempts.

## 12. Performance and numerical optimization
Profile first. Measure cold/warm startup, queue delay, planning/validation, provider time, serialization/IPC, persistence, cache lookup, peak RSS, CPU threads, UI input latency and preview drops. Distinguish wall time from CPU time and estimated memory from measured RSS; include child processes where measurable. Proposed baseline Windows x64, 8 GiB RAM, exact CPU/GPU/OS/WebView2/build recorded, offline. Compare 1/2/4 workers only if capacity permits; 12–20 approved Case001 molecules plus synthetic 100/1000-row stress, not new scientific qualification. Warmup 3, 20 measured repetitions for small operations, 5 for expensive cases (report limited sample count); fixed input/order/seed, separate cold and warm. Report raw samples median/p95/max and failures. Proposed planning p95 <=100 ms for small single molecule, UI input p95 <=100 ms during batch, cache hit faster than fresh only if measured, queue <=32, no leaked reservations after 100 cycles, preview pending <=1. Calibrate before treating timing as release gate; no invented speedup. Optimize repeated parsing, redundant copies, process launch, batch provider API, SQLite transactions, exact cache and bounded parallelism before SIMD/GPU. Preserve scientific output and deterministic ordering. No approximate math or relaxed convergence for speed without new method qualification.

## 13. Verification matrix
| ID | Test | Acceptance |
|---|---|---|
| SCR-T01 | schema/units/identity | malformed, NaN, overflow and unsupported rejected |
| SCR-T02 | capability selection | exact method/domain, deterministic tie, no silent fallback |
| SCR-T03 | approval | changed input/provider/limits invalidates plan |
| SCR-T04 | resource model | checked arithmetic, unknown estimates blocked safely |
| SCR-T05 | admission | concurrent reservations never exceed logical budget |
| SCR-T06 | queue/idempotency | bounded queue, duplicate/conflict behavior |
| SCR-T07 | DAG | cycles/ports rejected, stable order, dependency failure |
| SCR-T08 | cancellation | queued/running/commit race, lease retained until stopped |
| SCR-T09 | timeout | cooperative stop; uncooperative status truthful |
| SCR-T10 | crash recovery | interrupted jobs, no fabricated success, orphan handling |
| SCR-T11 | cache identity | method/provider/seed/environment changes miss; camera irrelevant |
| SCR-T12 | cache integrity | corrupted artifact rejected, historical result retained |
| SCR-T13 | convergence | nonconvergence/NaN/iteration limit not success |
| SCR-T14 | result contract | wrong input/mapping/units rejected |
| SCR-T15 | batch partial | unknown rows, stable order, no false membership |
| SCR-T16 | frame stream | bounded mailbox, stale/malformed frames rejected, terminal reliable |
| SCR-T17 | publication | fault injection before/after artifact/DB commit, cancel race |
| SCR-T18 | IPC parity | CLI and Tauri same normalized request and scientific result |
| SCR-T19 | security | untrusted paths/oversize/output/command injection rejected |
| SCR-T20 | performance | raw benchmark evidence, no leaked resources |
| SCR-T21 | harness integration | actual production path matches qualified references |
| SCR-T22 | packaged offline | J02–J04, no Python/AI/network dependency for mandatory path |
Use deterministic fake providers for scheduler faults and races, barriers rather than arbitrary sleeps; real comp-chem for scientific integration. Fake providers never count as scientific acceptance. Test external process tree only if feature implemented; mark not applicable otherwise. Preserve H1–H3 evidence; rerun affected dependency closure and mandatory release suite, not unrelated historical tests. Record commit, provider hashes, fixtures, commands, raw logs, environment, observed status. Reference Harness golden updates require independent evidence and explicit reason; no auto update on failure.

## 14. Implementation sequence and acceptance
SCR-01 audit existing implementation and map gaps to D05; SCR-02 typed requests/capability/plan/approval; SCR-03 bounded scheduler and durable state; SCR-04 production T01 provider and result validation; SCR-05 cache/persistence/recovery; SCR-06 T02/T03 fixed workflows; SCR-07 renderer mailbox contract and synthetic stress; SCR-08 IPC/UI integration; SCR-09 profiling and targeted optimization; SCR-10 packaged acceptance and evidence. Deliver first vertical slice early; no speculative distributed scheduler. Use Ponytail ULTRA for consequential decisions and LITE for focused implementation if installed, verify syntax, no automatic hook trust; Karpathy principles, minimal surgical changes, measurable goals. Preserve PR, no upstream edits/main merge without approval. Update trace only on evidence. D05 accepted only when actual production path, stale approval rejection, bounded admission, truthful cancellation, exact cache and recovery tests pass. D09 packaged offline acceptance remains separate. Blockers: unresolved license/API, missing qualified provider, unsupported required enforcement, missing Case001 assets, inability to test target platform. Do not claim completed implementation from this document.
