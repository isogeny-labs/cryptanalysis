"""Regression tests for the exact claims in the research review."""

import unittest
from collections import Counter
from itertools import product

from algebra import (
    CRT,
    ProductCircuit,
    TaylorTable,
    dense_coefficients,
    direct_evaluate,
    evaluation_bound,
    horner,
    pack_signed,
    sign_orbits,
    signed_shell,
    unpack_signed,
)
from run import adaptive_trace


class CoverageTests(unittest.TestCase):
    def test_box_coverage_depends_on_weights(self):
        for weights, expected in [((1, 2, 3), (3, 6, 112)), ((1, 3, 9), (1, 13, 52))]:
            with self.subTest(weights=weights):
                counts = Counter()
                for arity in range(4):
                    counts.update(signed_shell(101, weights, arity))
                orbits = sign_orbits(101, counts)
                self.assertEqual(counts.total(), 27)
                self.assertEqual((counts[0], len(orbits), sum(m**2 for m in orbits.values())), expected)


class ReconstructionTests(unittest.TestCase):
    def test_coefficient_maximum_does_not_bound_evaluation(self):
        polynomial = {(0,): 1, (1,): 1, (2,): 1}
        self.assertEqual(direct_evaluate(polynomial, (1,)), 3)
        self.assertEqual(evaluation_bound(polynomial, (1,)), 3)

    def test_signed_endpoints_and_invalid_lift(self):
        too_small = CRT((2, 5))
        self.assertEqual(too_small.combine((-5, -5)), too_small.combine((5, 5)))
        with self.assertRaises(ValueError):
            too_small.signed((-5, -5), 5)
        crt = CRT((3, 4))
        self.assertEqual(crt.signed((-5, -5), 5), -5)
        self.assertEqual(crt.signed((5, 5), 5), 5)
        with self.assertRaises(ValueError):
            crt.signed((6, 6), 5)
        with self.assertRaises(ValueError):
            CRT((4, 6))

    def test_single_digit_modulus_is_too_small_for_packed_word(self):
        small = CRT((3, 5))
        first = pack_signed((-3, -3), 3)
        second = pack_signed((-2, -1), 3)
        self.assertNotEqual(first, second)
        self.assertEqual(first % small.modulus, second % small.modulus)
        full = CRT((7, 8))
        for lanes in product(range(-3, 4), repeat=2):
            word = pack_signed(lanes, 3)
            residue = full.combine(word % modulus for modulus in full.moduli)
            self.assertEqual(unpack_signed(residue, 2, 3), lanes)

    def test_composite_base_and_negative_query_coordinates(self):
        polynomial = {(0, 0): -12, (1, 2): 3, (3, 0): -2}
        table = TaylorTable(polynomial, (3, 4), bases=(4, 5))
        for point in product(range(-3, 4), range(-4, 5)):
            self.assertEqual(table.evaluate(point), direct_evaluate(polynomial, point))
        with self.assertRaises(ValueError):
            table.evaluate((4, 0))

    def test_changing_a_reply_changes_the_next_query(self):
        first = list(adaptive_trace(lambda point: point[0], (0,), (3,), 2))
        second = list(adaptive_trace(lambda point: point[0] + 1, (0,), (3,), 2))
        self.assertEqual(first[0][0], second[0][0])
        self.assertNotEqual(first[1][0], second[1][0])


class CircuitTests(unittest.TestCase):
    def test_repeated_roots_and_empty_product(self):
        factors = [(), (2,), (2, 2, 2, 2)]
        circuit = ProductCircuit.from_factors(factors, 17)
        for x in range(17):
            expected = (1, (x - 2) % 17, (x - 2) ** 4 % 17)
            self.assertEqual(circuit.evaluate(x), expected)
            self.assertEqual(tuple(horner(dense_coefficients(roots, 17), x, 17) for roots in factors), expected)
        self.assertEqual(circuit.operation_counts()["multiplications"], 2)


if __name__ == "__main__":
    unittest.main()
