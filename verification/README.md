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

## Golden Master updates

```powershell
& "$rdkitEnv/Scripts/python.exe" verification/harness.py golden update --case DESC-001 --reason "Documented requalification reason"
```

An update requires passing live comparison, invariant checks and a reason. It writes the reference object by digest before atomically switching the case pointer. Prior objects remain available. Golden mode validates the object digest, fixture, method parameters, reference adapter, package lock and recorded environment. `--affected` reuses passing evidence if the case, Golden Master, native executable and environment, and harness match. Reused cases are shown as `NOT_RUN` with the evidence digest. Preserve evidence in `verification/runs/` or use the global `--evidence-dir` option. A failed case leaves its Golden Master pointer intact.
