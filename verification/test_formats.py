import copy
import unittest

import formats


def graph():
    return {
        "atoms": [
            {"element": 6, "formal_charge": 0, "isotope": 13, "hydrogens": 3},
            {"element": 6, "formal_charge": 0, "isotope": 0, "hydrogens": 0},
            {"element": 9, "formal_charge": 0, "isotope": 0, "hydrogens": 0},
            {"element": 17, "formal_charge": 0, "isotope": 0, "hydrogens": 0},
            {"element": 8, "formal_charge": -1, "isotope": 0, "hydrogens": 0},
        ],
        "bonds": [[0, 1, 1], [1, 2, 1], [1, 3, 1], [1, 4, 1]],
        "tetrahedral": {"1": "CCW"},
        "atom_maps": None,
        "coordinates": None,
        "coordinate_unit": None,
    }


class FormatComparisonTests(unittest.TestCase):
    def setUp(self):
        self.case = {
            "format": "smiles",
            "fields": ["formal_charge", "isotope", "hydrogens", "bonds", "tetrahedral"],
            "coordinate_tolerance_angstrom": None,
        }

    def test_tetrahedral_parity_follows_graph_mapping(self):
        expected = graph()
        actual = copy.deepcopy(expected)
        # Swap F and Cl and reverse the parity relative to indexed neighbors.
        actual["atoms"][2], actual["atoms"][3] = actual["atoms"][3], actual["atoms"][2]
        actual["tetrahedral"]["1"] = "CW"
        checks = formats.compare_graph(self.case, expected, actual)
        self.assertEqual(checks["status"], "PASS")
        self.assertEqual(checks["atom_mapping"], [0, 1, 3, 2, 4])

    def test_dropped_or_inverted_tetrahedral_configuration_fails(self):
        expected = graph()
        for wrong in ({}, {"1": "CW"}):
            with self.subTest(tetrahedral=wrong):
                actual = copy.deepcopy(expected)
                actual["tetrahedral"] = wrong
                checks = formats.compare_graph(self.case, expected, actual)
                self.assertEqual(checks["status"], "FAIL")
                self.assertEqual(checks["failure"], "STEREOCHEMISTRY_DISAGREEMENT")

    def test_changed_charge_and_isotope_fail_identity(self):
        for field, atom, wrong in (("formal_charge", 4, 0), ("isotope", 0, 12)):
            with self.subTest(field=field):
                actual = graph()
                actual["atoms"][atom][field] = wrong
                checks = formats.compare_graph(self.case, graph(), actual)
                self.assertEqual(checks["status"], "FAIL")
                self.assertEqual(checks["failure"], "IDENTITY_DISAGREEMENT")

    def test_xyz_omits_explicit_topology_and_rejects_wrong_units(self):
        expected = graph() | {
            "coordinates": [[0.123456, -1.2, 0.0]] * 5, "coordinate_unit": "angstrom",
            "bonds": [],
        }
        actual = expected | {"bonds": [[0, 1, 1]]}
        case = self.case | {"format": "xyz", "fields": [], "coordinate_tolerance_angstrom": 0.0000005}
        self.assertEqual(formats.compare_graph(case, expected, actual)["status"], "PASS")
        self.assertEqual(
            formats.compare_graph(case, expected, actual | {"coordinate_unit": "bohr"})["failure"],
            "COORDINATE_UNITS_DISAGREEMENT",
        )

    def test_nonfinite_or_rounded_coordinates_fail_precision_contract(self):
        expected = graph() | {"coordinates": [[0.123456, -1.2, 0.0]] * 5, "coordinate_unit": "angstrom"}
        case = self.case | {"format": "xyz", "fields": [], "coordinate_tolerance_angstrom": 0.0000005}
        for wrong in (float("nan"), 0.12346):
            with self.subTest(value=wrong):
                actual = copy.deepcopy(expected)
                actual["coordinates"][0][0] = wrong
                self.assertEqual(formats.compare_graph(case, expected, actual)["status"], "FAIL")


if __name__ == "__main__":
    unittest.main()
