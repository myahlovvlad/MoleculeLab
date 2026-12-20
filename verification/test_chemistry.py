import copy
import unittest

import harness
from test_harness import ethanol


class ExtendedDescriptorTests(unittest.TestCase):
    def test_phase_one_artifacts_remain_applicable(self):
        cases = harness.load_cases()
        for index in range(1, 8):
            identifier = f"DESC-{index:03}"
            self.assertEqual(harness.load_golden(harness.GOLDEN, cases[identifier])["expected"]["schema"],
                             "moleculelab.descriptors.v1")

    def test_new_cases_validate_charges_and_finite_comparison(self):
        case = harness.load_cases()["DESC-008"]
        result = ethanol()
        result["schema"] = case["output_schema"]
        result["identity"]["tetrahedral"] = []
        result["units"] = case["units"]
        result["values"] = {"MW": 58.124, "HBD": 0, "HBA": 0, "FormalCharge": 0,
                            "HeavyAtoms": 4, "TPSA": 0.0, "CrippenLogP": 1.8064, "CycleRank": 0}
        result["identity"]["atoms"] = [[6, 0, False, 3], [6, 0, False, 2],
                                       [6, 0, False, 2], [6, 0, False, 3]]
        result["identity"]["bonds"] = [[0, 1, 1], [1, 2, 1], [2, 3, 1]]
        self.assertEqual(harness.compare(case, result, result)["status"], "PASS")
        for key, invalid in [("HeavyAtoms", 3), ("FormalCharge", -1), ("CrippenLogP", 2.0),
                             ("TPSA", 0.003), ("CycleRank", 1)]:
            with self.subTest(key=key):
                changed = copy.deepcopy(result)
                changed["values"][key] = invalid
                self.assertEqual(harness.compare(case, result, changed)["status"], "FAIL")
        changed = copy.deepcopy(result)
        changed["identity"]["tetrahedral"] = [[1, 1]]
        self.assertEqual(harness.compare(case, changed, changed)["status"], "FAIL")
        extreme = copy.deepcopy(result)
        extreme["values"]["CrippenLogP"] = 1e308
        changed = copy.deepcopy(extreme)
        changed["values"]["CrippenLogP"] = -1e308
        with self.assertRaisesRegex(harness.VerificationError, "Nonfinite CrippenLogP"):
            harness.compare(case, extreme, changed)

    def test_tolerance_types_are_explicit(self):
        for tolerances in ({"HeavyAtoms": {"exact": "false"}},
                           {"TPSA": {"absolute": True, "relative": 0}}):
            with self.assertRaisesRegex(harness.VerificationError, "tolerance"):
                harness.validate_tolerances(tolerances)

    def test_stereochemistry_is_structured_and_case_specific(self):
        cases = harness.load_cases()
        left = cases["DESC-015"]["tetrahedral"]
        right = cases["DESC-016"]["tetrahedral"]
        self.assertEqual(len(left), 1)
        self.assertEqual(right, [[left[0][0], -left[0][1]]])


if __name__ == "__main__":
    unittest.main()
