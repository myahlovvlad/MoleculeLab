"""RDKit adapter. Import the optional engine only in live mode."""

import hashlib
import importlib.metadata
import platform
from pathlib import Path

LOCK = Path(__file__).with_name("requirements-reference.txt")
VERSION = "2026.9.1"
SCHEMA = "moleculelab.descriptors.v1"
UNITS = {"MW": "Da", "HBD": "count", "HBA": "count"}


class ReferenceUnavailable(Exception):
    pass


def discover():
    try:
        from rdkit import rdBase
        from rdkit.Chem import Descriptors, rdMolDescriptors
    except (ImportError, OSError) as exc:
        raise ReferenceUnavailable(f"RDKit could not be loaded: {exc}") from exc

    versions = {}
    try:
        for pin in LOCK.read_text(encoding="utf-8").splitlines():
            if not pin or pin.startswith("#"):
                continue
            package, expected = pin.split("==")
            installed = importlib.metadata.version(package)
            if installed != expected:
                raise ReferenceUnavailable(f"Expected {package} {expected}, found {installed}")
            versions[package] = installed
    except importlib.metadata.PackageNotFoundError as exc:
        raise ReferenceUnavailable(f"RDKit environment package missing: {exc}") from exc
    if tuple(int(part) for part in rdBase.rdkitVersion.split(".")) != tuple(map(int, VERSION.split("."))):
        raise ReferenceUnavailable(f"Unexpected RDKit runtime {rdBase.rdkitVersion}")
    required = [Descriptors.MolWt, rdMolDescriptors.CalcNumLipinskiHBD, rdMolDescriptors.CalcNumLipinskiHBA]
    if not all(callable(operation) for operation in required):
        raise ReferenceUnavailable("RDKit descriptor capabilities are unavailable")
    return {
        "id": "rdkit",
        "version": versions["rdkit"],
        "environment": {
            "packages": versions,
            "runtime_version": rdBase.rdkitVersion,
            "runtime_build": rdBase.rdkitBuild,
            "python": platform.python_version(),
            "system": platform.system(),
            "system_release": platform.release(),
            "architecture": platform.machine(),
            "backend": "CPU",
            "lock_sha256": hashlib.sha256(LOCK.read_bytes()).hexdigest(),
            "rdbase_sha256": hashlib.sha256(Path(rdBase.__file__).read_bytes()).hexdigest(),
            "descriptor_binary_sha256": hashlib.sha256(Path(rdMolDescriptors.__file__).read_bytes()).hexdigest(),
        },
    }


def calculate(smiles):
    from rdkit import Chem, rdBase
    from rdkit.Chem import Descriptors, rdMolDescriptors

    params = Chem.SmilesParserParams()
    params.removeHs = False
    params.parseName = False
    params.allowCXSMILES = False
    params.sanitize = True
    with rdBase.BlockLogs():
        molecule = Chem.MolFromSmiles(smiles, params)
    if molecule is None or not molecule.GetNumAtoms():
        return {"schema": SCHEMA, "status": "INVALID_INPUT"}
    if (
        "." in smiles
        or ":" in smiles
        or any(
            atom.GetIsotope()
            or atom.GetChiralTag() != Chem.ChiralType.CHI_UNSPECIFIED
            or atom.GetAtomicNum() not in (1, 6, 7, 8)
            or atom.GetNumRadicalElectrons()
            for atom in molecule.GetAtoms()
        )
        or any(bond.GetStereo() != Chem.BondStereo.STEREONONE for bond in molecule.GetBonds())
    ):
        return {"schema": SCHEMA, "status": "UNSUPPORTED"}
    order = {kind: index for index, kind in enumerate(
        [Chem.BondType.SINGLE, Chem.BondType.DOUBLE, Chem.BondType.TRIPLE, Chem.BondType.AROMATIC], 1
    )}
    if any(bond.GetBondType() not in order for bond in molecule.GetBonds()):
        return {"schema": SCHEMA, "status": "UNSUPPORTED"}
    atoms = [
        [atom.GetAtomicNum(), atom.GetFormalCharge(), atom.GetIsAromatic(), atom.GetTotalNumHs()]
        for atom in molecule.GetAtoms()
    ]
    bonds = sorted(
        [min(bond.GetBeginAtomIdx(), bond.GetEndAtomIdx()),
         max(bond.GetBeginAtomIdx(), bond.GetEndAtomIdx()), order[bond.GetBondType()]]
        for bond in molecule.GetBonds()
    )
    return {
        "schema": SCHEMA,
        "status": "OK",
        "identity": {"atoms": atoms, "bonds": bonds},
        "values": {
            "MW": Descriptors.MolWt(molecule),
            "HBD": rdMolDescriptors.CalcNumLipinskiHBD(molecule),
            "HBA": rdMolDescriptors.CalcNumLipinskiHBA(molecule),
        },
        "units": UNITS,
    }
