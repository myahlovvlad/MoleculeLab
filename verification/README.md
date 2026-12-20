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

The Phase II fixtures in [cases-chemistry.json](cases-chemistry.json) are candidate Alpha screening inputs. The release dataset was specified in the scenario documentation and had no checked-in manifest when Phase II began. Ordinary molecular records cite the NIST structure. Acetate and zwitterionic glycine encode deliberate protonation states of the cited parents. The S and R lactate stereocenters are distinguished by tetrahedral parity in sorted graph-neighbor order, with graph-external H last.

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
