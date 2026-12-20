# Descriptor reference harness

From the repository root, build the pinned comp-chem probe and create an isolated RDKit environment. The probe uses the existing Rust parser and descriptors. The example uses PowerShell and Python 3.12.

```powershell
cargo build --locked --manifest-path verification/native/Cargo.toml
$rdkitEnv = Join-Path ([IO.Path]::GetTempPath()) 'moleculelab-rdkit-2026.9.1'
uv venv --python 3.12 $rdkitEnv
uv pip sync --python "$rdkitEnv/Scripts/python.exe" verification/requirements-reference.txt
& "$rdkitEnv/Scripts/python.exe" verification/harness.py engines
python verification/harness.py list
& "$rdkitEnv/Scripts/python.exe" verification/harness.py run --case DESC-001 --mode live
python verification/harness.py run --mode golden
python verification/harness.py run --mode golden --affected
python verification/harness.py report
python -m unittest discover -s verification -v
```

On Linux or macOS use the virtual environment's `bin/python`. A missing runtime in live mode produces `BLOCKED` evidence and a nonzero exit. Golden mode uses the standard library and the native probe. Builds use the probe's separate lockfile and target cache. Treat comp-chem's manifest license declaration as part of the existing internal reuse audit before redistributing a binary.

## Scientific contract

- MW is average molecular weight in Da. It includes graph bonds to explicit H and bracket or valence H. It uses neutral elemental weights for charged species.
- HBD is the number of H bonded to N/O. HBA is the number of N/O atoms. These are the original Lipinski counts, so an amide N or protonated N contributes to HBA. The reference functions are RDKit `Descriptors.MolWt`, `CalcNumLipinskiHBD` and `CalcNumLipinskiHBA`.
- Identity uses input atom order, atomic number, formal charge, aromaticity, graph-external H and sorted bonds. Bond orders 1, 2, 3 and 4 encode single, double, triple and aromatic. There are no coordinates. Each engine must independently match the declared elemental composition and charge, and its MW must agree with the CIAAW weighted sum within the propagated absolute bounds.
- Applicability is limited to the curated cases. Isotope-specific masses, stereo equivalence, radicals, mixtures, atom maps and general valence handling remain outside qualification. A passing rejection case means both engines produced its stated rejection without descriptor values.

Source links and per-method tolerances are in [cases.json](cases.json). The engine registry records candidates and their qualification status in [engines.json](engines.json).

## Phase II descriptor coverage

The Phase II fixtures in [cases-chemistry.json](cases-chemistry.json) are candidate Alpha screening inputs. The release dataset was specified in the scenario documentation and had no checked-in manifest when Phase II began. Ordinary molecular records cite the NIST structure. Acetate and zwitterionic glycine encode deliberate protonation states of the cited parents. The S and R lactic-acid stereocenters are distinguished by tetrahedral parity in sorted graph-neighbor order, with graph-external H last.

| Observable | Native and reference algorithms | Comparison |
| --- | --- | --- |
| Average MW | comp-chem `MolWt`, RDKit `Descriptors.MolWt`, CIAAW elemental sums | 0.01 Da absolute for table rounding, plus separate composition-derived CIAAW bounds |
| Classic Lipinski HBD and HBA | H on N/O and N/O count, RDKit `CalcNumLipinskiHBD` and `CalcNumLipinskiHBA` | Exact counts for the as-written species |
| Formal charge and heavy atoms | Sum graph formal charges and count non-H nodes, RDKit `GetFormalCharge` and `GetNumHeavyAtoms` | Exact, with independent case charge and composition |
| TPSA | Ertl N/O fragments, RDKit `CalcTPSA(includeSandP=False)` | 1e-8 Å² absolute for accumulation of tabulated contributions |
| Crippen logP | Wildman–Crippen fragment table, RDKit `MolLogP` | 1e-9 dimensionless absolute for accumulation of tabulated contributions |
| Graph cycle rank | comp-chem `NumRings`, RDKit graph edges minus vertices plus one for connected cases | Exact, independent of ring basis or symmetry |

RDKit 2026.9.1 was used for each numerical comparison. Stereochemistry coverage is limited to the supplied tetrahedral SMILES pair. Exact isotope masses remain outside the probe contract. Native rotatable bonds use a distinct terminal, ring and amide exclusion predicate, so the milestone does not claim equivalence to an RDKit strictness mode. For charged forms the fragment logP is a calculated value of the specified graph and cannot establish pH-dependent distribution or solubility.

## Golden Master updates

```powershell
& "$rdkitEnv/Scripts/python.exe" verification/harness.py golden update --case DESC-001 --reason "Documented requalification reason"
```

An update requires passing live comparison, invariant checks and a reason. It writes the reference object by digest before atomically switching the case pointer. Prior objects remain available. Golden mode validates the object digest, fixture, method parameters, reference adapter, package lock and recorded environment. `--affected` reuses passing evidence if the case, Golden Master, native executable and environment, and harness match. Reused cases are shown as `NOT_RUN` with the evidence digest. Preserve evidence in `verification/runs/` or use the global `--evidence-dir` option. A failed case leaves its Golden Master pointer intact.

`--case` also accepts a comma-separated list such as `DESC-008,DESC-009` to qualify new inputs without executing Phase I RDKit references.

## Conformer verification

Build the pinned `conformer-probe` binary and explicitly run the small CPU suite in the same isolated RDKit environment.

```powershell
cargo build --locked --manifest-path verification/native/Cargo.toml --bin conformer-probe
& "$rdkitEnv/Scripts/python.exe" verification/conformers.py --evidence verification/runs/conformers.json
```

The suite checks within-engine repeatability, atom order and connectivity, finite coordinates, gross bonded and nonbonded distance bounds, tetrahedral and double-bond geometry and a flexible torsion diversity floor. Engines use different generation methods and are evaluated through those invariants.

## Molecular formats

Run `python verification/formats.py run --mode golden` for ordinary regressions. To qualify live, invoke the same script in the isolated RDKit environment with `run --mode live`. A deliberate update uses `golden update --case FMT-001 --reason "Documented requalification reason"`.

The [format manifest](format-fixtures/cases.json) specifies the fields checked and their expected losses. SMILES uses a semantic round-trip. MOL, SDF, XYZ, MOL2 and PDB use native file reads. XYZ does not encode graph connectivity. Atom mapping and SDF tetrahedral preservation remain unsupported in the scoped native path.

## Restricted Hartree–Fock

[The RHF registry](cases-rhf.json) fixes H₂ and HeH⁺ geometries in bohr, total charge, multiplicity, electron count, electronic state, the spherical H/He STO-3G basis revision, float64 precision and numerical settings. PySCF receives `spin = multiplicity − 1 = 0`. The adapter verifies normalized GTOs and hashes the wheel's bundled table and parsed contractions. The native basis is pinned by the comp-chem source revision and the probe executable. AO ordering follows input nuclei with one normalized 1s contraction per atom. ERIs use chemist order `(ij|kl)` with `l` the fastest index. Coefficients use AO rows and MO columns. Density is spin-summed with closed-shell occupancy two.

```powershell
cargo build --locked --manifest-path verification/native/Cargo.toml --bin rhf-probe
python -S verification/quantum.py run --mode golden
$pyscfEnv = Join-Path ([IO.Path]::GetTempPath()) 'moleculelab-pyscf-2.15.0'
uv venv --python 3.12 $pyscfEnv
uv pip sync --only-binary :all: --python "$pyscfEnv/Scripts/python.exe" verification/requirements-pyscf.txt
& "$pyscfEnv/Scripts/python.exe" verification/quantum.py engines
& "$pyscfEnv/Scripts/python.exe" verification/quantum.py run --mode live
& "$pyscfEnv/Scripts/python.exe" verification/quantum.py golden update --case RHF-001 --reason "Documented requalification reason"
```

The independent reference is PySCF 2.15.0 on one CPU thread. Both solvers use a 1e-10 Eh energy convergence threshold. The native solver also applies a density-change criterion. PySCF uses a 1e-10 Eh orbital-gradient threshold, a core-Hamiltonian guess and DIIS. Differences in iterative trajectories and orbital phase do not affect acceptance. The total and electronic energy limits are 1e-6 Eh. Analytical nuclear repulsion uses a 1e-12 Eh limit. Separate integral, density, Fock and eigenvalue tolerances in [quantum.py](quantum.py) account for independent integral evaluation, basis table precision and iterative stopping. Relative tolerance is an additional 1e-8 for the applicable matrix, tensor and orbital comparisons. The invariants check AO normalization, overlap positive definiteness, energy decomposition, electron count, the eigenpair residual and H₂ rigid-transform equivalence.

The default CI job uses only Golden replay and unit tests. The same workflow defines explicit `rdkit` and `pyscf` manual live choices and uploads machine-readable evidence. H₂O, other shells, open-shell, geometry optimization and correlation methods are outside this qualification.
