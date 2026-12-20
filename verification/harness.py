"""Reproducible differential verification for the descriptor fixtures."""

import argparse
from collections import Counter
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
from tempfile import NamedTemporaryFile
from time import perf_counter

import reference
import chemistry

HERE = Path(__file__).resolve().parent
CASES = HERE / "cases.json"
EXTENDED_CASES = HERE / "cases-chemistry.json"
GOLDEN = HERE / "golden"
NATIVE_LOCK = HERE / "native" / "Cargo.lock"
NATIVE = HERE / "native" / "target" / "debug" / (
    "moleculelab-descriptor-probe" + (".exe" if os.name == "nt" else "")
)
SUT_COMMIT = "a3ce63b49751cb7c2d599dd9ff6f6370b83c1029"
PARAMETERS = {"remove_hs": False, "sanitize": True, "coordinates": None,
              "atom_order": "input SMILES parse order", "cxsmiles": False, "parse_name": False}
GOLDEN_SCHEMA = "moleculelab.descriptor-golden.v1"
EVIDENCE_SCHEMA = "moleculelab.descriptor-verification.v1"
FLOAT_DESCRIPTORS = frozenset({"MW", "TPSA", "CrippenLogP"})


class VerificationError(Exception):
    pass


class NativeUnavailable(Exception):
    pass


class ArtifactCorrupt(VerificationError):
    pass


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False, allow_nan=False).encode()


def digest(value):
    return hashlib.sha256(canonical(value)).hexdigest()


def file_digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def read_json(path):
    return parse_json(path.read_bytes())


def parse_json(value):
    def finite_float(token):
        number = float(token)
        if not math.isfinite(number):
            raise VerificationError(f"Nonfinite JSON number: {token}")
        return number

    return json.loads(value, parse_float=finite_float, parse_constant=finite_float)


def validate_tolerances(tolerances):
    for key, tolerance in tolerances.items():
        if key in FLOAT_DESCRIPTORS:
            valid = set(tolerance) == {"absolute", "relative"} and all(
                type(value) in (float, int) and math.isfinite(value) and value >= 0
                for value in tolerance.values()
            )
        else:
            valid = set(tolerance) == {"exact"} and tolerance["exact"] is True
        if not valid:
            raise VerificationError(f"Invalid {key} tolerance")


def load_registry(path):
    manifest = read_json(path)
    if manifest["schema"] != "moleculelab.descriptor-cases.v1":
        raise VerificationError("Unknown case registry schema")
    defaults = {key: value for key, value in manifest.items() if key not in ("schema", "cases")}
    cases = {}
    for fixture in manifest["cases"]:
        identifier = fixture["id"]
        if not re.fullmatch(r"DESC-[0-9]{3}", identifier) or identifier in cases:
            raise VerificationError(f"Invalid or duplicate case ID: {identifier}")
        if digest(fixture["input"]) != fixture["input_sha256"]:
            raise VerificationError(f"{identifier}: input SHA-256 mismatch")
        case = defaults | fixture
        expected_units = chemistry.UNITS if case["output_schema"] == chemistry.SCHEMA else reference.UNITS
        if (canonical(case["parameters"]) != canonical(PARAMETERS) or case["units"] != expected_units
                or set(case["tolerances"]) != set(expected_units)
                or case["output_schema"] not in (reference.SCHEMA, chemistry.SCHEMA) or case["reference"] != "rdkit"
                or case["sut"] != "comp-chem"
                or case["outcome"] not in ("OK", "INVALID_INPUT", "UNSUPPORTED")):
            raise VerificationError(f"{identifier}: unsupported case contract or method parameters")
        validate_tolerances(case["tolerances"])
        cases[identifier] = case
    if not cases:
        raise VerificationError("No verification cases")
    return cases


def load_cases(path=None):
    if path is not None:
        return load_registry(path)
    base, extended = load_registry(CASES), load_registry(EXTENDED_CASES)
    if base.keys() & extended.keys():
        raise VerificationError("Duplicate verification case ID across registries")
    return base | extended


def valid_output(case, output):
    if output["schema"] != case["output_schema"]:
        raise VerificationError("Unexpected scientific output schema")
    if output["status"] in ("INVALID_INPUT", "UNSUPPORTED"):
        if set(output) != {"schema", "status"}:
            raise VerificationError("Rejected input returned scientific values")
        return
    if output["status"] != "OK":
        raise VerificationError("Unknown scientific output status")
    if output["units"] != case["units"] or set(output["values"]) != set(case["units"]):
        raise VerificationError("Incorrect scientific units or descriptor keys")
    for key, value in output["values"].items():
        if key in FLOAT_DESCRIPTORS:
            if (type(value) not in (int, float) or not math.isfinite(value)
                    or (key == "MW" and value <= 0) or (key == "TPSA" and value < 0)):
                raise VerificationError(f"Invalid {key} value")
        elif type(value) is not int or (key != "FormalCharge" and value < 0):
            raise VerificationError(f"Invalid {key} count")
    atoms = output["identity"]["atoms"]
    bonds = output["identity"]["bonds"]
    if not isinstance(atoms, list) or not atoms or not isinstance(bonds, list):
        raise VerificationError("Invalid molecular graph")
    for atom in atoms:
        element, charge, aromatic, hydrogens = atom
        if (type(element) is not int or str(element) not in case["analytical"]["weights"]
                or type(charge) is not int or type(aromatic) is not bool
                or type(hydrogens) is not int or not 0 <= hydrogens <= 4):
            raise VerificationError("Invalid molecular atom")
    pairs = set()
    for bond in bonds:
        a, b, order = bond
        if (any(type(value) is not int for value in bond) or not 0 <= a < b < len(atoms)
                or order not in (1, 2, 3, 4) or (a, b) in pairs):
            raise VerificationError("Invalid molecular bond")
        pairs.add((a, b))
    if case["output_schema"] == chemistry.SCHEMA:
        stereo = output["identity"]["tetrahedral"]
        if (not isinstance(stereo, list) or any(
                len(entry) != 2 or any(type(value) is not int for value in entry)
                or not 0 <= entry[0] < len(atoms) or entry[1] not in (-1, 1) for entry in stereo)):
            raise VerificationError("Invalid tetrahedral identity")


def invariants(case, output):
    if output["status"] != "OK" or case["outcome"] != "OK":
        return {}
    atoms = output["identity"]["atoms"]
    composition = Counter(str(atom[0]) for atom in atoms)
    hydrogens = sum(atom[3] for atom in atoms)
    if hydrogens:
        composition["1"] += hydrogens
    weights = case["analytical"]["weights"]
    center = math.fsum(count * weights[element][0] for element, count in case["composition"].items())
    tolerance = math.fsum(count * weights[element][1] for element, count in case["composition"].items())
    delta = output["values"]["MW"] - center
    checks = {
        "composition": dict(composition) == case["composition"],
        "formal_charge": sum(atom[1] for atom in atoms) == case["charge"],
        "analytical_mass": {
            "expected_Da": center,
            "difference_Da": delta,
            "absolute_tolerance_Da": tolerance,
            "pass": abs(delta) <= tolerance + 1e-12,
        },
    }
    if case["output_schema"] == chemistry.SCHEMA:
        checks.update({
            "graph_charge_agrees": output["values"]["FormalCharge"] == case["charge"],
            "heavy_atoms": output["values"]["HeavyAtoms"] == sum(
                count for element, count in case["composition"].items() if element != "1"),
            "circuit_rank": output["values"]["CycleRank"] == len(output["identity"]["bonds"]) - len(atoms) + 1,
            "tetrahedral_parity": output["identity"]["tetrahedral"] == case["tetrahedral"],
        })
    return checks


def check_invariants(checks):
    return all(value["pass"] if isinstance(value, dict) else value for value in checks.values())


def compare(case, expected, actual):
    valid_output(case, expected)
    valid_output(case, actual)
    physical = {"reference": invariants(case, expected), "native": invariants(case, actual)}
    outcome_ok = expected["status"] == actual["status"] == case["outcome"]
    differences = {}
    same_identity = None
    if expected["status"] == actual["status"] == "OK":
        same_identity = expected["identity"] == actual["identity"]
        for key, tolerance in case["tolerances"].items():
            target, observed = expected["values"][key], actual["values"][key]
            delta = observed - target
            limit = 0 if tolerance.get("exact") else tolerance["absolute"] + tolerance["relative"] * abs(target)
            if key in FLOAT_DESCRIPTORS and not (math.isfinite(delta) and math.isfinite(limit)):
                raise VerificationError(f"Nonfinite {key} comparison")
            differences[key] = {"difference": delta, "limit": limit, "pass": abs(delta) <= limit}
    passed = (outcome_ok and same_identity is not False
              and all(entry["pass"] for entry in differences.values())
              and all(check_invariants(checks) for checks in physical.values()))
    return {"status": "PASS" if passed else "FAIL", "outcome_matches": outcome_ok,
            "identity_matches": same_identity, "differences": differences, "invariants": physical,
            "failure_categories": [name for name, failed in (
                ("CONTRACT_OR_OUTCOME", not outcome_ok), ("MOLECULAR_IDENTITY", same_identity is False),
                ("NUMERICAL_DISAGREEMENT", any(not entry["pass"] for entry in differences.values())),
                ("PHYSICAL_INVARIANT", any(not check_invariants(entry) for entry in physical.values())),
            ) if failed]}


def atomic_write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    payload = canonical(value) + b"\n"
    with NamedTemporaryFile(dir=path.parent, delete=False) as stream:
        temporary = Path(stream.name)
        try:
            stream.write(payload)
            stream.flush()
            os.fsync(stream.fileno())
        except OSError:
            stream.close()
            temporary.unlink(missing_ok=True)
            raise
    try:
        os.replace(temporary, path)
    finally:
        temporary.unlink(missing_ok=True)


def golden_applicability(case):
    result = {
        "case_sha256": digest(case),
        "input_sha256": case["input_sha256"],
        "parameters_sha256": digest(case["parameters"]),
        "reference_adapter_sha256": file_digest(Path(reference.__file__)),
        "reference_lock_sha256": file_digest(reference.LOCK),
    }
    if case["output_schema"] == chemistry.SCHEMA:
        result["extended_reference_adapter_sha256"] = file_digest(Path(chemistry.__file__))
    return result


def write_golden_artifact(root, case_id, schema, applicability, expected, engine, reason):
    if not reason.strip():
        raise VerificationError("A nonempty Golden Master update reason is required")
    artifact = {"schema": schema, "applicability": applicability,
                "expected": expected, "reference": engine, "reason": reason.strip()}
    sha = digest(artifact)
    atomic_write(root / "objects" / f"{sha}.json", artifact)
    atomic_write(root / f"{case_id}.json", {"sha256": sha})
    return sha


def load_golden_artifact(root, case_id, schema, applicability, reference_id, reference_version=reference.VERSION):
    try:
        sha = read_json(root / f"{case_id}.json")["sha256"]
    except (KeyError, TypeError, ValueError, VerificationError) as exc:
        raise ArtifactCorrupt("Invalid Golden Master pointer") from exc
    if not isinstance(sha, str) or not re.fullmatch("[0-9a-f]{64}", sha):
        raise ArtifactCorrupt("Invalid Golden Master checksum pointer")
    try:
        artifact = read_json(root / "objects" / f"{sha}.json")
    except (FileNotFoundError, ValueError, VerificationError) as exc:
        raise ArtifactCorrupt("Golden Master object missing or malformed") from exc
    if digest(artifact) != sha:
        raise ArtifactCorrupt("Golden Master checksum mismatch")
    if artifact["schema"] != schema or artifact["applicability"] != applicability:
        raise VerificationError("Golden Master applicability mismatch")
    engine = artifact["reference"]
    environment = engine["environment"]
    if (engine["id"] != reference_id or engine["version"] != reference_version
            or engine["environment_sha256"] != digest(environment)
            or environment["lock_sha256"] != artifact["applicability"]["reference_lock_sha256"]):
        raise VerificationError("Golden Master reference environment mismatch")
    return artifact | {"artifact_sha256": sha}


def write_golden(root, case, expected, engine, reason):
    valid_output(case, expected)
    if expected["status"] != case["outcome"] or not check_invariants(invariants(case, expected)):
        raise VerificationError("Reference outcome or invariant does not match the fixture")
    return write_golden_artifact(root, case["id"], GOLDEN_SCHEMA, golden_applicability(case),
                                 expected, engine, reason)


def load_golden(root, case):
    artifact = load_golden_artifact(root, case["id"], GOLDEN_SCHEMA, golden_applicability(case), case["reference"])
    valid_output(case, artifact["expected"])
    return artifact


def native_probe(path, *arguments):
    result = subprocess.run([str(path), *arguments], capture_output=True, encoding="utf-8",
                            check=True, timeout=20)
    return parse_json(result.stdout)


def native_identity(path):
    if not path.is_file():
        raise NativeUnavailable(f"Native descriptor probe missing: {path}")
    identity = native_probe(path, "--identity")
    if identity.get("id") != "comp-chem" or identity.get("commit") != SUT_COMMIT:
        raise VerificationError("Unexpected native provider or revision")
    environment = {
        "system": platform.system(),
        "system_release": platform.release(),
        "architecture": platform.machine(),
        "backend": "CPU",
        "cargo_lock_sha256": file_digest(NATIVE_LOCK),
    }
    return identity | {"executable_sha256": file_digest(path), "environment": environment,
                       "environment_sha256": digest(environment)}


def reference_identity():
    identity = reference.discover()
    return identity | {"environment_sha256": digest(identity["environment"])}


def git_state():
    def git(*arguments):
        return subprocess.check_output(["git", "-C", str(HERE), *arguments], text=True).strip()

    return {"commit": git("rev-parse", "HEAD"), "dirty": bool(git("status", "--porcelain"))}


def evidence_records(root):
    for file in sorted(root.glob("*.json")):
        evidence = read_json(file)
        if evidence["schema"] != EVIDENCE_SCHEMA or file.stem != digest(evidence):
            raise VerificationError(f"Invalid evidence checksum or schema: {file}")
        yield file, evidence


def execute(args, cases):
    update = args.action == "golden"
    mode = "qualify" if update else args.mode
    selected = cases.values() if args.case == "all" else [cases[key] for key in args.case.split(",")]
    repository = git_state()
    previous = {}
    if not update and args.affected:
        if mode != "golden":
            raise VerificationError("--affected applies to Golden Master verification")
        previous = {evidence["verification_key"]: file.stem for file, evidence in evidence_records(args.evidence_dir)
                    if evidence["mode"] == "golden" and evidence["status"] == "PASS"}
    started = perf_counter()
    outcomes = []
    ref, native = None, None
    setup_category = "REFERENCE_ENVIRONMENT_UNAVAILABLE"
    try:
        ref = reference_identity() if mode != "golden" else None
        setup_category = "NATIVE_ENVIRONMENT_UNAVAILABLE"
        native = native_identity(args.native)
        setup_error = None
    except (NativeUnavailable, reference.ReferenceUnavailable) as exc:
        setup_error = ("BLOCKED", str(exc))
    except (VerificationError, OSError, ValueError, subprocess.SubprocessError) as exc:
        setup_category = "REFERENCE_EXECUTION_FAILURE" if ref is None and mode != "golden" else "NATIVE_EXECUTION_FAILURE"
        setup_error = ("FAIL", str(exc))
    setup_seconds = round(perf_counter() - started, 6)
    for case in selected:
        began = perf_counter()
        applicability = golden_applicability(case)
        evidence = {"schema": EVIDENCE_SCHEMA, "case": case["id"], "requirements": case["requirement_ids"],
                    "checkout": repository, "native": native, "reference": ref, "mode": mode,
                    "method": case["method"], "parameters": case["parameters"], "units": case["units"],
                    "limitations": case["limitations"], "tolerances": case["tolerances"],
                    "source": case["source"], "analytical_source": case["analytical"]["source"],
                    "harness_sha256": file_digest(Path(__file__)), "setup_seconds_for_batch": setup_seconds,
                    "applicability": applicability, "expected": None, "actual": None}
        failure_category = "CONTRACT_INCOMPATIBILITY"
        try:
            if setup_error:
                evidence["status"], evidence["diagnostic"] = setup_error
                evidence["failure_categories"] = [setup_category]
            else:
                if mode == "golden":
                    artifact = load_golden(GOLDEN, case)
                    evidence.update(reference=artifact["reference"], golden_sha256=artifact["artifact_sha256"],
                                    expected=artifact["expected"])
                key = digest({field: evidence[field] for field in
                              ("applicability", "native", "reference", "harness_sha256", "mode")}
                             | {"golden": evidence.get("golden_sha256")})
                evidence["verification_key"] = key
                if key in previous:
                    outcomes.append({"case": case["id"], "status": "NOT_RUN", "reused_evidence": previous[key]})
                    continue
                extended = case["output_schema"] == chemistry.SCHEMA
                if mode != "golden":
                    failure_category = "REFERENCE_EXECUTION_FAILURE"
                    calculate = chemistry.calculate if extended else reference.calculate
                    reference_started = perf_counter()
                    evidence["expected"] = calculate(case["input"]["smiles"])
                    evidence["reference_seconds"] = round(perf_counter() - reference_started, 6)
                native_started = perf_counter()
                failure_category = "NATIVE_EXECUTION_FAILURE"
                evidence["actual"] = native_probe(
                    args.native, "--chemistry" if extended else "--smiles", case["input"]["smiles"])
                evidence["native_seconds"] = round(perf_counter() - native_started, 6)
                failure_category = "CONTRACT_INCOMPATIBILITY"
                evidence.update(compare(case, evidence["expected"], evidence["actual"]))
                if update and evidence["status"] == "PASS":
                    evidence["golden_sha256"] = write_golden(GOLDEN, case, evidence["expected"], ref, args.reason)
        except ArtifactCorrupt as exc:
            evidence.update(status="FAIL", diagnostic=str(exc), failure_categories=["ARTIFACT_CORRUPTION"])
        except FileNotFoundError as exc:
            if mode == "golden" and evidence["expected"] is None:
                evidence.update(status="BLOCKED", diagnostic=str(exc), failure_categories=["REFERENCE_ARTIFACT_UNAVAILABLE"])
            else:
                evidence.update(status="FAIL", diagnostic=str(exc), failure_categories=[failure_category])
        except (KeyError, TypeError, ValueError, ArithmeticError, OSError, RuntimeError, VerificationError,
                subprocess.SubprocessError) as exc:
            evidence.update(status="FAIL", diagnostic=str(exc), failure_categories=[failure_category])
        for field in ("expected", "actual"):
            try:
                canonical(evidence[field])
            except ValueError:
                evidence[field] = {"error": "nonfinite scientific output"}
        evidence["execution_seconds"] = round(perf_counter() - began, 6)
        sha = digest(evidence)
        atomic_write(args.evidence_dir / f"{sha}.json", evidence)
        summary = {"case": case["id"], "status": evidence["status"], "evidence": sha}
        if evidence.get("diagnostic"):
            summary["diagnostic"] = evidence["diagnostic"]
        outcomes.append(summary)
    print(json.dumps(outcomes, indent=2))
    return int(any(row["status"] not in ("PASS", "NOT_RUN") for row in outcomes))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", type=lambda value: Path(value).resolve(), default=NATIVE)
    parser.add_argument("--evidence-dir", type=Path, default=HERE / "runs")
    actions = parser.add_subparsers(dest="action", required=True)
    actions.add_parser("engines")
    actions.add_parser("list")
    actions.add_parser("report")
    run = actions.add_parser("run")
    run.add_argument("--case", default="all")
    run.add_argument("--mode", choices=("live", "golden"), required=True)
    run.add_argument("--affected", action="store_true")
    golden = actions.add_parser("golden").add_subparsers(dest="golden_action", required=True)
    update = golden.add_parser("update")
    update.add_argument("--case", required=True)
    update.add_argument("--reason", required=True)
    args = parser.parse_args()
    try:
        if args.action == "report":
            report = [{"evidence": file.stem, "case": entry["case"], "status": entry["status"],
                       "mode": entry["mode"], "seconds": entry["execution_seconds"]}
                      for file, entry in evidence_records(args.evidence_dir)]
            print(json.dumps(report, indent=2))
            return 0
        if args.action == "engines":
            registry = read_json(HERE / "engines.json")
            for identifier, probe in [("rdkit", reference_identity), ("comp-chem", lambda: native_identity(args.native))]:
                try:
                    registry[identifier] = probe() | {"status": "AVAILABLE"}
                except (NativeUnavailable, reference.ReferenceUnavailable) as exc:
                    registry[identifier] = {"status": "BLOCKED", "diagnostic": str(exc)}
            print(json.dumps(registry, indent=2))
            return 0
        cases = load_cases()
        if args.action == "list":
            print(json.dumps([{key: case[key] for key in ("id", "name", "outcome", "requirement_ids")}
                              for case in cases.values()], indent=2))
            return 0
        if args.case != "all" and any(key not in cases for key in args.case.split(",")):
            raise VerificationError(f"Unknown verification case: {args.case}")
        return execute(args, cases)
    except (KeyError, TypeError, ValueError, OSError, VerificationError, subprocess.SubprocessError) as exc:
        print(f"Verification error: {exc}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
