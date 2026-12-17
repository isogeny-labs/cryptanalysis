"""Known answers for the prime-field Tate and quadratic Gaussian evaluators."""

from fractions import Fraction as F
from itertools import product
import json
from pathlib import Path
import sys

candidate = Path(__file__).resolve().parent
sys.path.insert(0, str(candidate / "files" if (candidate / "files").is_dir() else candidate))

from check_search import production_checks, toy_checks
from gaussian import Lattice, linear_gaussian, norm, quadratic_gaussian
from tate import Series, TateFamily


def check(condition, description):
    if not condition:
        raise AssertionError(description)


def tate_checks():
    p = 4001
    a, b = -3, 9
    first = (0, 3)
    slope = a * pow(6, -1, p) % p
    x2 = slope**2 % p
    second = x2, (-slope*x2-3) % p
    family = TateFamily(p, (0, 0, 0, a, b), (first, second), 18)
    check(family.s.coeffs[1] == p-1, "Tate uniformizer sign")
    check(family.s.compose(family.t_of_s) == family.t, "Tate parameter reversion")

    count = 0
    for signs in product((0, 1), repeat=2):
        branch = family.branch(signs)
        for column in range(2):
            x = family.abscissas[column]
            y = family.ordinates[column][signs[column]]
            s = family.s
            check(y*y+(1-s)*x*y == x**3+a*s*x+s+(b-1)*s*s, "lifted ordinate")
            index = (2, 0) if column == 0 else (0, 2)
            check(branch.net(index) == 2*y+(1-s)*x, "net normalization")
            count += 2
        for i, j in ((-2, 1), (0, 0), (1, -1), (3, 2)):
            q = branch.quotient(3, (i, j))
            check(q * branch.net((i, j)) == branch.net((3*i, 3*j)), "regular quotient")
            count += 1
        check(branch.quotient(3, (0, 0)) == 3, "regular quotient at theta zero")
        count += 1

    check(family.specialize(lambda branch: branch.net((2, 0)), 0, 2) == 6,
          "specialization of W(2,0)")
    check(family.specialize(lambda branch: branch.quotient(3, (1, 0)), 0, 6) == -a*a % p,
          "specialization of psi3 at x=0")

    p256 = 0xFFFFFFFF00000001000000000000000000000000FFFFFFFFFFFFFFFFFFFFFFFF
    b256 = 0x5AC635D8AA3A93E7B3EBBD55769886BC651D06B0CC53B0F63BCE3C3E27D2604B
    px = 0x6B17D1F2E12C4247F8BCE6E563A440F277037D812DEB33A0F4A13945D898C296
    py = 0x4FE342E2FE1A7F9B8EE7EB4A7C0F9E162BCE33576B315ECECBB6406837BF51F5
    full_field = TateFamily(p256, (0, 0, 0, -3, b256), ((px, py),), 10)
    check(full_field.specialize(lambda branch: branch.net((2,)), 1, 8) == 2*py % p256,
          "P-256 cleared specialization")
    polynomials = [Series(101, 13, range(a, a+13)) for a in (100, 97)]
    expected = [sum(polynomials[0].coeffs[j]*polynomials[1].coeffs[i-j]
                    for j in range(i+1)) % 101 for i in range(13)]
    check((polynomials[0]*polynomials[1]).coeffs == tuple(expected), "packed convolution")
    return {"branch_checks": count, "specializations": 3, "p256_precision": 10}


def gaussian_checks():
    metric = ((4, 3), (3, 5))
    lattice = Lattice(metric)
    check(isinstance(lattice.inverse_norm, F), "exact inversion of an integer metric")
    offsets = ((F(1, 2), F(1, 2)), (F(13, 3), F(-17, 5)), (F(-1, 4), F(13, 4)))
    for x, y in offsets:
        expected = [(norm(metric, (x+i, y+j)), (x+i, y+j))
                    for i, j in product(range(-12, 13), repeat=2)]
        minimum = min(d for d, _ in expected)
        distance, closest = lattice.shortest_with_ties((x, y))
        check(distance == minimum and set(closest) == {z for d, z in expected if d == minimum},
              "exact translated Voronoi nearest points")

    line = Lattice(((F(13, 17),),))
    real, imag = linear_gaussian(line, (F(1, 2),), (F(1, 2),), 28)
    check(abs(real)+abs(imag) < F(1, 1 << 28), "doubling with tied complex cancellation")

    # Independent 75-digit mpmath sum over -23..23. The omitted real mass
    # is bounded by a geometric tail below 10**-500 for this input.
    ref_x = F("0.043335226407907015590212861313771528035569669582934094281471")
    ref_y = F("0.043325872171015252086369747271479354320779922877040151139968")
    real, imag = quadratic_gaussian(((F(8),),), (F(1, 3),), ((F(2, 9),),),
                                    (F(-3, 10),), F(1, 8), bits=28)
    check((real-ref_x)**2+(imag-ref_y)**2 < F(1, 1 << 56), "quadratic-phase Gram recursion")
    return {"voronoi_cases": len(offsets), "quadratic_accuracy_bits": 28,
            "closest_vector_tie_cancellation": True}


if __name__ == "__main__":
    json.load(sys.stdin)
    print(json.dumps({"tate": tate_checks(), "gaussian": gaussian_checks(),
                      "toy_search": toy_checks(), "p256_search": production_checks()}))
