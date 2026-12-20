"""Verify molecular format semantics using live RDKit or qualified Golden Masters."""

import argparse
import io
from itertools import product
import json
import math
from pathlib import Path
import re
import subprocess
import sys
from time import perf_counter

import harness
import reference

FIXTURES = harness.HERE / "format-fixtures"
SCHEMA = "moleculelab.formats.v1"
GOLDEN_SCHEMA = "moleculelab.format-golden.v1"
EVIDENCE_SCHEMA = "moleculelab.format-verification.v1"
FIELDS = {"formal_charge", "isotope", "hydrogens", "bonds", "connectivity", "tetrahedral"}
PARSER_OPTIONS = {
    "smiles": {"sanitize": True, "removeHs": False, "allowCXSMILES": False, "parseName": False},
    "mol": {"sanitize": True, "removeHs": False, "strictParsing": True},
    "sdf": {"sanitize": True, "removeHs": False, "strictParsing": True},
    "xyz": {},
    "mol2": {"sanitize": True, "removeHs": False, "cleanupSubstructures": False},
    "pdb": {"sanitize": True, "removeHs": False, "proximityBonding": False},
}


def load_cases():
    manifest = harness.read_json(FIXTURES / "cases.json")
    if manifest["schema"] != "moleculelab.format-cases.v1":
        raise harness.VerificationError("Invalid format case registry")
    defaults = {k: v for k, v in manifest.items() if k not in ("schema", "cases")}
    cases = {}
    for row in manifest["cases"]:
        case = defaults | row
        name = case["fixture"]
        if (not re.fullmatch(r"FMT-[0-9]{3}", case["id"]) or case["id"] in cases
                or case["format"] not in PARSER_OPTIONS or Path(name).name != name
                or not set(case.get("fields", ())) <= FIELDS):
            raise harness.VerificationError("Invalid format fixture or duplicate case")
        decimals = case.get("coordinate_decimals")
        case["coordinate_tolerance_angstrom"] = None if decimals is None else 0.5 * 10 ** -decimals
        if decimals is not None:
            case["coordinate_tolerance_basis"] = "Half the last coordinate decimal place in this input"
        case["parameters"] = PARSER_OPTIONS[case["format"]]
        case["input_sha256"] = harness.digest((FIXTURES / name).read_text(encoding="utf-8"))
        cases[case["id"]] = case
    return cases


def odd_permutation(order):
    return sum(left > right for index, left in enumerate(order) for right in order[index + 1:]) % 2


def flip(parity, odd):
    return {"CW": "CCW", "CCW": "CW"}[parity] if odd else parity


def rdkit_graph(molecule, include_hydrogens):
    from rdkit import Chem

    order = {
        Chem.BondType.SINGLE: 1, Chem.BondType.DOUBLE: 2,
        Chem.BondType.TRIPLE: 3, Chem.BondType.AROMATIC: 4,
    }
    tags = {Chem.ChiralType.CHI_TETRAHEDRAL_CW: "CW", Chem.ChiralType.CHI_TETRAHEDRAL_CCW: "CCW"}
    bonds = [
        [*sorted((bond.GetBeginAtomIdx(), bond.GetEndAtomIdx())), order[bond.GetBondType()]]
        for bond in molecule.GetBonds()
    ]
    atoms = list(molecule.GetAtoms())
    tetrahedral = {}
    for atom in atoms:
        if atom.GetChiralTag() in tags:
            neighbors = [neighbor.GetIdx() for neighbor in atom.GetNeighbors()]
            tetrahedral[str(atom.GetIdx())] = flip(tags[atom.GetChiralTag()], odd_permutation(neighbors))
    coordinates = molecule.GetConformer().GetPositions().tolist() if molecule.GetNumConformers() else None
    return {
        "atoms": [{
            "element": atom.GetAtomicNum(), "formal_charge": atom.GetFormalCharge(),
            "isotope": atom.GetIsotope(),
            "hydrogens": atom.GetTotalNumHs() if include_hydrogens else None,
        } for atom in atoms],
        "bonds": sorted(bonds), "tetrahedral": tetrahedral,
        "atom_maps": [atom.GetAtomMapNum() for atom in atoms],
        "coordinates": coordinates, "coordinate_unit": "angstrom" if coordinates is not None else None,
    }


def read_rdkit(case, content):
    from rdkit import Chem, rdBase

    format_name = case["format"]
    params = case["parameters"]
    with rdBase.BlockLogs():
        if format_name == "smiles":
            options = Chem.SmilesParserParams()
            for key, value in params.items():
                setattr(options, key, value)
            molecule = Chem.MolFromSmiles(content.strip(), options)
        elif format_name == "sdf":
            molecules = list(Chem.ForwardSDMolSupplier(io.BytesIO(content.encode()), **params))
            molecule = molecules[0] if len(molecules) == 1 else None
        else:
            reader = {
                "mol": Chem.MolFromMolBlock, "mol2": Chem.MolFromMol2Block,
                "xyz": Chem.MolFromXYZBlock, "pdb": Chem.MolFromPDBBlock,
            }[format_name]
            molecule = reader(content, **params)
    if molecule is None or not molecule.GetNumAtoms():
        raise harness.VerificationError(f"RDKit could not read one nonempty {format_name} record")
    return rdkit_graph(molecule, include_hydrogens="hydrogens" in case["fields"])


def compare_graph(case, expected, actual):
    fields = {"element", *case["fields"]}
    atom_fields = fields & {"element", "formal_charge", "isotope", "hydrogens"}
    expected_atoms, actual_atoms = expected["atoms"], actual["atoms"]
    size = len(expected_atoms)
    if size == 0 or size != len(actual_atoms):
        return {"status": "FAIL", "failure": "ATOM_COUNT_DISAGREEMENT"}

    choices = [
        [index for index, other in enumerate(actual_atoms)
         if (case["format"] == "smiles" or index == source)
         and all(atom[key] == other[key] for key in atom_fields)]
        for source, atom in enumerate(expected_atoms)
    ]
    failure = "IDENTITY_DISAGREEMENT"
    for mapping in product(*choices):
        if len(set(mapping)) != size:
            continue
        if fields & {"bonds", "connectivity"}:
            reference_bonds = [
                [*sorted((mapping[left], mapping[right])), *([order] if "bonds" in fields else [])]
                for left, right, order in expected["bonds"]
            ]
            actual_bonds = [bond if "bonds" in fields else bond[:2] for bond in actual["bonds"]]
            if sorted(reference_bonds) != sorted(actual_bonds):
                failure = "CONNECTIVITY_OR_BOND_ORDER_DISAGREEMENT"
                continue
        if "tetrahedral" in fields:
            tetrahedral = {}
            for index, parity in expected["tetrahedral"].items():
                center = int(index)
                neighbors = sorted(right if left == center else left
                                   for left, right, _ in expected["bonds"] if center in (left, right))
                tetrahedral[str(mapping[center])] = flip(
                    parity, odd_permutation([mapping[neighbor] for neighbor in neighbors])
                )
            if tetrahedral != actual["tetrahedral"]:
                failure = "STEREOCHEMISTRY_DISAGREEMENT"
                continue
        break
    else:
        return {"status": "FAIL", "failure": failure}

    result = {"status": "PASS", "atom_mapping": list(mapping)}
    tolerance = case["coordinate_tolerance_angstrom"]
    if tolerance is None:
        if actual["coordinates"] is not None or actual["coordinate_unit"] is not None:
            return result | {"status": "FAIL", "failure": "UNEXPECTED_COORDINATES"}
        return result
    if actual["coordinate_unit"] != "angstrom" or expected["coordinate_unit"] != "angstrom":
        return result | {"status": "FAIL", "failure": "COORDINATE_UNITS_DISAGREEMENT"}
    if not all(isinstance(coords, list) and len(coords) == size and all(
            isinstance(point, list) and len(point) == 3 and all(
                type(value) in (int, float) and math.isfinite(value) for value in point
            ) for point in coords) for coords in (expected["coordinates"], actual["coordinates"])):
        return result | {"status": "FAIL", "failure": "INVALID_COORDINATES"}
    maximum = max(abs(reference_value - actual_value)
                  for index, point in enumerate(expected["coordinates"])
                  for reference_value, actual_value in zip(point, actual["coordinates"][mapping[index]]))
    result["max_coordinate_difference_angstrom"] = maximum
    if maximum > tolerance:
        result.update(status="FAIL", failure="COORDINATE_PRECISION_DISAGREEMENT")
    return result


def compare(case, expected, actual, live):
    if actual.get("schema") != SCHEMA:
        return {"status": "FAIL", "failure": "CONTRACT_INCOMPATIBILITY"}
    if actual["status"] != "OK":
        return {"status": "FAIL", "failure": "UNEXPECTED_NATIVE_STATUS"}

    checks = {"native_import": compare_graph(case, expected, actual["graph"])}
    for field in case.get("expected_losses", ()):
        reference_value, native_value = expected[field], actual["graph"][field]
        observed = (reference_value == case["expected_reference_maps"] and native_value is None
                    if field == "atom_maps" else bool(reference_value) and not native_value)
        checks[f"documented_loss_{field}"] = {
            "status": "PASS" if observed else "FAIL", "rdkit": reference_value, "native": native_value,
        }
    if case["format"] == "smiles":
        checks["native_roundtrip"] = compare_graph(case, expected, actual["roundtrip"])
        if live:
            try:
                exported = read_rdkit(case, actual["serialized"])
                checks["rdkit_reads_native_output"] = compare_graph(case, expected, exported)
                if "atom_maps" in case.get("expected_losses", ()):
                    checks["rdkit_reads_exported_atom_maps"] = {
                        "status": "FAIL" if any(exported["atom_maps"]) else "PASS",
                        "atom_maps": exported["atom_maps"],
                    }
            except (ValueError, harness.VerificationError) as exc:
                checks["rdkit_reads_native_output"] = {"status": "FAIL", "diagnostic": str(exc)}
    return {"status": "PASS" if all(check["status"] == "PASS" for check in checks.values()) else "FAIL",
            "checks": checks}


def applicability(case):
    return {
        "case_sha256": harness.digest(case),
        "input_sha256": case["input_sha256"],
        "reference_adapter_sha256": harness.file_digest(Path(__file__)),
        "reference_lock_sha256": harness.file_digest(reference.LOCK),
    }


def rdkit_identity():
    identity = harness.reference_identity()
    from rdkit.Chem import rdchem, rdmolfiles

    environment = identity["environment"] | {
        "file_parser_binary_sha256": harness.file_digest(Path(rdmolfiles.__file__)),
        "molecular_graph_binary_sha256": harness.file_digest(Path(rdchem.__file__)),
    }
    return identity | {"environment": environment, "environment_sha256": harness.digest(environment)}


def execute(args, cases):
    update = args.action == "golden"
    mode = "qualify" if update else args.mode
    live = mode != "golden"
    reason = args.reason.strip() if update else None
    if update and not reason:
        raise harness.VerificationError("A nonempty Golden Master update reason is required")
    ref, native, setup_error = None, None, None
    try:
        native = harness.native_identity(args.native)
        ref = rdkit_identity() if live else None
    except (harness.NativeUnavailable, reference.ReferenceUnavailable) as exc:
        setup_error = ("BLOCKED", str(exc))
    except (harness.VerificationError, OSError, ValueError, subprocess.SubprocessError) as exc:
        setup_error = ("FAIL", str(exc))
    checkout = harness.git_state()
    outcomes = []
    for case in cases:
        started = perf_counter()
        evidence = {
            "schema": EVIDENCE_SCHEMA, "mode": mode, "case": case, "applicability": applicability(case),
            "checkout": checkout, "native": native, "reference": ref,
        }
        stage = "ENVIRONMENT_UNAVAILABLE"
        try:
            if setup_error:
                evidence["status"], evidence["diagnostic"] = setup_error
                evidence["failure"] = stage if evidence["status"] == "BLOCKED" else "CONTRACT_INCOMPATIBILITY"
            else:
                fixture = FIXTURES / case["fixture"]
                began = perf_counter()
                if live:
                    stage = "REFERENCE_EXECUTION_FAILURE"
                    expected = read_rdkit(case, fixture.read_text(encoding="utf-8"))
                    harness.canonical(expected)
                else:
                    stage = "GOLDEN_ARTIFACT_UNAVAILABLE_OR_INVALID"
                    artifact = harness.load_golden_artifact(
                        harness.GOLDEN, case["id"], GOLDEN_SCHEMA, evidence["applicability"], case["reference"]
                    )
                    evidence.update(reference=artifact["reference"], golden_sha256=artifact["artifact_sha256"])
                    expected = artifact["expected"]
                evidence["reference_seconds" if live else "golden_load_seconds"] = round(perf_counter() - began, 6)
                evidence["expected"] = expected
                stage = "IMPLEMENTATION_EXECUTION_FAILURE"
                began = perf_counter()
                actual = harness.native_probe(args.native, "--format", case["format"], str(fixture))
                evidence.update(actual=actual, native_seconds=round(perf_counter() - began, 6))
                stage = "CONTRACT_INCOMPATIBILITY"
                evidence.update(compare(case, expected, actual, live))
                if update and evidence["status"] == "PASS":
                    stage = "GOLDEN_WRITE_FAILURE"
                    evidence["golden_sha256"] = harness.write_golden_artifact(
                        harness.GOLDEN, case["id"], GOLDEN_SCHEMA, evidence["applicability"], expected, ref, reason
                    )
        except (ValueError, KeyError, OSError, TypeError, RuntimeError, harness.VerificationError,
                subprocess.SubprocessError) as exc:
            evidence.update(status="FAIL", failure=stage, diagnostic=str(exc))
        evidence["total_seconds"] = round(perf_counter() - started, 6)
        sha = harness.digest(evidence)
        harness.atomic_write(args.evidence_dir / f"{sha}.json", evidence)
        outcomes.append({"case": case["id"], "status": evidence["status"], "evidence": sha}
                        | {key: evidence[key] for key in ("failure", "diagnostic") if key in evidence})
    print(json.dumps(outcomes, indent=2))
    return int(any(row["status"] != "PASS" for row in outcomes))


def main():
    cases = load_cases()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", type=lambda value: Path(value).resolve(), default=harness.NATIVE)
    parser.add_argument("--evidence-dir", type=Path, default=harness.HERE / "runs" / "formats")
    actions = parser.add_subparsers(dest="action", required=True)
    run = actions.add_parser("run")
    run.add_argument("--mode", choices=("live", "golden"), required=True)
    run.add_argument("--case", choices=("all", *cases), default="all")
    golden = actions.add_parser("golden")
    update = golden.add_subparsers(dest="update", required=True).add_parser("update")
    update.add_argument("--case", choices=("all", *cases), required=True)
    update.add_argument("--reason", required=True)
    args = parser.parse_args()
    selected = cases.values() if args.case == "all" else [cases[args.case]]
    try:
        return execute(args, selected)
    except harness.VerificationError as exc:
        print(str(exc), file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
