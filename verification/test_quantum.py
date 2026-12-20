import copy
from argparse import Namespace
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import harness
import quantum


def output(case):
    request = case["input"]
    nuclear = 1 / 1.4
    identity = [[1.0, 0.0], [0.0, 1.0]]
    core = [[-1.0, 0.0], [0.0, -0.5]]
    return {
        "schema": quantum.SCHEMA, "status": "OK", "input": request,
        "ao_labels": [[0, "1s"], [1, "1s"]], "units": quantum.UNITS,
        "iterations": 2,
        "values": {
            "nuclear": nuclear, "electronic": -2.0, "total": -2.0 + nuclear,
            "S": identity, "T": identity, "V": [[-2.0, 0.0], [0.0, -1.5]],
            "H_core": core, "ERI": [0.0] * 16, "P": [[2.0, 0.0], [0.0, 0.0]],
            "F": core, "C": identity, "orbital_energies": [-1.0, -0.5], "occupations": [2.0, 0.0],
        },
    }


class QuantumTests(unittest.TestCase):
    def setUp(self):
        self.case = quantum.load_cases()["RHF-001"]
        self.result = output(self.case)

    def test_comparison_checks_physics_and_does_not_compare_orbital_phase(self):
        changed = copy.deepcopy(self.result)
        changed["values"]["C"] = [[-1.0, 0.0], [0.0, 1.0]]
        self.assertEqual(quantum.compare(self.case["input"], self.result, changed)["status"], "PASS")
        changed["values"]["total"] += 0.001
        report = quantum.compare(self.case["input"], self.result, changed)
        self.assertIn("NUMERICAL_DISAGREEMENT", report["failure_categories"])
        self.assertIn("PHYSICAL_INVARIANT", report["failure_categories"])

    def test_bad_scientific_contracts_are_distinct(self):
        for field, replacement, category in [
            ("coordinates_unit", "angstrom", "CONTRACT_INCOMPATIBILITY"),
            ("basis", "6-31G", "UNSUPPORTED_METHOD"),
            ("basis_revision", "unknown", "CONTRACT_INCOMPATIBILITY"),
            ("charge", 1, "INVALID_INPUT"),
            ("multiplicity", 2, "UNSUPPORTED_METHOD"),
        ]:
            with self.subTest(field=field):
                with self.assertRaises(quantum.QuantumError) as caught:
                    quantum.validate_input(self.case["input"] | {field: replacement})
                self.assertEqual(caught.exception.category, category)

    def test_nonfinite_wrong_dimension_and_ao_order_fail(self):
        for target, value in [("S", [[1.0]]), ("T", [[float("nan"), 0.0], [0.0, 0.0]])]:
            with self.subTest(target=target):
                changed = copy.deepcopy(self.result)
                changed["values"][target] = value
                with self.assertRaises(quantum.QuantumError):
                    quantum.compare(self.case["input"], self.result, changed)
        changed = copy.deepcopy(self.result)
        changed["ao_labels"].reverse()
        with self.assertRaisesRegex(quantum.QuantumError, "AO order"):
            quantum.compare(self.case["input"], self.result, changed)

    def test_inconsistent_density_and_nonconvergence(self):
        changed = copy.deepcopy(self.result)
        changed["values"]["P"] = [[1.0, 0.0], [0.0, 0.0]]
        report = quantum.compare(self.case["input"], self.result, changed)
        self.assertFalse(report["invariants"]["native"]["electron_trace"]["pass"])
        changed.pop("values")
        with self.assertRaises(quantum.QuantumError) as caught:
            quantum.compare(self.case["input"], self.result, changed | {"status": "NON_CONVERGENCE"})
        self.assertEqual(caught.exception.category, "NON_CONVERGENCE")

    def test_quantum_golden_integrity_and_independent_reference_identity(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            applicability = quantum.applicability(self.case)
            environment = {"lock_sha256": applicability["reference_lock_sha256"]}
            engine = {"id": "pyscf", "version": quantum.pyscf_reference.VERSION, "environment": environment,
                      "environment_sha256": harness.digest(environment)}
            pointer = harness.write_golden_artifact(root, self.case["id"], quantum.GOLDEN_SCHEMA,
                                                   applicability, {"base": self.result}, engine, "unit test")
            artifact = harness.load_golden_artifact(root, self.case["id"], quantum.GOLDEN_SCHEMA,
                                                    applicability, "pyscf", quantum.pyscf_reference.VERSION)
            self.assertNotIn("native", artifact)
            (root / "objects" / f"{pointer}.json").write_text("{}", encoding="utf-8")
            with self.assertRaises(harness.ArtifactCorrupt):
                harness.load_golden_artifact(root, self.case["id"], quantum.GOLDEN_SCHEMA, applicability,
                                             "pyscf", quantum.pyscf_reference.VERSION)

    def test_nonfinite_reference_fault_has_serializable_evidence(self):
        fault = copy.deepcopy(self.result)
        fault["values"]["electronic"] = float("nan")
        with patch.object(quantum.pyscf_reference, "calculate", return_value=fault):
            outcome = quantum.verify_case(Namespace(), self.case, "live", {}, {}, None, {})
        self.assertEqual(outcome["status"], "FAIL")
        self.assertIn("CONTRACT_INCOMPATIBILITY", outcome["failure_categories"])
        harness.canonical(outcome)

    def test_reference_runtime_and_contract_failures_are_distinct(self):
        for error, status, category in [
            (quantum.pyscf_reference.ReferenceUnavailable("could not load BLAS"),
             "BLOCKED", "REFERENCE_ENVIRONMENT_UNAVAILABLE"),
            (quantum.pyscf_reference.ReferenceContractError("AO order"),
             "FAIL", "CONTRACT_INCOMPATIBILITY"),
        ]:
            with patch.object(quantum.pyscf_reference, "calculate", side_effect=error):
                outcome = quantum.verify_case(Namespace(), self.case, "live", {}, {}, None, {})
            self.assertEqual(outcome["status"], status)
            self.assertEqual(outcome["failure_categories"], [category])


if __name__ == "__main__":
    unittest.main()
