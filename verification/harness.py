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

HERE = Path(__file__).resolve().parent
CASES = HERE / "cases.json"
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


class VerificationError(Exception):
    pass


class NativeUnavailable(Exception):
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


def load_cases(path=CASES):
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
        if (canonical(case["parameters"]) != canonical(PARAMETERS) or case["units"] != reference.UNITS
                or case["output_schema"] != reference.SCHEMA or case["reference"] != "rdkit"
                or case["sut"] != "comp-chem"
                or case["outcome"] not in ("OK", "INVALID_INPUT", "UNSUPPORTED")):
            raise VerificationError(f"{identifier}: unsupported case contract or method parameters")
        cases[identifier] = case
    if not cases:
        raise VerificationError("No verification cases")
    return cases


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
        if key == "MW":
            if type(value) not in (int, float) or not math.isfinite(value) or value <= 0:
                raise VerificationError("Invalid molecular weight")
        elif type(value) is not int or value < 0:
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
    return {
        "composition": dict(composition) == case["composition"],
        "formal_charge": sum(atom[1] for atom in atoms) == case["charge"],
        "analytical_mass": {
            "expected_Da": center,
            "difference_Da": delta,
            "absolute_tolerance_Da": tolerance,
            "pass": abs(delta) <= tolerance + 1e-12,
        },
    }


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
            differences[key] = {"difference": delta, "limit": limit, "pass": abs(delta) <= limit}
    passed = (outcome_ok and same_identity is not False
              and all(entry["pass"] for entry in differences.values())
              and all(check_invariants(checks) for checks in physical.values()))
    return {"status": "PASS" if passed else "FAIL", "outcome_matches": outcome_ok,
            "identity_matches": same_identity, "differences": differences, "invariants": physical}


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
    return {
        "case_sha256": digest(case),
        "input_sha256": case["input_sha256"],
        "parameters_sha256": digest(case["parameters"]),
        "reference_adapter_sha256": file_digest(Path(reference.__file__)),
        "reference_lock_sha256": file_digest(reference.LOCK),
    }


def write_golden(root, case, expected, engine, reason):
    if not reason.strip():
        raise VerificationError("A nonempty Golden Master update reason is required")
    valid_output(case, expected)
    if expected["status"] != case["outcome"] or not check_invariants(invariants(case, expected)):
        raise VerificationError("Reference outcome or invariant does not match the fixture")
    artifact = {"schema": GOLDEN_SCHEMA, "applicability": golden_applicability(case),
                "expected": expected, "reference": engine, "reason": reason.strip()}
    sha = digest(artifact)
    atomic_write(root / "objects" / f"{sha}.json", artifact)
    atomic_write(root / f"{case['id']}.json", {"sha256": sha})
    return sha


def load_golden(root, case):
    sha = read_json(root / f"{case['id']}.json")["sha256"]
    if not isinstance(sha, str) or not re.fullmatch("[0-9a-f]{64}", sha):
        raise VerificationError("Invalid Golden Master checksum pointer")
    artifact = read_json(root / "objects" / f"{sha}.json")
    if digest(artifact) != sha:
        raise VerificationError("Golden Master checksum mismatch")
    if artifact["schema"] != GOLDEN_SCHEMA or artifact["applicability"] != golden_applicability(case):
        raise VerificationError("Golden Master applicability mismatch")
    engine = artifact["reference"]
    environment = engine["environment"]
    if (engine["id"] != case["reference"] or engine["version"] != reference.VERSION
            or engine["environment_sha256"] != digest(environment)
            or environment["lock_sha256"] != artifact["applicability"]["reference_lock_sha256"]):
        raise VerificationError("Golden Master reference environment mismatch")
    valid_output(case, artifact["expected"])
    return artifact | {"artifact_sha256": sha}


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
    selected = cases.values() if args.case == "all" else [cases[args.case]]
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
    try:
        ref = reference_identity() if mode != "golden" else None
        native = native_identity(args.native)
        setup_error = None
    except (NativeUnavailable, reference.ReferenceUnavailable) as exc:
        setup_error = ("BLOCKED", str(exc))
    except (VerificationError, OSError, ValueError, subprocess.SubprocessError) as exc:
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
        try:
            if setup_error:
                evidence["status"], evidence["diagnostic"] = setup_error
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
                if mode != "golden":
                    evidence["expected"] = reference.calculate(case["input"]["smiles"])
                evidence["actual"] = native_probe(args.native, "--smiles", case["input"]["smiles"])
                evidence.update(compare(case, evidence["expected"], evidence["actual"]))
                if update and evidence["status"] == "PASS":
                    evidence["golden_sha256"] = write_golden(GOLDEN, case, evidence["expected"], ref, args.reason)
        except FileNotFoundError as exc:
            evidence.update(status="BLOCKED", diagnostic=str(exc))
        except (KeyError, TypeError, ValueError, ArithmeticError, OSError, VerificationError,
                subprocess.SubprocessError) as exc:
            evidence.update(status="FAIL", diagnostic=str(exc))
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
        if args.case != "all" and args.case not in cases:
            raise VerificationError(f"Unknown verification case: {args.case}")
        return execute(args, cases)
    except (KeyError, TypeError, ValueError, OSError, VerificationError, subprocess.SubprocessError) as exc:
        print(f"Verification error: {exc}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
