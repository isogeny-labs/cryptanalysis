"""Zhang's known-order sphere search with an exact enumerating backend."""

import argparse
from dataclasses import dataclass
from functools import lru_cache
import json
from math import comb, gcd, isqrt
import re
import sys


class BudgetExhausted(RuntimeError):
    """The search ended before it could return a mathematical result."""


@dataclass
class WorkBudget:
    limit: int | None
    used: int = 0

    def step(self):
        if self.limit is not None and self.used >= self.limit:
            raise BudgetExhausted(f"search budget exhausted after {self.used} steps")
        self.used += 1


@dataclass(frozen=True)
class Curve:
    """Short Weierstrass curve over a known prime field of characteristic > 3."""

    p: int
    a: int
    b: int

    def contains(self, point):
        if point is None:
            return True
        x, y = point
        return (0 <= x < self.p and 0 <= y < self.p
                and (y * y - x**3 - self.a * x - self.b) % self.p == 0)

    def neg(self, point):
        return None if point is None else (point[0], -point[1] % self.p)

    def add(self, left, right):
        if left is None:
            return right
        if right is None:
            return left
        p = self.p
        x, y = left
        u, v = right
        if x == u:
            if (y + v) % p == 0:
                return None
            slope = (3 * x * x + self.a) * pow(2 * y, -1, p) % p
        else:
            slope = (v - y) * pow(u - x, -1, p) % p
        out_x = (slope * slope - x - u) % p
        return out_x, (slope * (x - out_x) - y) % p

    def mul(self, scalar, point):
        if scalar < 0:
            return self.mul(-scalar, self.neg(point))
        result = None
        while scalar:
            if scalar & 1:
                result = self.add(result, point)
            point = self.add(point, point)
            scalar >>= 1
        return result


def determinant(matrix, p):
    """Consume a square matrix by elimination over F_p."""
    result = 1
    for col in range(len(matrix)):
        pivot = next((row for row in range(col, len(matrix)) if matrix[row][col]), None)
        if pivot is None:
            return 0
        if pivot != col:
            matrix[pivot], matrix[col] = matrix[col], matrix[pivot]
            result = -result
        pivot_value = matrix[col][col]
        result = result * pivot_value % p
        inverse = pow(pivot_value, -1, p)
        for row in matrix[col + 1:]:
            factor = row[col] * inverse % p
            for j in range(col + 1, len(matrix)):
                row[j] = (row[j] - factor * matrix[col][j]) % p
    return result


class EllipticNet:
    """Rank-two net for admissible bases, using Zhang's Section 3 and 4.3."""

    def __init__(self, curve, base, target, budget):
        self.curve = curve
        self.bases = base, target
        self.budget = budget
        self.inv_z = pow(2 * base[1], -1, curve.p)
        self.value = lru_cache(maxsize=8192)(self._value)

    def _value(self, i, j):
        self.budget.step()
        p = self.curve.p
        if i == j == 0:
            return 0
        if max(abs(i), abs(j)) <= 4:
            return self._small_value(i, j)

        # Choose b by parity so W_b is either 1 or 2*y(P).
        bi, bj = i % 2, j % 2
        inverse = 1
        if bi == bj == 0:
            bi, inverse = 2, self.inv_z
        u, v = (i + bi) // 2, (j + bj) // 2
        s, t = (i - bi) // 2, (j - bj) // 2
        w = self.value
        return (w(u + 1, v) * w(u - 1, v) * w(s, t)**2
                - w(s + 1, t) * w(s - 1, t) * w(u, v)**2) * inverse % p

    def _small_value(self, i, j):
        # Confluent determinant (3.4), with rows ordered by base then jet degree.
        p = self.curve.p
        size = abs(i) + abs(j)
        poles = [0, *range(2, size + 1)]
        matrix = []
        factor = 1
        for index, (x, base_y), later in zip((i, j), self.bases, (abs(j), 0)):
            if index == 0:
                continue
            multiplicity = abs(index)
            y = base_y if index > 0 else -base_y
            z = 2 * y
            eta = [y % p]
            inverse = pow(z, -1, p)
            rhs = (0, 3 * x * x + self.curve.a, 3 * x, 1)
            for h in range(1, multiplicity):
                products = sum(eta[k] * eta[h - k] for k in range(1, h))
                eta.append((rhs[h] - products) * inverse % p)

            columns = []
            for pole in poles:
                x_degree = pole // 2 if pole % 2 == 0 else (pole - 3) // 2
                x_jet = [
                    comb(x_degree, h) * pow(x, x_degree - h, p) % p if h <= x_degree else 0
                    for h in range(multiplicity)
                ]
                if pole % 2:
                    columns.append([
                        sum(x_jet[k] * eta[h - k] for k in range(h + 1)) % p
                        for h in range(multiplicity)
                    ])
                else:
                    columns.append(x_jet)
            matrix.extend(map(list, zip(*columns)))

            jet_pairs = multiplicity * (multiplicity - 1) // 2
            factor = factor * pow(z, jet_pairs, p) % p
            if index < 0 and (multiplicity * (size + later)) % 2:
                factor = -factor

        if i * j > 0:
            x1, x2 = self.bases[0][0], self.bases[1][0]
            factor = factor * pow(x2 - x1, -abs(i * j), p) % p
        return determinant(matrix, p) * factor % p


class RelationWeight:
    """The one-step telescoped weight for v=(index,-1) and chain (0,r)."""

    def __init__(self, net, order):
        self.net = net
        self.order = order
        self.power = (order * order - 1) // 2
        self.cached_value = lru_cache(maxsize=4096)(self._value)

    def __call__(self, index):
        self.net.budget.step()
        return self.cached_value(index)

    def _value(self, index):
        w = self.net.value
        if w(index, -1):
            # W_{rv} is zero because r annihilates both bases.
            return 0
        p = self.net.curve.p
        regular_coordinate = -w(index + 1, -1) * w(index - 1, -1)
        return (self.order * pow(regular_coordinate, self.power, p)
                * w(self.order * index + 2, -self.order)) % p


def sphere_sum(weight, p, budget, base, center, dimension, squared_radius):
    """Sum over all integer vectors on the sphere, including unbalanced digits."""
    budget.step()
    if dimension == 0:
        return weight(center) if squared_radius == 0 else 0
    bound = isqrt(squared_radius)
    if dimension == 1:
        if bound**2 != squared_radius:
            return 0
        total = weight(center + bound)
        if bound:
            total += weight(center - bound)
        return total % p

    place = base ** (dimension - 1)
    return sum(
        sphere_sum(weight, p, budget, base, center + digit * place,
                   dimension - 1, squared_radius - digit**2)
        for digit in range(-bound, bound + 1)
    ) % p


def recover_witness(query, base, center, dimension, squared_radius):
    """Fix the top digit using a nonzero child sum, until no digits remain."""
    while dimension:
        dimension -= 1
        place = base**dimension
        bound = isqrt(squared_radius)
        for digit in range(-bound, bound + 1):
            child_center = center + digit * place
            child_radius = squared_radius - digit**2
            if query(child_center, dimension, child_radius):
                center, squared_radius = child_center, child_radius
                break
        else:
            raise ArithmeticError("nonzero sphere sum had no nonzero child")
    return center


def solve(curve, base, target, order, budget):
    """Solve in a known odd prime-order subgroup, with an optional work limit.

    The caller supplies a nonsingular curve over a prime field and a prime
    order. A returned None means the target is outside the generated subgroup.
    """
    if curve.p <= 3 or order <= 2 or order % 2 == 0 or gcd(curve.p, order) != 1:
        raise ValueError("need odd prime order coprime to a prime field of characteristic > 3")
    if base is None or not curve.contains(base) or not curve.contains(target):
        raise ValueError("invalid curve point")
    if curve.mul(order, base) is not None:
        raise ValueError("declared order does not annihilate the base")
    if target is None:
        return 0
    if target == base:
        return 1
    if target == curve.neg(base):
        return order - 1
    if curve.mul(order, target) is not None:
        return None

    # Section 4.2. The published profile supplies r so order finding is skipped.
    n = 3 + (curve.p - 1).bit_length()
    digits = 1 + isqrt(n - 1)
    radix = 2 ** (2 * ((n + 2 * digits - 1) // (2 * digits))) + 1
    if order <= 8 * digits * radix:
        point = None
        for scalar in range(order):
            budget.step()
            if point == target:
                return scalar
            point = curve.add(point, base)
        return None

    dimension, spacing = 0, 1
    while 8 * digits * spacing * radix <= order:
        dimension, spacing = dimension + 1, spacing * radix
    max_radius = digits * ((radix - 1) // 2)**2
    net = EllipticNet(curve, base, target, budget)
    weight = RelationWeight(net, order)

    def query(center, count, radius):
        return sphere_sum(weight, curve.p, budget, radix, center, count, radius)

    for amplitude in range((order + spacing - 1) // spacing + 1):
        center = amplitude * spacing
        for radius in range(max_radius + 1):
            if query(center, dimension, radius):
                scalar = recover_witness(query, radix, center, dimension, radius) % order
                if curve.mul(scalar, base) != target:
                    raise ArithmeticError("sphere witness failed scalar verification")
                return scalar
    return None


# SEC 2 v2, section 2.4.2. These match Curve Smash's protected target profile.
P256 = Curve(
    0xFFFFFFFF00000001000000000000000000000000FFFFFFFFFFFFFFFFFFFFFFFF,
    -3,
    0x5AC635D8AA3A93E7B3EBBD55769886BC651D06B0CC53B0F63BCE3C3E27D2604B,
)
P256_ORDER = 0xFFFFFFFF00000000FFFFFFFFFFFFFFFFBCE6FAADA7179E84F3B9CAC2FC632551
P256_GENERATOR = (
    0x6B17D1F2E12C4247F8BCE6E563A440F277037D812DEB33A0F4A13945D898C296,
    0x4FE342E2FE1A7F9B8EE7EB4A7C0F9E162BCE33576B315ECECBB6406837BF51F5,
)


def unique_keys(pairs):
    result = dict(pairs)
    if len(result) != len(pairs):
        raise ValueError("duplicate JSON key")
    return result


def decode_challenge(data):
    challenge = json.loads(data, object_pairs_hook=unique_keys)
    if not isinstance(challenge, dict) or challenge.keys() != {"Q"}:
        raise ValueError("expected an object containing only Q")
    point = challenge["Q"]
    if point is None:
        return None
    if not isinstance(point, dict) or point.keys() != {"x", "y"}:
        raise ValueError("expected null or an object with x and y")
    coordinates = point["x"], point["y"]
    if not all(isinstance(v, str) and re.fullmatch(r"[0-9a-f]{64}", v) for v in coordinates):
        raise ValueError("coordinates must be 64 lowercase hexadecimal digits")
    return tuple(int(v, 16) for v in coordinates)


def run_challenge(data, budget):
    point = decode_challenge(data)
    scalar = solve(P256, P256_GENERATOR, point, P256_ORDER, budget)
    if scalar is None:
        raise ValueError("target is outside the P-256 subgroup")
    return {"x": f"{scalar:064x}"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--max-work", type=int, default=100_000,
                        help="search steps before stopping, or 0 for unlimited")
    args = parser.parse_args()
    if args.max_work < 0:
        parser.error("--max-work must be nonnegative")
    try:
        answer = run_challenge(sys.stdin.buffer.read().decode("utf-8"),
                               WorkBudget(args.max_work or None))
    except BudgetExhausted as exc:
        print(exc, file=sys.stderr)
        return 3
    except ValueError as exc:
        print(exc, file=sys.stderr)
        return 2
    print(json.dumps(answer))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
