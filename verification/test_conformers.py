import unittest

import conformers
from harness import VerificationError


class ConformerChecks(unittest.TestCase):
    def setUp(self):
        self.topology = {"atoms": [[8, 0, 0], [1, 0, 0], [1, 0, 0]],
                         "bonds": [[0, 1, 1], [0, 2, 1]]}
        self.sample = self.topology | {
            "coordinates": [[0.0, 0.0, 0.0], [0.96, 0.0, 0.0], [-0.24, 0.93, 0.0]]
        }

    def test_rejects_changed_atom_order_or_connectivity(self):
        for mutation in ({"atoms": [[1, 0, 0], [8, 0, 0], [1, 0, 0]]},
                         {"bonds": [[0, 1, 1], [1, 2, 1]]}):
            with self.subTest(mutation=mutation), self.assertRaisesRegex(VerificationError, "topology"):
                conformers.measure_geometry(self.sample | mutation, self.topology)

    def test_rejects_missing_coordinates_nonfinite_coordinates_and_clashes(self):
        for positions, message in (
            ([[0.0, 0.0, 0.0]], "dimensions"),
            ([[0.0, 0.0], [0.96, 0.0], [-0.24, 0.93]], "dimensions"),
            ([[0.0, 0.0, float("nan")], [0.96, 0.0, 0.0], [-0.24, 0.93, 0.0]], "nonfinite"),
            ([[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [-0.24, 0.93, 0.0]], "bond length"),
            ([[0.0, 0.0, 0.0], [0.96, 0.0, 0.0], [0.96, 0.01, 0.0]], "nonbonded"),
        ):
            with self.subTest(message=message), self.assertRaisesRegex(VerificationError, message):
                conformers.measure_geometry(self.sample | {"coordinates": positions}, self.topology)

    def test_plausible_geometry_reports_distances_in_angstroms(self):
        measured = conformers.measure_geometry(self.sample, self.topology)
        self.assertAlmostEqual(measured["shortest_bond_A"], 0.96)
        self.assertAlmostEqual(measured["shortest_nonbonded_A"], 1.5181897115)

    def test_torsion_comparison_wraps_at_180_degrees(self):
        self.assertAlmostEqual(conformers.torsion_spread([-179.0, 179.0]), 2.0)
        self.assertAlmostEqual(conformers.torsion_spread([-179.0, 60.0, 179.0]), 121.0)
