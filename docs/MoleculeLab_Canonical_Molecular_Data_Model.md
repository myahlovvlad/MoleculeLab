# MoleculeLab — Canonical Molecular Data Model
Version 1.0 | Proposed | 2026-12-20

## 1. Scope and authority
Detailed implementation contract for D01 (ARC-02, ARC-03), supporting D02–D05, D08, C01/C02 and proposed C03. Read with Master SRD v1.2, Scientific Document Model SDM-02–09 and MVP Implementation Specification sections 3–6, 12–13. CR-01–07 remain pending formal approval. Preserve existing IDs and evidence. Inspect current ml-core and pinned comp-chem before choosing concrete API names; the following types are pseudocode, not claims about existing APIs. Do not create a parallel chemistry engine or rewrite qualified algorithms.

## 2. Architectural decisions
- Rust owns immutable scientific snapshots; React owns view state. One application service for CLI/Tauri and future REST/MCP.
- Separate topology, geometry, electronic state, derived annotations and source provenance. Multiple geometries may reference one topology. No geometry is required for graph descriptors.
- Canonical means deterministic representation under a declared schema, not universal chemical equivalence. Atom-order-independent chemical identity is a separate qualified operation.
- Use existing comp-chem graph and adapters where lossless. Add a thin document boundary only for missing stable identity, revision, provenance and validation. No new crate unless an actual dependency boundary requires it.
- Candidate dependencies: serde, serde_json, sha2, existing error types (or thiserror), standard Vec/HashMap; reuse existing pinned dependencies. No mandatory RDKit/Python runtime. RDKit is a reference, not a substitute for production validation.

```mermaid
classDiagram
class MoleculeRevision {
  +DocumentId document
  +RevisionId revision
  +Topology topology
  +SourceRef source
}
class Topology {
  +Atom[] atoms
  +Bond[] bonds
  +StereoConstraint[] stereo
}
class Atom {
  +AtomId id
  +u8 atomic_number
  +optional isotope_mass_number
  +i16 formal_charge
  +HydrogenState hydrogens
  +optional radical_electrons
}
class Bond {
  +BondId id
  +AtomId a
  +AtomId b
  +BondKind kind
}
class GeometryRevision {
  +RevisionRef topology
  +AtomId[] atom_order
  +f64[N][3] positions_angstrom
  +GeometryOrigin origin
}
class ElectronicState {
  +RevisionRef topology
  +i32 total_charge
  +u32 multiplicity
}
class RenderSnapshot {
  +f32[] positions
  +u32[] bond_indices
  +AtomId[] pick_map
}
MoleculeRevision *-- Topology
Topology *-- Atom
Topology *-- Bond
GeometryRevision --> MoleculeRevision
ElectronicState --> MoleculeRevision
RenderSnapshot ..> GeometryRevision
```

## 3. Identity and graph contract
AtomId and BondId are opaque stable identifiers scoped to a document lineage, not array indices, SMILES atom order, element symbols or external atom maps. Use existing ID types; otherwise monotonically allocated u64 encoded as decimal strings over JSON to avoid JS precision loss. Never recycle deleted IDs within a lineage. Revision IDs distinguish immutable snapshots; content hashes identify bytes, not document identity. Copy/import into a new document allocates new IDs and records mapping if relevant. External atom-map labels remain separate optional metadata, not identity.

```rust
// Logical pseudocode: adapt to existing types.
struct Atom { id: AtomId, z: u8, isotope: Option<u16>,
  formal_charge: i16, h: HydrogenState, radical_electrons: Option<u8> }
enum HydrogenState { KnownAttached(u8), Unknown }
enum BondKind { Single, Double, Triple, Aromatic, Unsupported(SourceToken) }
struct Bond { id: BondId, a: AtomId, b: AtomId, kind: BondKind }
struct Topology { atoms: Vec<Atom>, bonds: Vec<Bond>, stereo: Vec<StereoConstraint> }
```
KnownAttached counts hydrogens represented as atom attributes (including bracket H counts), never explicit hydrogen vertices. Unknown is not zero. Preserve raw representation and parser hydrogen/aromaticity policy. Element Z 1–118 is structural validity, not provider coverage. Isotope mass number is not isotope mass; use pinned mass table for mass computations. Formal charge is not partial charge or oxidation state. Unknown radical state must block methods requiring known electron configuration. Do not use a single global implicit/explicit flag to discard mixed representations. Disconnected components are permitted; provider may reject mixtures/salts. Empty graph may be a UI draft but cannot be submitted for calculation. Unsupported bond types (coordination, query, multicenter) must be retained as raw source or explicit unsupported representation, never silently converted to single bonds. No self-bonds or duplicate unordered endpoint pairs in MVP.

## 4. Stereochemistry and aromaticity
Store tetrahedral parity relative to an explicit ordered ligand list (stable atom IDs plus an attached-H placeholder where supported). Store double-bond stereo relative to endpoint-specific reference substituents. Distinguish unspecified, specified, and unsupported stereo. CIP R/S and E/Z labels are derived under a named algorithm, not substitutes for graph-relative constraints. Permuting ligand order requires parity correction; do not reinterpret SMILES @/@@ as absolute R/S. On edit, revalidate affected constraints; if invalid, require explicit resolution. Do not assign stereo from a 2D drawing or arbitrary 3D coordinates. Preserve aromatic representation and source Kekule form where available; aromaticity model/version is provenance. Aromatic and Kekule forms are not byte-identical and may be chemically equivalent only under a qualified comparison. No automatic tautomer, protonation, salt stripping or neutralization. Enhanced stereo, atropisomerism, query atoms and coordination chemistry outside MVP unless separately qualified.

## 5. Geometry and coordinate frames
Geometry references exact topology revision/hash, not mutable document head. Complete geometry has exactly one finite xyz triple per atom, explicit order mapping, canonical angstrom units, Cartesian frame and origin (Imported, Generated, Optimized, UserEdited). Partial geometry may be retained as an explicitly incomplete artifact but cannot be submitted to methods requiring complete coordinates. 2D layout is a separate presentation/layout object, not a 3D geometry with z=0. Preserve source units and conversion provenance; bohr conversion uses a pinned constant. No automatic centering or rounding of scientific coordinates; renderer may subtract a local origin and cast to f32. Reject nonfinite values and overflow after conversion. Coincident atoms are a method-specific diagnostic, not universal graph invalidity. Periodic cell, fractional coordinates and trajectory frames are later extensions; reject unsupported periodic semantics rather than treating as isolated molecule.

```rust
struct Geometry { topology: RevisionRef, atom_order: Vec<AtomId>,
  xyz_angstrom: Vec<[f64;3]>, origin: GeometryOrigin }
fn validate_geometry(g, t):
  require g.topology == exact_ref(t)
  require len(g.atom_order) == len(g.xyz_angstrom) == len(t.atoms)
  require set(g.atom_order) == set(t.atom_ids) and no_duplicates(g.atom_order)
  require all_finite(g.xyz_angstrom)
```

## 6. Electronic state and quantities
Graph formal-charge sum is derived using checked wide integer arithmetic. Electron count for all-electron model = sum of nuclear charges including attached hydrogens minus total charge. Explicit H vertices count once. Unknown H or charge blocks this calculation. Electronic state charge must match graph formal-charge sum in MVP; different ionization states require explicit state/graph semantics in later release. For known electron count N and multiplicity M, require M>=1, N>=0, M-1<=N and (N-(M-1)) even. These are necessary, not sufficient, conditions. RHF additionally requires a supported closed-shell singlet; ECP electron counts and excited states need explicit later contracts. Never infer multiplicity from parity alone. Partial charges, orbital occupations, force-field atom types and calculated properties are method-specific results, not authoritative atom fields. Quantity contracts distinguish average mass, monoisotopic mass, energy, energy per mole, length and dimensionless values; reject incompatible dimensions.

## 7. Validation pipeline and errors
```mermaid
flowchart TD
 A[Bounded raw input] --> B[Parse with pinned adapter]
 B --> C[Structural validation]
 C --> D[Normalize explicit units and representation]
 D --> E[Chemical perception and diagnostics]
 E --> F[Immutable revision]
 F --> G[Method capability validation]
 G --> H[Provider request]
 B --> X[Typed rejection]
 C --> X
 D --> X
 G --> X
```
Structural checks: schema version, sizes, unique IDs, valid endpoints, elements, isotope encoding, finite values, complete mapping, stereo references. Chemical perception: valence, hydrogen assignment, aromaticity, radicals, disconnected components under named provider rules. Capability checks: method-specific supported elements, isotopes, charges, geometry, stereo, parameter coverage. Distinguish MALFORMED_INPUT, INVALID_STRUCTURE, UNSUPPORTED_CHEMISTRY, AMBIGUOUS_STATE, MISSING_GEOMETRY, UNIT_MISMATCH, RESOURCE_LIMIT, LOSS_REQUIRES_APPROVAL, INTEGRITY_ERROR. Diagnostics carry stable code, severity, field path, atom/bond IDs, source offset where available. Do not conflate parser acceptance with scientific qualification. No iterative numerical convergence for graph validation; bounded parsing and perception must terminate or fail explicitly.

## 8. Canonical serialization and hashing
Use one versioned Rust encoder for scientific hash payload. Prefer existing verified canonical encoding; otherwise define explicit JSON profile: UTF-8, fixed field order, atom/bond arrays sorted by stable ID, bond endpoints normalized with stereo constraints transformed consistently, geometry rows sorted by atom ID with coordinates reordered together, no unordered map iteration, no NaN/Inf, normalize negative zero, shortest roundtrip finite f64 using pinned serializer. IDs encoded as canonical decimal strings; optional fields have one defined null/absence policy. Hash SHA-256 over domain tag + schema version + canonical payload with unambiguous framing. Do not claim RFC 8785 compliance without tests. Do not include revision UUID, timestamp, title, source path, camera or display rounding in scientific content hash. Raw source hash and provenance record hash separate. Preserve schema version and original bytes; migration creates new revision/hash and lineage. Hashes establish integrity, not authentication. Same graph with different stable IDs may have different content hash; conservative cache misses are acceptable. Never reuse a result merely because formula, canonical SMILES or approximate coordinates match.

```text
normalize(snapshot):
  validate(snapshot)
  sort atoms and bonds by ID; normalize bond orientation + stereo
  reorder coordinates with IDs; normalize -0.0
  encode fixed schema using pinned encoder
  return SHA256(domain || framed_version || framed_payload)
cache_key = hash(operation_version, input_hashes, method, parameters,
                 provider_build, relevant_environment, seed, numerical_policy)
```
Golden byte fixtures must be checked across supported Rust builds and CLI/Tauri; JS never recomputes scientific hashes. Canonical chemical identifiers (SMILES/InChI) are optional derived annotations with algorithm/version; not universal identity or cache keys.

## 9. Editing, revisions and persistence
MVP imports and views; full drawing is 0.2. Prepare only the minimal mutation boundary required by actual use. Scientific changes produce immutable revisions, validate before publish, record parent and changed fields. UI selection/camera does not create scientific revisions. Undo/redo later moves document head among retained revisions or creates explicit edit revision; never mutates history. Topology edits invalidate dependent current geometries/results unless an explicit validated mapping and new geometry revision is produced. Coordinate-only edit retains topology identity and invalidates geometry-dependent results, not graph-only descriptors. Historical results remain valid for original inputs. Use existing SQLite revision/artifact store; atomic publication and recovery as SDM-09. Avoid storing a second mutable graph in database and GUI.

```mermaid
sequenceDiagram
 participant UI
 participant S as Rust service
 participant P as Parser adapter
 participant DB as Project store
 UI->>S: import bytes + format
 S->>P: bounded parse
 P-->>S: graph + mapping + diagnostics
 S->>S: validate and canonicalize
 S->>DB: publish raw source and revision atomically
 DB-->>S: immutable revision ref
 S-->>UI: revision ref + render projection
 UI->>S: request descriptors for exact revision
 S->>S: capability check and normalized request
```

## 10. Provider and renderer adapters
Provider mapping returns dense index-to-AtomId and inverse map, normalized input, method-specific diagnostics and explicit loss report. No reliance on provider preserving atom order. If provider reorders, use verified mapping; if ambiguous, block identity-dependent outputs. For generated explicit H atoms, allocate IDs in a derived topology revision with parent mapping, never append coordinates to old topology silently. Force-field gradients and QM matrices carry atom/basis ordering metadata; map forces back only after shape and identity checks. Never compare energies across different force-field conventions as equivalent.
Renderer projection: contiguous f32 xyz, u32 bond endpoints, element/color/radius arrays, stable pick map; no per-atom IPC calls. Validate f32 conversion and local origin. React receives revision token and buffer metadata; stale async response discarded by revision token. Start with batched JSON IPC if measured sufficient, consider binary transport only after profiling. Geometry update may reuse topology buffers. Rendering LOD must not change scientific data. 2D/3D selection shares stable IDs.

## 11. Import/export policy
SMILES required; other formats conditional C02. Preserve raw bytes, parser version, source record, source units, mapping and diagnostics. SDF/MOL can encode charges/isotopes/stereo but exporter capability varies; XYZ coordinates/elements do not establish bonds; PDB may lack bond order and complete connectivity. Never infer bonds without an explicit qualified operation and provenance. Distinguish unsupported feature from representational loss. Lossy export requires explicit warning and preserves original revision. Test semantic roundtrip rather than literal text equality; no claim of native exporter availability until audited. Reject unknown schema or open read-only only if implemented safely. Bound input bytes, atom/bond counts, nesting, records and decompression before allocation; proposed initial limits 16 MiB per SMILES/structure import, 100k atoms and 400k bonds for structural ingestion, separate lower method limits. Calibrate with measured memory; these are admission caps, not promised supported sizes.

## 12. Complexity and performance
Use dense Vec storage for atoms/bonds/coordinates; ID-to-index map built once per snapshot. Adjacency lists or CSR derived lazily if consumers need them. Structural validation O(N+B) expected with hash maps, canonical sorting O(N log N+B log B), traversal O(N+B), geometry mapping O(N). Avoid O(N²) adjacency matrices and all-pairs bond inference. Use checked allocation and index conversion; u32 renderer index only after bounds checks. Scientific f64, graphics f32. Share immutable snapshots via Arc only where concurrency benefits; no pervasive locks or unnecessary copies. Batch descriptor calls; parallelize independent molecules after measuring, avoid nested thread oversubscription. No SIMD/GPU chemistry or custom allocator before profiling. Benchmark 100/1k/5k/10k synthetic atoms with known bonds (rendering/contract only), plus real qualified chemistry fixtures. Record parse/validation/hash/projection/IPC time p50/p95, peak RSS, bytes per atom, cold/warm, hardware/OS/build. Proposed initial target on declared 8 GB Windows x64 baseline: validation+projection of 10k synthetic atoms <=100 ms p95 excluding parsing/IPC; calibrate before acceptance. No claim of Avogadro parity.

## 13. Verification matrix
| ID | Test | Expected evidence |
|---|---|---|
| MDM-T01 | Water, methane, ethanol; attached vs explicit H | Correct atom inventory, formula, charge; no double counting |
| MDM-T02 | Isotopic methane, ammonium, zwitterion, disconnected salt | Preserve isotope/charge/components; unsupported method blocked |
| MDM-T03 | Lactic acid enantiomers, E/Z alkene, unspecified stereo | Preserve constraints; distinguish enantiomers; no invented stereo |
| MDM-T04 | Aromatic benzene and Kekule input | Preserve policy; compare only qualified equivalence |
| MDM-T05 | Duplicate IDs, dangling bond, self-bond, invalid Z | Typed rejection before provider |
| MDM-T06 | NaN/Inf, missing/duplicate coordinate mapping, wrong units | Typed rejection; no partial successful geometry |
| MDM-T07 | Atom and bond storage permutation with correct stereo transform | Same canonical bytes/hash for same IDs and content |
| MDM-T08 | Geometry row permutation, unit conversion, signed zero | Mapping preserved; exact hash only for identical normalized values |
| MDM-T09 | Electron count and multiplicity incompatible | Block method before execution |
| MDM-T10 | CLI/Tauri identical normalized request | Same hash and typed provider request |
| MDM-T11 | Save/reopen, corruption, unknown schema | Exact integrity or explicit rejection |
| MDM-T12 | Topology/geometry edit and camera change | Correct dependency invalidation; history preserved |
| MDM-T13 | Provider reorder and generated H | Verified mapping or blocked output; derived topology |
| MDM-T14 | Format loss, malformed/truncated/oversized input | Explicit diagnostics, bounded resource use |
| MDM-T15 | Random bounded graphs and parser fuzz inputs | No panic, hang or unchecked allocation; invalid inputs rejected |
| MDM-T16 | 100–10k synthetic atom scaling | Measured timing/RSS; no chemistry qualification claim |
| MDM-T17 | H1/H2 descriptor and H3 RHF adapter impact | Existing evidence reused only when exact applicability holds; changed contracts tested |
| MDM-T18 | Stale async render response and atom picking | Correct revision and stable atom ID |

Use deterministic unit tests, bounded property tests (proptest only if justified), independent RDKit reference for supported graph semantics, analytical atom/electron counts, and existing Reference Harness. No new tolerance for exact graph fields. Coordinate conversion tolerances derive from numerical representation and source precision; no arbitrary global epsilon. Preserve historical golden artifacts, do not auto-update on mismatch. Run impacted tests and mandatory release suite; record commit, fixture hash, engine build, environment and result. H2/H3 reported evidence does not automatically qualify new adapters.

## 14. Implementation order and acceptance
1. Audit actual domain types, comp-chem graph/API, parser, existing hashes and harness; map gaps to ARC-02/03. Resolve license and pin. Do not duplicate existing structures.
2. Implement stable ID/mapping and minimal graph validation; MDM-T01–05.
3. Implement geometry and state validation as needed by current consumers; T06–09.
4. Implement canonical encoding/hash and golden bytes; T07–10.
5. Integrate persistence and provider mapping through existing services; T11–14, T17.
6. Implement render projection and benchmark; T16/T18. Add bounded robustness tests T15.
7. Record exact scope in trace matrix and D01 evidence; do not close full ARC-02/03 if System, full Conformer or future contracts remain incomplete.

Definition of done for D01 slice: actual Rust implementation, CLI/Tauri parity, valid graph and geometry mapping, explicit unsupported states, deterministic hash, qualified provider integration, passing applicable tests and measured baseline. No requirement is accepted solely by this specification. Full editor, periodic systems, query chemistry, general electronic states, advanced stereochemistry, trajectory and force-field optimization are not required here. C03 remains proposed. Current GitHub HEAD, APIs, licenses and performance have not been re-audited in this document.
