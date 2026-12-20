"""Independent differential verification of bounded closed-shell RHF."""

import argparse
from itertools import product
import json
import math
import os
from pathlib import Path
import subprocess
import sys
from time import perf_counter

import harness
import pyscf_reference

CASES = harness.HERE / "cases-rhf.json"
NATIVE = harness.NATIVE.with_name("rhf-probe" + (".exe" if os.name == "nt" else ""))
SCHEMA = "moleculelab.rhf.result.v1"
GOLDEN_SCHEMA = "moleculelab.rhf-golden.v1"
EVIDENCE_SCHEMA = "moleculelab.rhf-verification.v1"
UNITS = {"energy": "Eh", "distance": "bohr"}
LIMITATIONS = "Closed-shell H/He, fixed gas-phase nuclei, one STO-3G 1s function per atom; no correlation or geometry optimization."
MATRICES = ("S", "T", "V", "H_core", "P", "F", "C")
SCALARS = ("nuclear", "electronic", "total")
VECTORS = ("orbital_energies", "occupations")
# Bounds allow independent integral evaluation, basis rounding and SCF stopping differences.
ABSOLUTE = {
    "nuclear": 1e-12, "electronic": 1e-6, "total": 1e-6,
    "S": 1e-7, "T": 1e-7, "V": 3e-7, "H_core": 3e-7, "ERI": 2e-7,
    "P": 2e-7, "F": 5e-7, "orbital_energies": 5e-7, "occupations": 0.0,
}
RELATIVE = 1e-8


class QuantumError(harness.VerificationError):
    def __init__(self, category, message):
        super().__init__(message)
        self.category = category


def require(condition, category, message):
    if not condition:
        raise QuantumError(category, message)


def finite(number):
    return type(number) in (int, float) and math.isfinite(number)


def validate_input(request):
    require(request["method"] == "RHF" and request["basis"] == "STO-3G"
            and request["multiplicity"] == 1 and type(request["multiplicity"]) is int
            and request["electronic_state"] == "closed_shell_ground",
            "UNSUPPORTED_METHOD", "Expected closed-shell singlet RHF/STO-3G")
    require(request["coordinates_unit"] == "bohr" and request["basis_convention"] == "spherical"
            and request["basis_revision"] == "sto-3g-h-he-1s.v1"
            and request["integral_convention"] == "chemist_ijkl" and request["precision"] == "float64",
            "CONTRACT_INCOMPATIBILITY", "Coordinate, basis or integral convention mismatch")
    atoms = request["geometry"]
    require(isinstance(atoms, list) and 1 <= len(atoms) <= 2,
            "UNSUPPORTED_STRUCTURE", "Only one or two H/He nuclei are qualified")
    for charge, position in atoms:
        require(type(charge) is int and charge in (1, 2),
                "UNSUPPORTED_STRUCTURE", "Unsupported nuclear charge")
        require(len(position) == 3 and all(finite(number) and abs(number) <= 1e6 for number in position),
                "INVALID_INPUT", "Invalid nuclear coordinates")
    if len(atoms) == 2:
        require(math.dist(atoms[0][1], atoms[1][1]) >= 1e-3, "INVALID_INPUT", "Nuclei overlap")
    electrons = request["electron_count"]
    charge = request["charge"]
    require(type(charge) is int and type(electrons) is int
            and electrons == sum(atom[0] for atom in atoms) - charge
            and 0 < electrons <= 2 * len(atoms) and electrons % 2 == 0,
            "INVALID_INPUT", "Charge and RHF electron count are inconsistent")
    settings = request["scf"]
    require(type(settings["max_cycles"]) is int and 1 <= settings["max_cycles"] <= 100
            and settings["energy_tol_Eh"] == 1e-10,
            "CONTRACT_INCOMPATIBILITY", "Unsupported SCF convergence settings")


def load_cases():
    manifest = harness.read_json(CASES)
    require(manifest["schema"] == "moleculelab.rhf-cases.v1",
            "CONTRACT_INCOMPATIBILITY", "Unknown RHF case registry")
    cases = {}
    for case in manifest["cases"]:
        request = manifest["parameters"] | {"geometry": case["geometry"], "charge": case["charge"]}
        validate_input(request)
        case = case | {"input": request}
        for variant in variants(case).values():
            validate_input(variant)
        require(case["id"] not in cases, "CONTRACT_INCOMPATIBILITY", "Duplicate RHF case")
        cases[case["id"]] = case
    return cases


def variants(case):
    request = case["input"]
    result = {"base": request}
    if "transformed_geometry" in case:
        result["rotated_translated"] = request | {"geometry": case["transformed_geometry"]}
    return result


def applicability(case):
    return {
        "case_sha256": harness.digest(case),
        "input_sha256": harness.digest(variants(case)),
        "reference_adapter_sha256": harness.file_digest(Path(pyscf_reference.__file__)),
        "reference_lock_sha256": harness.file_digest(pyscf_reference.LOCK),
        "output_schema": SCHEMA,
        "basis": "STO-3G",
        "basis_revision": case["input"]["basis_revision"],
    }


def vector(values, size):
    return isinstance(values, list) and len(values) == size and all(finite(value) for value in values)


def validate_output(request, result):
    require(result.get("schema") == SCHEMA and result.get("input") == request,
            "CONTRACT_INCOMPATIBILITY", "RHF result schema or input echo does not match")
    status = result["status"]
    if status in ("NON_CONVERGENCE", "UNSUPPORTED_STRUCTURE", "UNSUPPORTED_METHOD", "INVALID_INPUT",
                  "CONTRACT_INCOMPATIBILITY"):
        require("values" not in result, "CONTRACT_INCOMPATIBILITY", "Rejected RHF result provided values")
        raise QuantumError(status, f"RHF returned {status}")
    require(status == "OK" and result["units"] == UNITS,
            "CONTRACT_INCOMPATIBILITY", "RHF input or units do not match")
    size = len(request["geometry"])
    require(result["ao_labels"] == [[i, "1s"] for i in range(size)],
            "CONTRACT_INCOMPATIBILITY", "AO order or shell mismatch")
    require(type(result["iterations"]) is int and 0 < result["iterations"] <= request["scf"]["max_cycles"],
            "CONTRACT_INCOMPATIBILITY", "Invalid SCF iteration receipt")
    values = result["values"]
    require(all(finite(values[key]) for key in SCALARS)
            and all(vector(values[key], size) for key in VECTORS)
            and all(len(values[key]) == size and all(vector(row, size) for row in values[key]) for key in MATRICES)
            and vector(values["ERI"], size ** 4),
            "CONTRACT_INCOMPATIBILITY", "Invalid RHF array dimensions or nonfinite output")
    return values


def transpose(matrix):
    return list(zip(*matrix, strict=True))


def matmul(first, second):
    columns = transpose(second)
    return [[math.fsum(left * right for left, right in zip(row, column, strict=True))
             for column in columns] for row in first]


def flattened(value):
    if isinstance(value, (list, tuple)):
        return [scalar for child in value for scalar in flattened(child)]
    return [value]


def difference(expected, actual, absolute, relative=0.0):
    wanted, measured = flattened(expected), flattened(actual)
    errors = [abs(left - right) for left, right in zip(wanted, measured, strict=True)]
    bounds = [absolute + relative * abs(left) for left in wanted]
    require(all(math.isfinite(number) for number in errors + bounds),
            "CONTRACT_INCOMPATIBILITY", "Nonfinite RHF comparison")
    return {"max_abs_difference": max(errors), "absolute_tolerance": absolute, "relative_tolerance": relative,
            "pass": all(error <= bound for error, bound in zip(errors, bounds, strict=True))}


def invariants(request, values):
    atoms = request["geometry"]
    size = len(atoms)
    indices = range(size)
    s, t, v, core, p, f, c = (values[key] for key in MATRICES)
    diagonal = [[float(i == j) for j in indices] for i in indices]

    def eri(i, j, k, l):
        return values["ERI"][((i * size + j) * size + k) * size + l]

    nuclear = math.fsum(a * b / math.dist(x, y)
                        for i, (a, x) in enumerate(atoms) for b, y in atoms[i + 1:])
    electrons = sum(atom[0] for atom in atoms) - request["charge"]
    occ = [2.0] * (electrons // 2) + [0.0] * (size - electrons // 2)
    ordered = all(x <= y for x, y in zip(values["orbital_energies"], values["orbital_energies"][1:]))
    density = [[math.fsum(occ[k] * c[i][k] * c[j][k] for k in indices) for j in indices] for i in indices]
    reconstructed_fock = [[core[i][j] + math.fsum(
        p[k][l] * (eri(i, j, k, l) - 0.5 * eri(i, k, j, l)) for k, l in product(indices, repeat=2)
    ) for j in indices] for i in indices]
    electronic = 0.5 * math.fsum(p[i][j] * (core[i][j] + f[i][j]) for i, j in product(indices, repeat=2))
    core_sum = [[t[i][j] + v[i][j] for j in indices] for i in indices]
    sc_times_e = [[coefficient * energy for coefficient, energy in zip(row, values["orbital_energies"], strict=True)]
                  for row in matmul(s, c)]
    eri_error = max(abs(eri(i, j, k, l) - permuted)
                    for i, j, k, l in product(indices, repeat=4)
                    for permuted in (eri(j, i, k, l), eri(i, j, l, k), eri(k, l, i, j)))
    overlap_positive = s[0][0] > 0.0 and (size == 1 or s[0][0] * s[1][1] - s[0][1] * s[1][0] > 0.0)
    return {
        "charge_and_electron_count": {"pass": electrons == request["electron_count"],
                                      "nuclear_charge": sum(atom[0] for atom in atoms),
                                      "charge": request["charge"], "electrons": electrons},
        "nuclear_repulsion": difference(nuclear, values["nuclear"], 1e-12),
        "matrix_symmetry": difference([s, t, v, core, p, f], [transpose(x) for x in (s, t, v, core, p, f)], 1e-9),
        "eri_symmetry": difference(0.0, eri_error, 1e-9),
        "basis_normalization": difference([1.0] * size, [s[i][i] for i in indices], 1e-9),
        "overlap_positive_definite": {"pass": overlap_positive},
        "orbital_orthonormality": difference(diagonal, matmul(transpose(c), matmul(s, c)), 1e-9),
        "electron_trace": difference(electrons, math.fsum(matmul(p, s)[i][i] for i in indices), 1e-8),
        "occupations": difference(occ, values["occupations"], 0.0),
        "orbital_energy_order": {"pass": ordered},
        "density_from_orbitals": difference(density, p, 1e-8),
        "core_hamiltonian": difference(core_sum, core, 1e-10),
        "fock_from_density": difference(reconstructed_fock, f, 1e-9),
        "electronic_energy": difference(electronic, values["electronic"], 1e-9),
        "total_energy": difference(values["electronic"] + values["nuclear"], values["total"], 1e-12),
        "generalized_eigen_residual": difference(sc_times_e, matmul(f, c), 1e-8),
    }


def compare(request, reference_output, native_output):
    expected, actual = (validate_output(request, result) for result in (reference_output, native_output))
    errors = {name: difference(expected[name], actual[name], tolerance,
                               0.0 if name in ("occupations", "nuclear", "total", "electronic") else RELATIVE)
              for name, tolerance in ABSOLUTE.items()}
    checks = {"reference": invariants(request, expected), "native": invariants(request, actual)}
    categories = []
    if not harness.check_invariants(errors):
        categories.append("NUMERICAL_DISAGREEMENT")
    if not all(harness.check_invariants(engine) for engine in checks.values()):
        categories.append("PHYSICAL_INVARIANT")
    return {"status": "FAIL" if categories else "PASS", "failure_categories": categories,
            "differences": errors, "invariants": checks}


def rigid_transform_checks(outputs):
    base_output, moved_output = outputs["base"], outputs["rotated_translated"]
    base = base_output["values"]
    moved = moved_output["values"]
    initial, transformed = (result["input"]["geometry"] for result in (base_output, moved_output))
    same_nuclei = [atom[0] for atom in initial] == [atom[0] for atom in transformed]
    checks = {key: difference(base[key], moved[key], 1e-9) for key in ABSOLUTE}
    checks["transformed_geometry"] = difference(math.dist(initial[0][1], initial[1][1]),
                                                math.dist(transformed[0][1], transformed[1][1]), 1e-12)
    checks["nuclear_identity"] = {"pass": same_nuclei and transformed != initial}
    return checks


def reference_identity():
    engine = pyscf_reference.discover()
    return engine | {"environment_sha256": harness.digest(engine["environment"])}


def verify_case(args, case, mode, reference_engine, native_engine, setup, repository):
    began = perf_counter()
    evidence = {"schema": EVIDENCE_SCHEMA, "case": case["id"], "requirements": case["requirement_ids"],
                "checkout": repository, "native": native_engine, "reference": reference_engine,
                "mode": mode, "applicability": applicability(case), "limitations": LIMITATIONS,
                "method_inputs": variants(case), "source": case["source"],
                "harness_sha256": harness.file_digest(Path(__file__)), "expected": {}, "actual": {},
                "comparisons": {}, "timing": {}}
    stage = "CONTRACT_INCOMPATIBILITY"
    try:
        if setup is not None:
            status, category, diagnostic = setup
            evidence.update(status=status, failure_categories=[category], diagnostic=diagnostic)
            return evidence
        if mode == "golden":
            started = perf_counter()
            artifact = harness.load_golden_artifact(harness.GOLDEN, case["id"], GOLDEN_SCHEMA,
                                                    evidence["applicability"], "pyscf", pyscf_reference.VERSION)
            evidence.update(expected=artifact["expected"], reference=artifact["reference"],
                            golden_sha256=artifact["artifact_sha256"])
            evidence["timing"]["golden_load_seconds"] = round(perf_counter() - started, 6)
        for name, request in variants(case).items():
            timing = evidence["timing"][name] = {}
            if mode != "golden":
                stage = "REFERENCE_EXECUTION_FAILURE"
                started = perf_counter()
                expected = pyscf_reference.calculate(request)
                timing["reference_seconds"] = round(perf_counter() - started, 6)
                try:
                    harness.canonical(expected)
                except ValueError as exc:
                    raise QuantumError("CONTRACT_INCOMPATIBILITY", "Nonfinite PySCF scientific output") from exc
                evidence["expected"][name] = expected
            stage = "NATIVE_EXECUTION_FAILURE"
            started = perf_counter()
            evidence["actual"][name] = harness.native_probe(args.native, "--run", harness.canonical(request).decode())
            timing["native_seconds"] = round(perf_counter() - started, 6)
            stage = "CONTRACT_INCOMPATIBILITY"
            evidence["comparisons"][name] = compare(request, evidence["expected"][name], evidence["actual"][name])
        failures = {category for result in evidence["comparisons"].values()
                    for category in result["failure_categories"]}
        if len(variants(case)) > 1:
            metamorphic = {key: rigid_transform_checks(evidence[key]) for key in ("expected", "actual")}
            evidence["rigid_transform"] = metamorphic
            if not all(harness.check_invariants(checks) for checks in metamorphic.values()):
                failures.add("PHYSICAL_INVARIANT")
        evidence.update(status="FAIL" if failures else "PASS", failure_categories=sorted(failures))
        if mode == "qualify" and not failures:
            evidence["golden_sha256"] = harness.write_golden_artifact(
                harness.GOLDEN, case["id"], GOLDEN_SCHEMA, evidence["applicability"],
                evidence["expected"], reference_engine, args.reason)
    except harness.ArtifactCorrupt as exc:
        evidence.update(status="FAIL", failure_categories=["ARTIFACT_CORRUPTION"], diagnostic=str(exc))
    except QuantumError as exc:
        evidence.update(status="FAIL", failure_categories=[exc.category], diagnostic=str(exc))
    except pyscf_reference.ReferenceContractError as exc:
        evidence.update(status="FAIL", failure_categories=["CONTRACT_INCOMPATIBILITY"], diagnostic=str(exc))
    except pyscf_reference.ReferenceUnavailable as exc:
        evidence.update(status="BLOCKED", failure_categories=["REFERENCE_ENVIRONMENT_UNAVAILABLE"], diagnostic=str(exc))
    except FileNotFoundError as exc:
        missing = mode == "golden" and not evidence["expected"]
        evidence.update(status="BLOCKED" if missing else "FAIL",
                        failure_categories=["REFERENCE_ARTIFACT_UNAVAILABLE" if missing else stage], diagnostic=str(exc))
    except (KeyError, TypeError, ValueError, ArithmeticError, RuntimeError, OSError,
            subprocess.SubprocessError, harness.VerificationError) as exc:
        evidence.update(status="FAIL", failure_categories=[stage], diagnostic=str(exc))
    finally:
        evidence["timing"]["case_seconds"] = round(perf_counter() - began, 6)
    return evidence


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", type=lambda value: Path(value).resolve(), default=NATIVE)
    parser.add_argument("--evidence-dir", type=Path, default=harness.HERE / "runs" / "rhf")
    actions = parser.add_subparsers(dest="action", required=True)
    actions.add_parser("engines")
    run = actions.add_parser("run")
    run.add_argument("--mode", choices=("live", "golden"), required=True)
    run.add_argument("--case", default="all")
    update = actions.add_parser("golden").add_subparsers(dest="golden_action", required=True).add_parser("update")
    update.add_argument("--case", required=True)
    update.add_argument("--reason", required=True)
    args = parser.parse_args()

    started = perf_counter()
    reference_engine, native_engine, setup = None, None, None
    needs_reference = args.action != "run" or args.mode == "live"
    try:
        if needs_reference:
            reference_engine = reference_identity()
        native_engine = harness.native_identity(args.native)
    except (harness.NativeUnavailable, pyscf_reference.ReferenceUnavailable) as exc:
        category = "REFERENCE_ENVIRONMENT_UNAVAILABLE" if needs_reference and reference_engine is None else "NATIVE_ENVIRONMENT_UNAVAILABLE"
        setup = ("BLOCKED", category, str(exc))
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError, harness.VerificationError) as exc:
        category = "REFERENCE_EXECUTION_FAILURE" if needs_reference and reference_engine is None else "NATIVE_EXECUTION_FAILURE"
        setup = ("FAIL", category, str(exc))
    setup_seconds = round(perf_counter() - started, 6)
    if args.action == "engines":
        print(json.dumps({"reference": reference_engine, "native": native_engine, "setup_error": setup}, indent=2))
        return int(setup is not None)
    try:
        cases = load_cases()
        chosen = cases.values() if args.case == "all" else [cases[args.case]]
        mode = "qualify" if args.action == "golden" else args.mode
        if mode == "qualify" and not args.reason.strip():
            raise harness.VerificationError("A nonempty qualification reason is required")
        repository = harness.git_state()
        summary = []
        for case in chosen:
            result = verify_case(args, case, mode, reference_engine, native_engine, setup, repository)
            result["timing"]["batch_setup_seconds"] = setup_seconds
            sha = harness.digest(result)
            harness.atomic_write(args.evidence_dir / f"{sha}.json", result)
            row = {key: result[key] for key in ("case", "status", "failure_categories", "diagnostic") if key in result}
            summary.append(row | {"evidence": sha})
        print(json.dumps(summary, indent=2))
        return int(any(row["status"] != "PASS" for row in summary))
    except (KeyError, TypeError, ValueError, OSError, subprocess.SubprocessError, harness.VerificationError) as exc:
        print(f"RHF verification error: {exc}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
