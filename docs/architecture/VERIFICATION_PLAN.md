# Verification and integration gates
Date: 2026-12-20. This is a proposed release gate and foundation verification inventory, not recorded success.

| Gate | Method | Acceptance / boundary |
|---|---|---|
| F0 static structure | manifest JSON/TOML parse, trace IDs, local source review, Git diff | no old files deleted; no credential, no unapproved dependencies; forward-compatible fields |
| F1 core unit | cargo test -p ml-core -p ml-cli | Hill formula exact, unknown atoms unsupported, stale plan and budget rejection, unavailable provider rejected, deterministic feasible selection and bounded reservations, typed DAG/cycle, PUG REST synthetic CID mismatch and malformed response, AI review non-executing |
| F2 wire integration | CLI plan/confirmed run + Tauri invoke | same typed request and result hash; browser without backend displays error; edits invalidate preview |
| F3 cross-platform | Actions core matrix on Windows/Linux/macOS; TypeScript build; Linux Tauri check | each job result associated with exact commit, no installer claim. Additional clean Windows/macOS Tauri build/launch and packaged tests before release |
| F4 scientific adapter | independently sourced fixture, pinned provider, units/convergence and negative cases | separate actual provider test and domain, no mock treated as scientific evidence; audit code/data/rights |
| F5 offline data | synthetic parser fixtures and authorized real API record fixtures separated | returned CID, fields, units, raw hash, invalid input, throttling, retry, missingness, license review |
| F6 AI/MCP | structured candidate proposal, unsupported operation reject, real client conformance (pinned version) | no side effect by proposal; scoped authorization and egress tests before tools exposed; source/citation correctness |
| F7 performance | real measured baseline and candidate on fixed fixture + hardware, numerical equivalence | actual measurements + limitations; no performance claim from language choice or heuristic |
| F8 release/pilot | packaged clean OS, 12–20 molecule Case001, transfer test, raw artifacts and reports | Alpha only after all applicable P0 acceptance; 95% weighted scenario portfolio not presently measured |

Foundation source tests included but **not marked passed unless actually executed**. CI workflow allows semver resolution because locks could not be created in this environment. Next gate: generate Cargo.lock/package-lock.json with verified dependencies, pin tools and lock CI; no public distribution until that is done. No existing comp-chem, q2sc or EnzymeKinetics historical tests re-run. Reuse verification evidence only if code/config/fixture/provider/environment unchanged. Compare affected dependency closure, not entire science benchmark corpus per UI edit.

## Initial descriptor reference checkpoint

Harness commit `36a9df2` qualified seven curated cases on Windows x64 against RDKit 2026.9.1 and comp-chem `a3ce63b`. Five cases compared MW, classic Lipinski HBD/HBA, input-ordered graphs, composition, charge and analytical MW bounds. Both providers rejected the invalid SMILES and the isotope case with their expected statuses. Golden replay passed all seven without RDKit installed. An unchanged run reused seven verified evidence records. The corresponding live run without RDKit returned `BLOCKED` and exit 1. The eight harness unit tests include a simulated interruption before publishing a Golden pointer.

The [commands and applicability limits](../../verification/README.md), [Golden Masters](../../verification/golden) and [Windows x64 evidence](../../verification/evidence/windows-x64) support the partial qualification of DES-01, NFR-01 and NFR-05 in the existing SRD matrix. G1 still requires integration into the MoleculeLab workflow and the full Alpha fixture set. The existing desktop check in PR #7 failed on the missing Tauri icon.

Measured on this workstation, the initial native build took 52.09 s and the incremental build took 2.52 s. The unit-test command took 0.51 s. Live, Golden and evidence-reuse CLI wall times were 1.79 s, 1.46 s and 0.67 s. The evidence includes per-case durations and batch setup time. Per-requirement token usage was unavailable.

## H2 qualification

PR #7 at `3cffdba` passed the reference harness and failed the Ubuntu Tauri check on its default icon. The Windows native check separately reproduced the missing ICO and passed after the required PNG and ICO were added. The Vite prerequisite also passed.

The [Phase II descriptor cases](../../verification/cases-chemistry.json) add 11 molecular structures, including a zwitterion and both tetrahedral lactic-acid enantiomers, plus an invalid-valence control. The seven Phase I references and their evidence were reused without live recalculation. All 19 cases replayed without RDKit. In live qualification of the additions the maximum absolute MW deviation was 1.42e-14 Da. TPSA, Crippen logP, and all discrete observables matched at the numerical precision recorded. Independent composition, charge, elemental mass bounds, heavy atom counts, cycle rank and expected tetrahedral checks passed wherever applicable.

The new descriptor qualification took 2.54 s wall time, including 0.013 s in the RDKit calculations and 0.287 s for native calls including process launch. All descriptor Golden regressions took 1.58 s in the final local replay. Descriptor Golden objects total 31,634 bytes. Raw [qualification](../../verification/evidence/h2/descriptors) and [replay](../../verification/evidence/h2/golden) evidence include per-case timings. These measurements compare verification paths and do not establish a computation speedup.

Native distance geometry and RDKit ETKDGv3 each generated 13 conformers across six fixtures and exactly repeated their respective results under a fixed seed. Identity, distance bounds, tetrahedral handedness, and alkene E/Z passed. The eight 1-butanol conformers showed torsion spreads of 122.11° native and 120.02° RDKit against a 60° floor. The [conformer evidence](../../verification/evidence/h2/conformers.json) supports partial EDT-04 qualification because the SRD calls for ten fixtures. Qualification is for gross geometry and within-engine reproducibility. The comparison does not assign cross-engine coordinates or energies as ground truth.

All seven [format cases](../../verification/format-fixtures/cases.json) passed live and offline replay for the declared capabilities. SMILES round-tripped a tetrahedral center, isotope and formal charge. MOL, SDF, XYZ, MOL2 and PDB verified input semantics and coordinates on pinned readers. All five file cases had zero coordinate component error in Å. Atom-map loss was observed in the SMILES and SDF paths, and the SDF case also exposed tetrahedral loss. The qualified SDF subset is therefore limited to the recorded topology, element, coordinate, isotope and charge fields. The pinned native interface does not expose corresponding file exporters. [Format evidence](../../verification/evidence/h2/formats)

## H3 qualification

PySCF 2.15.0 and native comp-chem `a3ce63b` passed H₂ and HeH⁺ plus the rotated and translated H₂ variant in spherical STO-3G. Total energies were −1.11671432506 and −2.84183649929 Eh in PySCF and differed by at most 1.66e-9 Eh from native results. The largest integral or core-matrix deviation was 1.33e-8 Eh in the nuclear-attraction matrix. H₂ rigid-transform quantities changed by at most 6.66e-16 in the units of each quantity. All 16 independent invariant checks passed for both engines in each of the three executions. An explicit one-cycle HeH⁺ limit returned `NON_CONVERGENCE` without scientific values in both engines.

Windows x64 qualification collected the exact engine builds, normalized basis table and parsed contraction hashes and single-threaded BLAS/OpenMP manifests. The first PySCF computation took 0.563 s and subsequent computations took 0.032–0.044 s. Native calls including process launch took 0.016–0.029 s. The qualification itself took 3.07 s in a fresh Python process, with a 106,717,184-byte peak working set for the Python process. Offline Golden replay took 0.77 s wall time. The two content-addressed reference objects total 12,162 bytes. These execution paths are measured separately from compilation.

The [qualification](../../verification/evidence/h3/qualification), [offline replay](../../verification/evidence/h3/golden), and [nonconvergence](../../verification/evidence/h3/nonconvergence.json) receipts cover the defined two-system RHF scope. The SRD's broader H₂O case remains open. Historical molecular evidence was retained independently of the RHF adapters.
