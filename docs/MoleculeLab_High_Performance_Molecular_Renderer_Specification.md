# MoleculeLab — High-Performance Molecular Renderer Specification
Version 1.0 | Proposed | 2026-12-20 | D03 / Desktop 0.1

## 1. Scope and authority
Read with Canonical Molecular Data Model v1.0 sections 3–5 and MVP Implementation Specification section 5, Scientific Document Model, UX-D01–D06 and Release Acceptance Matrix. This is a technical refinement, not approval of CR-01–07 or C03. Inspect current repository and pinned comp-chem before implementation. Reuse compatible existing viewer code after license/API audit. Desktop 0.1 requires viewing qualified structures, not full drawing, force-field optimization or cartoon rendering. Streaming optimization is a tested interface extension; real optimizer requires separate qualification. No claim of Avogadro performance parity.

## 2. Technology and module boundaries
Use existing Tauri 2 + React TS, pinned Three.js WebGLRenderer (verify selected release supports WebGL2 and target WebView2), Rust f64 canonical geometry. React mounts one viewport and manages UI state; imperative SceneController owns GPU resources. No React component per atom, no new Rust crate unless justified. Candidate modules within existing desktop tree: viewport/SceneController.ts, renderContracts.ts, buffers.ts, representations.ts, picking.ts, lod.ts, frameStream.ts, diagnostics.ts. Rust preparation lives beside existing application services. Use built-in Three.js InstancedMesh, BufferGeometry, Raycaster, OrbitControls if compatible; no extra state framework or custom shader until profiling justifies. Pin package and lockfile. Verify GPU capability and driver at runtime; do not silently switch to a scientifically misleading view.

```mermaid
classDiagram
class RenderSnapshot {
  topologyRef
  geometryRef
  generation
  atomIds
  positionsF32
  bondIndices
  localOriginF64
}
class SceneController {
  mount(snapshot)
  applyFrame(delta)
  setRepresentation(mode)
  requestRender()
  dispose()
}
class BufferManager
class RepresentationBuilder
class PickingService
class LodPolicy
class FrameStream
class Diagnostics
SceneController --> RenderSnapshot
SceneController *-- BufferManager
SceneController *-- RepresentationBuilder
SceneController *-- PickingService
SceneController *-- LodPolicy
SceneController *-- FrameStream
SceneController *-- Diagnostics
```

## 3. Scientific contract and transport
Stable AtomId strings (u64 decimal if applicable) scoped to lineage; dense u32 indices are render-local only. Bond endpoints reference dense indices; retain BondId mapping. Snapshot includes schema version, exact topology/geometry revision refs, generation, positions, element/radius/color attributes, bonds and local origin. Geometry must be complete and finite, in angstrom; no invented 3D for SMILES-only graph. 2D layout separate. Explicit H only displayed as vertices; attached H count remains metadata, no invented coordinates. Preserve aromatic/multiple bond semantics; disclose simplified representation. Unknown element/radius use documented neutral fallback, not scientific inference. Reject oversized counts before allocation, checked multiplication, invalid indices and duplicate IDs. Compute local origin in f64 with overflow-safe arithmetic, subtract then cast, verify finite f32 and precision budget; if extent exceeds supported range report limitation. Scientific distances measured in f64 from exact revision, not GPU coordinates.

```rust
// Pseudocode; use existing revision and ID types.
struct RenderSnapshot { topology: RevisionRef, geometry: RevisionRef,
 generation: u64, origin_angstrom: [f64;3], atom_ids: Vec<AtomId>,
 positions: Vec<[f32;3]>, elements: Vec<u8>, bonds: Vec<[u32;2]> }
fn prepare(t, g, limits) -> Result<RenderSnapshot> {
 validate_exact_mapping(t,g)?; check_limits(t,limits)?;
 let origin = safe_center(g)?;
 let index = dense_index(t.atom_ids)?;
 let positions = map_geometry_in_topology_order(g,index,origin)?;
 validate_f32_error(positions,g,origin)?;
 build_snapshot(t,g,index,positions,origin)
}
```
Start with typed JSON IPC for small snapshots; measure serialization and peak copies. For large arrays use supported Tauri binary response/channel only after API verification; versioned little-endian header with counts, offsets, lengths, exact refs, bounded payload. Reject truncated/overlapping sections. No base64 by default. Transfer ArrayBuffer to Web Worker when needed, ownership explicit; never transfer the only authoritative buffer. Avoid SharedArrayBuffer unless platform isolation and benefit established. No synchronous IPC in animation loop.

## 4. GPU instancing and representations
Use shared unit sphere and cylinder geometry, shared materials and per-instance transforms/colors. Group by representation/LOD/material only when necessary, not per element if instance colors suffice. Atom matrix = translate(local xyz) * uniform scale(radius). Bond cylinder aligned along endpoint vector, midpoint translation, length scale; skip zero-length segments with diagnostic, no divide by zero. Two half-cylinders for endpoint colors; double/triple offset using stable perpendicular, aromatic dashed or explicit legend; simplified single centerline permitted only in wireframe with legend. Do not infer bonds by distance in renderer. Recompute bounds after position changes; use conservative bounds for streaming or disable culling for small batches only after measurement. Mark instanceMatrix/instanceColor needsUpdate once per batch; use supported update ranges if verified. Dispose geometries, materials, textures, render targets, controls and listeners on teardown; shared resources ref-counted or single owner.

| Mode | Geometry | Scientific semantics | Release |
|---|---|---|---|
| Ball-and-stick | instanced spheres + cylinders | scaled display radii, explicit bonds | required |
| Space-filling | instanced spheres | pinned van der Waals radii table, source and fallback | proposed D03 extension |
| Wireframe | batched LineSegments + optional atom markers | connectivity, not physical radii | proposed D03 extension |
| Cartoon | backbone spline/ribbon | residue/chain/secondary structure provenance | later, requires biomolecular schema |

Cartoon must not be generated from arbitrary atom order. Future PDB/mmCIF residue/chain, missing residues, altloc and secondary structure contracts required. No scientific surface or orbital visualization in MVP.

```typescript
function build(snapshot, mode) {
  validateSnapshot(snapshot);
  const atoms = makeInstancedSphere(snapshot.count, lod);
  for (let i=0;i<snapshot.count;i++) {
    atoms.setMatrixAt(i, atomTransform(snapshot, i, mode));
    atoms.setColorAt(i, elementColor(snapshot.elements[i]));
  }
  atoms.instanceMatrix.needsUpdate = true;
  const bonds = buildBatchedBonds(snapshot, mode);
  return {atoms, bonds, pickMap: snapshot.atomIds};
}
```
Reuse scratch Matrix4/Vector3/Quaternion; no per-frame allocation proportional to N. Initial build O(N+B); coordinate update O(N+B) worst case, sparse update O(K+incident bonds) with adjacency index if measured useful. No dense NxN matrix.

## 5. Camera, interaction and picking
Perspective/orthographic view as supported; fit bounding sphere, sensible near/far planes, resize with ResizeObserver, cap device pixel ratio initially 1.5 (configurable), preserve aspect. Orbit, pan, zoom, fit, click selection, clear with Escape; distinguish drag from click via pointer threshold. Render on demand, schedule at most one requestAnimationFrame; continuous frames only while damping/animation/streaming requires. Selection uses stable ID and topology revision, not instance index across rebuilds. Initial CPU raycast against InstancedMesh, nearest visible hit; measure p95. For wireframe use explicit atom markers or screen-space tolerance with documented priority. Handle hidden atoms and occlusion. If CPU raycast exceeds budget, consider spatial grid/BVH or GPU ID pass; GPU picking uses non-MSAA offscreen target, unlit integer/encoded IDs, no color conversion/blending, background reserved, DPR and Y flip tested, synchronous readback measured, revision-tagged result discarded if stale. Selection overlay must not change chemical color data or scientific hash. Highlight via separate small overlay or instance color restoration. Keyboard/table selection alternative.

```text
pick(pointer, sceneGeneration):
  hit = nearest_visible_intersection(pointer_to_ndc(pointer))
  if generation_changed: discard
  if hit: select(topologyRef, instanceToAtomId[hit.instanceId])
  else: clear_selection()
  requestRender()
```

## 6. Dynamic geometry and optimization preview
FrameDelta contains jobId, topologyRef, baseGeometryRef, sequence, positions or changed dense indices, origin identity, optional iteration/energy/gradient diagnostics with units. Immutable final geometry comes from Rust only. Preview frames are transient, labeled Running/Preview; do not create document revisions per iteration. Latest-wins bounded mailbox (one pending frame), target 10–20 updates/s initially, coalesce intermediate frames, never drop terminal status or final authoritative result. Reject wrong job, topology, base revision, sequence <= last, nonfinite or malformed frame. Full snapshot on topology/origin change. Recompute incident bonds and bounds; no interpolation by default; if added label as visual interpolation. Cancellation/failure preserves last committed geometry; preview may be inspected as explicitly uncommitted, not successful result. On success user reviews final geometry and commits via existing revision service. Scientific convergence belongs to optimizer, not renderer; renderer must not infer convergence from visually stationary atoms or frame rate.

```mermaid
sequenceDiagram
participant R as Rust Compute Runtime
participant Q as Bounded frame mailbox
participant V as SceneController
participant S as Project Store
R->>Q: Preview(job, seq, topology, xyz)
Q->>V: Latest valid frame
V->>V: Update atom and bond buffers
R->>V: Terminal status + final geometry ref
alt Converged and user accepts
V->>S: Commit exact final revision
else Failed or cancelled
V->>V: Restore committed geometry
end
```

## 7. Multithreading and scheduling
GPU commands and WebGL context stay on UI thread for initial release. Rust worker pool prepares snapshots outside Tauri UI event loop; reuse existing bounded scheduler, no nested Rayon pools. Parallelize independent chunks only after profile shows benefit; deterministic index order, no shared mutable writes. JS Web Worker optional for large buffer conversion/LOD preparation; transfer ownership and cancel stale work using generation token. OffscreenCanvas worker renderer is later experiment, requires WebView2 support and measured benefit. Never assume GPU instancing means multithreaded rendering. Reserve UI responsiveness by limiting compute threads (initial max logical cores minus one, at least one, configurable and measured). Coalesce progress notifications. No unbounded queues.

## 8. Adaptive LOD and resource budgets
Start with three shared sphere meshes (candidate 24x16, 12x8, 6x4 segments) and cylinder radial segments 12/8/6. Select by projected radius in pixels (initial thresholds 12 and 4 px, hysteresis 20%); group instances into buckets only when camera settles or threshold crossed. Prefer whole-scene quality presets first if per-atom rebucketing costs more than saved GPU work. Frame-time controller uses rolling p95, degrades after sustained budget violation and upgrades only after sustained headroom; do not oscillate each frame. Never hide atoms silently or change scientific coordinates; show active representation and quality. Manual override. Cap labels to selected/visible subset. Large structures default to wireframe only with explicit notice and user override within budget.

Memory accounting: scientific xyz 24N bytes; render xyz 12N; instance matrices 64N; RGB float colors 12N; bond indices 8B; two half-bond matrices 128B. At N=50k B=60k, matrices alone 3.2 MB atoms + 7.68 MB bonds; actual CPU/GPU copies, geometry, render targets and driver overhead additional. Estimate before allocation; initial soft viewport buffer budget 128 MiB, hard candidate 256 MiB (calibrate, not measured VRAM). Track owned buffer bytes and renderer.info counts; do not report these as actual VRAM. Release unused representations, avoid keeping all LOD copies resident. Context lost: pause, show recoverable state, rebuild from last valid snapshot on restore; if unavailable offer 2D/table inspection. No silent software rendering performance claim.

## 9. Benchmark protocol and proposed gates
Use packaged Windows x64 WebView2 on declared 8 GB baseline, record CPU/GPU/driver/OS/WebView2/Three.js version, power mode, viewport 1280x720 CSS pixels, DPR 1, representation, atom/bond counts, mesh segments, fixture SHA. Test synthetic sparse graphs labeled rendering-only at 100/1k/5k/10k/25k/50k atoms; add licensed real molecular structures with pinned source and exact topology. Synthetic geometry must not enter scientific harness as real chemistry. Compare A naive per-object meshes (bounded small sizes), B instancing, C instancing+LOD, D optional worker; same camera path, representation and image quality for speed comparisons; disclose quality changes separately. Avogadro 2 comparison optional only with actual installed version, same structure/viewport/representation and reproducible procedure; no marketing claims as benchmark.

Warmup 5 s, 30 s scripted orbit/zoom, 3 independent runs; report per-run p50/p95/p99 frame intervals, dropped frames, CPU preparation time, upload-to-first-visible-frame latency, picking latency, RSS, owned buffer bytes, draw calls/triangles, context loss. requestAnimationFrame interval is presentation proxy, not GPU execution time; optional EXT_disjoint_timer_query_webgl2 only when supported and non-disjoint. Idle test 30 s: no continuous rendering after controls settle. Stream test 10 Hz for 60 s, record received/applied/dropped frames and terminal delivery. Cold and warm load separately. Measure memory after 20 open/close cycles; check retained resources and bounded growth, not exact GC timing.

| Atoms | Ball-and-stick p95 frame interval target | First visible frame target |
|---:|---:|---:|
|100|16.7 ms (60 Hz display)|0.5 s|
|1,000|33.3 ms|1 s|
|5,000|50 ms|2 s|
|10,000|66.7 ms|3 s|
|25,000|characterize, wireframe fallback|measure|
|50,000|characterize, bounded memory or explicit rejection|measure|

Targets provisional until hardware calibration. Picking p95 <=100 ms at 5k proposed; UI input responsiveness p95 <=100 ms during streaming proposed. Report failure, never relax threshold silently. No guarantee of scientific calculation at these sizes.

## 10. Verification matrix
| ID | Test | Expected evidence |
|---|---|---|
| REN-T01 | snapshot mapping, reordered atoms | exact stable ID mapping |
| REN-T02 | missing/NaN/overflow geometry, malformed buffers | typed rejection before GPU allocation |
| REN-T03 | f64 to local f32 | error bound documented; scientific hash unchanged |
| REN-T04 | bond transforms incl parallel/antiparallel/zero length | finite transforms, correct endpoints or diagnostic |
| REN-T05 | representations and radius policy | semantic legend, no topology mutation |
| REN-T06 | picking overlapping atoms, resize/DPR, reorder | nearest visible stable ID |
| REN-T07 | camera and selection | no scientific revision change |
| REN-T08 | frame order, wrong job/revision, cancellation | stale frames rejected, final status retained |
| REN-T09 | stream stress | bounded mailbox and correct final revision |
| REN-T10 | LOD hysteresis | stable buckets, no silent atom omission |
| REN-T11 | context loss/restore | recover or explicit fallback |
| REN-T12 | resource disposal/reopen | no retained owned resources |
| REN-T13 | offline packaged launch | no CDN/network dependency |
| REN-T14 | benchmark matrix | raw logs, hardware, fixture and commit hashes |
| REN-T15 | 2D-only input | no fabricated 3D |
| REN-T16 | Reference Harness compatibility | unchanged applicable H1–H3 evidence; impacted tests only |

Unit tests Rust mapping/limits and TS transforms/LOD/stream; integration tests real IPC and actual WebGL context; E2E packaged viewport with user selection, representation switch, save/reopen. Screenshot regression only on pinned renderer environment with tolerance; semantic assertions primary, pixel equality across GPUs not required. Test context loss with supported WEBGL_lose_context extension where available. Scientific tests remain separate from rendering benchmarks. No convergence criterion for rendering; numerical precision and finite transforms are acceptance checks.

## 11. Implementation sequence and acceptance
R01 inspect existing viewer, dependencies and MDM contract; R02 minimal snapshot adapter + tests; R03 one instanced ball-and-stick viewport; R04 picking/camera/selection; R05 wireframe and space-filling subject to scope approval; R06 bounded frame interface with synthetic stream test; R07 profile baseline then LOD/worker only where justified; R08 packaged E2E and benchmark evidence. Deliver first vertical slice before optimizing 50k atoms. Use Ponytail ULTRA for consequential choices and LITE for focused implementation if available, verify actual syntax; no automatic hook trust. Karpathy principles: smallest change, measurable goal, no speculative architecture. Preserve current PR and historical evidence; no upstream edits/main merge without approval. Update existing trace matrix only after actual evidence, not by declaring this document complete. Stop or report blocker if WebGL2 unavailable, licensing unresolved, scientific mapping lossy, or benchmark cannot run. Record source commit, lockfiles, commands, raw logs, environment and artifact hashes. Do not claim implementation, test execution or performance from this specification alone.
