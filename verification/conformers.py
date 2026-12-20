"""Qualify seeded native distance geometry against RDKit ETKDGv3 on curated fixtures."""

import argparse
from itertools import combinations
import math
from pathlib import Path
import subprocess

import harness
from harness import VerificationError
from reference import ReferenceUnavailable

SEED = 0xC0FFEE
NATIVE = harness.NATIVE.with_name("conformer-probe" + harness.NATIVE.suffix)
RDKIT_SETTINGS = {"seed": SEED, "threads": 1, "prune_rms_threshold_A": -1.0, "enforce_chirality": True}
CASES = {
    "CONF-001": {"smiles": "CCO"},
    "CONF-002": {"smiles": "C1CCCCC1"},
    "CONF-003": {"smiles": "CCCCO", "count": 8, "torsion": [0, 1, 2, 3]},
    "CONF-004": {"smiles": "N[C@H](C)O", "tetrahedral": [[1, "S"]]},
    "CONF-005": {"smiles": "F/C=C/F", "alkene": [[1, 2, "E"]]},
    "CONF-006": {"smiles": r"F/C=C\F", "alkene": [[1, 2, "Z"]]},
}
# Pyykko and Atsumi covalent radii (angstroms), single bonds and double-bond carbon.
RADII_SOURCES = ["https://doi.org/10.1002/chem.200800987", "https://doi.org/10.1002/chem.200901472"]
SINGLE_RADII = {1: 0.32, 6: 0.75, 7: 0.71, 8: 0.63, 9: 0.64}
DOUBLE_CARBON_RADIUS = 0.67
# Broad screens for distorted bonds and near-overlaps in unoptimized geometry.
BOND_LENGTH_TOLERANCE_A = 0.25
NONBONDED_MIN_RADIUS_FACTOR = 1.15
# A fixed, asymmetric heavy-atom path lets 1-butanol diversity be measured directly.
MIN_TORSION_SPREAD_DEG = 60.0


def measure_geometry(sample, expected):
    if sample["atoms"] != expected["atoms"] or sample["bonds"] != expected["bonds"]:
        raise VerificationError("molecular topology or atom ordering changed")
    coordinates = sample["coordinates"]
    if len(coordinates) != len(expected["atoms"]) or any(len(point) != 3 for point in coordinates):
        raise VerificationError("coordinate dimensions differ from the atom count × 3")
    if any(type(value) not in (int, float) or not math.isfinite(value)
           for point in coordinates for value in point):
        raise VerificationError("nonnumeric or nonfinite coordinates")

    bonds = {(a, b): order for a, b, order in expected["bonds"]}
    bonded, nonbonded = [], []
    for a, b in combinations(range(len(coordinates)), 2):
        distance = math.dist(coordinates[a], coordinates[b])
        elements = [expected["atoms"][atom][0] for atom in (a, b)]
        covalent_sum = sum(SINGLE_RADII[element] for element in elements)
        order = bonds.get((a, b))
        if order is None:
            nonbonded.append(distance)
            if distance < NONBONDED_MIN_RADIUS_FACTOR * covalent_sum:
                raise VerificationError(f"nonbonded clash for atoms {a}, {b} at {distance:.3f} Å")
        else:
            bonded.append(distance)
            if order == 2 and elements == [6, 6]:
                covalent_sum = 2 * DOUBLE_CARBON_RADIUS
            elif order != 1:
                raise VerificationError(f"no plausibility criterion for bond {a}, {b} with order {order}")
            if abs(distance - covalent_sum) > BOND_LENGTH_TOLERANCE_A:
                raise VerificationError(f"implausible bond length for atoms {a}, {b} at {distance:.3f} Å")
    return {"shortest_bond_A": min(bonded), "longest_bond_A": max(bonded),
            "shortest_nonbonded_A": min(nonbonded, default=None)}


def torsion_spread(angles):
    return max(abs(math.remainder(a - b, 360.0)) for a, b in combinations(angles, 2))


def rdkit_topology(molecule):
    return {
        "atoms": [[atom.GetAtomicNum(), atom.GetFormalCharge(), atom.GetIsotope()]
                  for atom in molecule.GetAtoms()],
        "bonds": sorted([min(bond.GetBeginAtomIdx(), bond.GetEndAtomIdx()),
                         max(bond.GetBeginAtomIdx(), bond.GetEndAtomIdx()), int(bond.GetBondType())]
                        for bond in molecule.GetBonds()),
    }


def rdkit_generate(template, count):
    from rdkit import Chem
    from rdkit.Chem import rdDistGeom

    molecule = Chem.Mol(template)
    params = rdDistGeom.ETKDGv3()
    params.randomSeed = RDKIT_SETTINGS["seed"]
    params.numThreads = RDKIT_SETTINGS["threads"]
    params.pruneRmsThresh = RDKIT_SETTINGS["prune_rms_threshold_A"]
    params.enforceChirality = RDKIT_SETTINGS["enforce_chirality"]
    ids = rdDistGeom.EmbedMultipleConfs(molecule, count, params)
    topology = rdkit_topology(molecule)
    return {"settings": RDKIT_SETTINGS, "samples": [
        topology | {"coordinates": molecule.GetConformer(i).GetPositions().tolist()} for i in ids
    ]}


def check_ensemble(first, repeat, template, case):
    from rdkit import Chem
    from rdkit.Chem import rdMolTransforms

    samples = first["samples"]
    if len(samples) != case["count"]:
        raise VerificationError(f"expected {case['count']} conformers, obtained {len(samples)}")
    expected_topology = rdkit_topology(template)
    alkene_labels = {Chem.BondStereo.STEREOE: "E", Chem.BondStereo.STEREOZ: "Z"}
    measurements, angles = [], []
    for sample in samples:
        measure = measure_geometry(sample, expected_topology)
        molecule = Chem.Mol(template)
        Chem.RemoveStereochemistry(molecule)
        conformer = Chem.Conformer(molecule.GetNumAtoms())
        conformer.Set3D(True)
        for index, point in enumerate(sample["coordinates"]):
            conformer.SetAtomPosition(index, point)
        conf_id = molecule.AddConformer(conformer, assignId=True)
        Chem.AssignStereochemistryFrom3D(molecule, conf_id)
        tetrahedral = [[atom.GetIdx(), atom.GetProp("_CIPCode")] for atom in molecule.GetAtoms()
                       if atom.HasProp("_CIPCode")]
        alkene = sorted([min(bond.GetBeginAtomIdx(), bond.GetEndAtomIdx()),
                         max(bond.GetBeginAtomIdx(), bond.GetEndAtomIdx()),
                         alkene_labels.get(bond.GetStereo(), str(bond.GetStereo()))]
                        for bond in molecule.GetBonds() if bond.GetStereo() != Chem.BondStereo.STEREONONE)
        if tetrahedral != case.get("tetrahedral", []) or alkene != case.get("alkene", []):
            raise VerificationError(f"stereochemistry from 3D differs: {tetrahedral=}, {alkene=}")
        if "torsion" in case:
            angles.append(rdMolTransforms.GetDihedralDeg(molecule.GetConformer(conf_id), *case["torsion"]))
        measurements.append(measure | {"tetrahedral": tetrahedral, "alkene": alkene})

    if first != repeat:
        raise VerificationError("repeated run with the same seed changed the output")
    result = {"settings": first["settings"], "status": "PASS", "measurements": measurements,
              "samples_sha256": harness.digest(samples), "repeated_run_sha256": harness.digest(repeat["samples"])}
    if "torsion" in case:
        spread = torsion_spread(angles)
        if spread < MIN_TORSION_SPREAD_DEG:
            raise VerificationError(f"torsion spread {spread:.2f}° is below {MIN_TORSION_SPREAD_DEG:.0f}°")
        result.update(torsions_deg=angles, torsion_spread_deg=spread)
    return result


def qualify(native, evidence):
    from rdkit import Chem
    from rdkit.Chem import rdDistGeom, rdmolops

    evidence["engines"]["rdkit"]["method"] = "ETKDGv3"
    evidence["engines"]["rdkit"]["conformer_binary_sha256"] = harness.file_digest(Path(rdDistGeom.__file__))
    evidence["engines"]["rdkit"]["stereo_binary_sha256"] = harness.file_digest(Path(rdmolops.__file__))
    for identifier, fixture in CASES.items():
        case = {"count": 1} | fixture
        smiles = case["smiles"]
        template = Chem.AddHs(Chem.MolFromSmiles(smiles))
        result = {"case": case, "case_sha256": harness.digest(case), "expected_topology": rdkit_topology(template)}
        command = (smiles, str(SEED), str(case["count"]))
        for label, run in (("native", lambda: harness.native_probe(native, *command)),
                           ("rdkit", lambda: rdkit_generate(template, case["count"]))):
            try:
                result[label] = check_ensemble(run(), run(), template, case)
            except subprocess.CalledProcessError as exc:
                result[label] = {"status": "FAIL", "reason": exc.stderr.strip() or str(exc)}
            except (VerificationError, subprocess.TimeoutExpired) as exc:
                result[label] = {"status": "FAIL", "reason": str(exc)}
        result["status"] = "PASS" if result["native"]["status"] == result["rdkit"]["status"] == "PASS" else "FAIL"
        evidence["cases"][identifier] = result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", type=Path, default=NATIVE)
    parser.add_argument("--evidence", type=Path, required=True)
    args = parser.parse_args()
    evidence = {
        "schema": "moleculelab.conformer-verification.v1",
        "engines": {},
        "cases": {},
        "runner_sha256": harness.file_digest(Path(__file__)),
        "criteria": {
            "covalent_radii_sources": RADII_SOURCES,
            "single_bond_radii_A": SINGLE_RADII,
            "double_bond_carbon_radius_A": DOUBLE_CARBON_RADIUS,
            "bond_length_tolerance_A": BOND_LENGTH_TOLERANCE_A,
            "nonbonded_min_covalent_radius_sum_factor": NONBONDED_MIN_RADIUS_FACTOR,
            "minimum_torsion_spread_deg": MIN_TORSION_SPREAD_DEG,
        },
    }
    try:
        native = args.native.resolve()
        if not native.is_file():
            raise harness.NativeUnavailable(f"Native conformer probe missing: {native}")
        evidence["engines"]["native"] = harness.native_identity(native)
        evidence["engines"]["rdkit"] = harness.reference_identity()
        qualify(native, evidence)
    except (ImportError, OSError, harness.NativeUnavailable, ReferenceUnavailable) as exc:
        evidence.update(status="BLOCKED", reason=str(exc))
    except (VerificationError, subprocess.SubprocessError) as exc:
        evidence.update(status="FAIL", reason=str(exc))
    else:
        evidence["status"] = "PASS" if all(case["status"] == "PASS" for case in evidence["cases"].values()) else "FAIL"
    harness.atomic_write(args.evidence, evidence)
    for identifier, result in evidence["cases"].items():
        print(identifier, result["status"])
    print(evidence["status"], evidence.get("reason", args.evidence))
    return 0 if evidence["status"] == "PASS" else 1


if __name__ == "__main__":
    raise SystemExit(main())
