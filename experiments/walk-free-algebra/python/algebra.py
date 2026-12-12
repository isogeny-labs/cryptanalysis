"""Reference routines for the signed-shell and polynomial experiments."""

from collections import Counter
from dataclasses import dataclass
from functools import cache
from itertools import combinations, product
from math import comb, gcd, prod


def signed_shell(order, weights, arity):
    """Count images of vectors with exactly arity nonzero ±1 entries."""
    counts = Counter()
    for support in combinations(weights, arity):
        for signs in product((-1, 1), repeat=arity):
            counts[sum(sign * weight for sign, weight in zip(signs, support)) % order] += 1
    return counts


def sign_orbits(order, counts):
    orbits = Counter()
    for point, multiplicity in counts.items():
        if point:
            orbits[min(point, order - point)] += multiplicity
    return orbits


def monomial(point, exponent):
    return prod(x**degree for x, degree in zip(point, exponent))


def direct_evaluate(polynomial, point):
    return sum(coefficient * monomial(point, exponent) for exponent, coefficient in polynomial.items())


def evaluation_bound(polynomial, radii):
    return sum(abs(coefficient) * monomial(radii, exponent) for exponent, coefficient in polynomial.items())


class CRT:
    def __init__(self, moduli):
        self.moduli = tuple(moduli)
        if not self.moduli:
            raise ValueError("CRT requires at least one modulus")
        self.modulus = prod(self.moduli)
        self.weights = []
        for modulus in self.moduli:
            cofactor = self.modulus // modulus if modulus > 1 else 0
            if modulus <= 1 or gcd(cofactor, modulus) != 1:
                raise ValueError("CRT moduli must be pairwise coprime and greater than one")
            self.weights.append(cofactor * pow(cofactor, -1, modulus))

    def combine(self, residues):
        return sum(weight * value for weight, value in zip(self.weights, residues, strict=True)) % self.modulus

    def signed(self, residues, bound):
        if bound < 0 or self.modulus <= 2 * bound:
            raise ValueError("CRT modulus must exceed twice the signed bound")
        value = (self.combine(residues) + bound) % self.modulus - bound
        if value > bound:
            raise ValueError("CRT residue has no integer lift within the signed bound")
        return value


def pack_signed(values, bound):
    radix = max(2, 2 * bound + 1)
    word = 0
    for value in reversed(values):
        if abs(value) > bound:
            raise ValueError("value falls outside the digit range")
        word = word * radix + value + bound
    return word


def unpack_signed(word, count, bound):
    radix = max(2, 2 * bound + 1)
    if not 0 <= word < radix**count:
        raise ValueError("word falls outside the packed range")
    values = []
    for _ in range(count):
        word, digit = divmod(word, radix)
        if digit > 2 * bound:
            raise ValueError("digit falls outside the signed range")
        values.append(digit - bound)
    return tuple(values)


class TaylorTable:
    """Evaluate unseen integer points in a box using modular Hasse coefficients."""

    def __init__(self, polynomial, radii, bases=(2, 3, 5)):
        self.radii = tuple(radii)
        self.bases = tuple(bases)
        base_product = CRT(self.bases).modulus
        self.bound = evaluation_bound(polynomial, self.radii)
        self.precision = 1
        while base_product**self.precision <= 2 * self.bound:
            self.precision += 1
        self.crt = CRT(base**self.precision for base in self.bases)

        derivatives = {}
        for exponent, coefficient in polynomial.items():
            for alpha in product(*(range(degree + 1) for degree in exponent)):
                if sum(alpha) < self.precision:
                    reduced = tuple(degree - order for degree, order in zip(exponent, alpha))
                    factor = prod(comb(degree, order) for degree, order in zip(exponent, alpha))
                    derivatives.setdefault(alpha, {})[reduced] = coefficient * factor
        self.orders = tuple(sorted(derivatives))
        self.tables = []
        for base, modulus in zip(self.bases, self.crt.moduli):
            table = {}
            for center in product(range(base), repeat=len(self.radii)):
                table[center] = tuple(direct_evaluate(derivatives[alpha], center) % modulus for alpha in self.orders)
            self.tables.append(table)

    def evaluate(self, point):
        if len(point) != len(self.radii) or any(abs(x) > r for x, r in zip(point, self.radii)):
            raise ValueError("point falls outside the table's reconstruction box")
        residues = []
        for base, modulus, table in zip(self.bases, self.crt.moduli, self.tables):
            center = tuple(x % base for x in point)
            increment = tuple(x - y for x, y in zip(point, center))
            residues.append(sum(c * monomial(increment, a) for c, a in zip(table[center], self.orders)) % modulus)
        return self.crt.signed(residues, self.bound)

    def representation(self):
        return {
            "radii": self.radii,
            "bases": self.bases,
            "precision": self.precision,
            "bound": self.bound,
            "orders": self.orders,
            "tables": [list(table.items()) for table in self.tables],
        }


def dense_coefficients(roots, modulus):
    coefficients = [1]
    for root in roots:
        expanded = [0] * (len(coefficients) + 1)
        for i, coefficient in enumerate(coefficients):
            expanded[i] = (expanded[i] - root * coefficient) % modulus
            expanded[i + 1] = (expanded[i + 1] + coefficient) % modulus
        coefficients = expanded
    return coefficients


def horner(coefficients, value, modulus):
    result = coefficients[-1]
    for index in range(len(coefficients) - 2, -1, -1):
        result = (result * value + coefficients[index]) % modulus
    return result


@dataclass(frozen=True)
class ProductCircuit:
    modulus: int
    nodes: tuple
    outputs: tuple

    @classmethod
    def from_factors(cls, factors, modulus):
        nodes = []

        @cache
        def add_node(kind, a, b):
            nodes.append((kind, a, b))
            return len(nodes) - 1

        @cache
        def build(roots):
            if not roots:
                return add_node("one", 0, 0)
            if len(roots) == 1:
                return add_node("factor", roots[0], 0)
            mid = len(roots) // 2
            return add_node("multiply", build(roots[:mid]), build(roots[mid:]))

        outputs = tuple(build(tuple(root % modulus for root in roots)) for roots in factors)
        return cls(modulus, tuple(nodes), outputs)

    def evaluate(self, value):
        live = []
        for kind, a, b in self.nodes:
            if kind == "factor":
                result = value - a
            elif kind == "multiply":
                result = live[a] * live[b]
            else:
                result = 1
            live.append(result % self.modulus)
        return tuple(live[i] for i in self.outputs)

    def operation_counts(self):
        depths = []
        for kind, a, b in self.nodes:
            depths.append(1 + max(depths[a], depths[b]) if kind == "multiply" else 0)
        return {
            "factor_subtractions": sum(kind == "factor" for kind, _, _ in self.nodes),
            "multiplications": sum(kind == "multiply" for kind, _, _ in self.nodes),
            "multiplicative_depth": max((depths[i] for i in self.outputs), default=0),
            "retained_value_slots": len(self.nodes),
        }
