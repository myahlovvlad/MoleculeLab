import copy
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import harness
import reference


def ethanol():
    return {
        "schema": "moleculelab.descriptors.v1",
        "status": "OK",
        "identity": {
            "atoms": [[6, 0, False, 3], [6, 0, False, 2], [8, 0, False, 1]],
            "bonds": [[0, 1, 1], [1, 2, 1]],
        },
        "values": {"MW": 46.069, "HBD": 1, "HBA": 1},
        "units": {"MW": "Da", "HBD": "count", "HBA": "count"},
    }


class HarnessTests(unittest.TestCase):
    def setUp(self):
        self.case = harness.load_cases()["DESC-001"]

    def test_identical_outputs_and_independent_invariants(self):
        self.assertEqual(harness.compare(self.case, ethanol(), ethanol())["status"], "PASS")
        actual = ethanol()
        actual["identity"]["atoms"][2][3] = 0
        result = harness.compare(self.case, actual, actual)
        self.assertEqual(result["status"], "FAIL")
        self.assertFalse(result["invariants"]["native"]["composition"])

    def test_different_numerical_output_fails(self):
        for key, bad in [("MW", 47.0), ("HBD", 2), ("HBA", 2)]:
            with self.subTest(key=key):
                actual = ethanol()
                actual["values"][key] = bad
                self.assertEqual(harness.compare(self.case, ethanol(), actual)["status"], "FAIL")

    def test_wrong_units_and_invalid_numbers_are_rejected(self):
        for replacement in [None, float("nan"), float("inf"), True, "46.069"]:
            with self.subTest(replacement=replacement):
                actual = ethanol()
                actual["values"]["MW"] = replacement
                with self.assertRaises(harness.VerificationError):
                    harness.compare(self.case, ethanol(), actual)
        for text in ('{"MW": NaN}', '{"MW": Infinity}', '{"MW": 1e999}'):
            with self.assertRaises(harness.VerificationError):
                harness.parse_json(text)
        actual = ethanol()
        actual["units"]["MW"] = "kg"
        with self.assertRaisesRegex(harness.VerificationError, "units"):
            harness.compare(self.case, ethanol(), actual)

    def test_modified_input_cannot_be_loaded(self):
        with tempfile.TemporaryDirectory() as directory:
            file = Path(directory) / "cases.json"
            data = json.loads(harness.CASES.read_bytes())
            data["cases"][0]["input"]["smiles"] = "CC"
            file.write_text(json.dumps(data), encoding="utf-8")
            with self.assertRaisesRegex(harness.VerificationError, "input SHA-256"):
                harness.load_cases(file)

    def test_golden_corruption_and_incompatible_parameters(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            engine = {"id": "rdkit", "version": reference.VERSION,
                      "environment": {"lock_sha256": harness.file_digest(reference.LOCK)}}
            engine["environment_sha256"] = harness.digest(engine["environment"])
            old_sha = harness.write_golden(root, self.case, ethanol(), engine, "initial")
            new_sha = harness.write_golden(root, self.case, ethanol(), engine, "requalification")
            self.assertTrue((root / "objects" / f"{old_sha}.json").is_file())
            self.assertNotEqual(old_sha, new_sha)
            self.assertEqual(harness.load_golden(root, self.case)["expected"], ethanol())
            changed = copy.deepcopy(self.case)
            changed["parameters"]["remove_hs"] = True
            with self.assertRaisesRegex(harness.VerificationError, "applicability"):
                harness.load_golden(root, changed)
            (root / "objects" / f"{new_sha}.json").write_bytes(b"{}")
            with self.assertRaisesRegex(harness.VerificationError, "checksum"):
                harness.load_golden(root, self.case)
            (root / "objects" / f"{new_sha}.json").unlink()
            with self.assertRaisesRegex(harness.ArtifactCorrupt, "missing or malformed"):
                harness.load_golden(root, self.case)

    def test_missing_reference_is_blocked(self):
        with patch.dict("sys.modules", {"rdkit": None}):
            with self.assertRaisesRegex(reference.ReferenceUnavailable, "RDKit"):
                reference.discover()

    def test_interrupted_golden_update_keeps_active_artifact(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            environment = {"lock_sha256": harness.file_digest(reference.LOCK)}
            engine = {"id": "rdkit", "version": reference.VERSION, "environment": environment,
                      "environment_sha256": harness.digest(environment)}
            sha = harness.write_golden(root, self.case, ethanol(), engine, "initial")
            real_write = harness.atomic_write

            def interrupted(path, value):
                if path.parent == root:
                    raise OSError("interrupted before publishing pointer")
                real_write(path, value)

            with patch.object(harness, "atomic_write", side_effect=interrupted):
                with self.assertRaisesRegex(OSError, "interrupted"):
                    harness.write_golden(root, self.case, ethanol(), engine, "requalification")
            self.assertEqual(harness.load_golden(root, self.case)["artifact_sha256"], sha)

    def test_unsupported_and_invalid_inputs_are_distinct(self):
        cases = harness.load_cases()
        for identifier, outcome in [("DESC-006", "INVALID_INPUT"), ("DESC-007", "UNSUPPORTED")]:
            case = cases[identifier]
            output = {"schema": "moleculelab.descriptors.v1", "status": outcome}
            self.assertEqual(harness.compare(case, output, output)["status"], "PASS")
            self.assertEqual(harness.compare(case, output, ethanol())["status"], "FAIL")


if __name__ == "__main__":
    unittest.main()
