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
