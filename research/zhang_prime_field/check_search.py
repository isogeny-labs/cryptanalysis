"""Known-answer and identity checks for the exact sphere search."""

import itertools
import json
from math import isqrt

from solver import (BudgetExhausted, Curve, EllipticNet, P256, P256_GENERATOR,
                    P256_ORDER, RelationWeight, WorkBudget, run_challenge,
                    solve, sphere_sum)


def require(condition, message):
    if not condition:
        raise AssertionError(message)


def expect_error(exception, run):
    try:
        run()
    except exception:
        return
    raise AssertionError(f"expected {exception.__name__}")


def toy_checks():
    curve = Curve(4001, -3, 9)
    generator, order = (0, 3), 4079
    squares = {value * value % curve.p for value in range(1, curve.p)}
    group_size = 1 + sum(
        int(rhs == 0) + 2 * int(rhs in squares)
        for x in range(curve.p)
        for rhs in [(x**3 + curve.a * x + curve.b) % curve.p]
    )
    require(group_size == order and all(order % d for d in range(2, isqrt(order) + 1)),
            "toy curve must have the stated prime order")

    multiples = [None]
    for _ in range(29):
        multiples.append(curve.add(multiples[-1], generator))
    target = multiples[7]
    budget = WorkBudget(40_000)
    net = EllipticNet(curve, generator, target, budget)
    x, y = generator
    require(net.value(2, 0) == 2 * y, "W(2,0) normalization")
    require(net.value(1, 1) == 1, "W(1,1) normalization")
    psi3 = 3*x**4 + 6*curve.a*x*x + 12*curve.b*x - curve.a**2
    require(net.value(3, 0) == psi3 % curve.p, "division polynomial psi3")
    support_checks = 0
    for i, j in itertools.product(range(-12, 13), repeat=2):
        value = net.value(i, j)
        require((value == 0) == ((i + 7*j) % order == 0), "rank-two net support")
        require((net.value(-i, -j) + value) % curve.p == 0, "rank-two net oddness")
        support_checks += 1

    weight = RelationWeight(net, order)
    for index in range(-12, 21):
        require(bool(weight(index)) == (index == 7), "regularized gate support")
    samples = [(7, 1), (21, 1), (order - 7, -1)]
    for scalar, sign in samples:
        point = multiples[scalar] if sign > 0 else curve.neg(multiples[order - scalar])
        search_budget = WorkBudget(40_000)
        require(solve(curve, generator, point, order, search_budget) == scalar,
                f"toy recovery at {scalar}")
        require(search_budget.used > 0, "the nontrivial target must exercise the search")

    # Compare a sphere with duplicate scalar representations against an independent box.
    small_p, base, center, dimension, radius = 101, 3, 5, 3, 9
    test_weight = lambda index: (index**2 + 2*index + 13) % small_p
    expected = sum(
        test_weight(center + x + base*y + base**2*z)
        for x, y, z in itertools.product(range(-3, 4), repeat=3)
        if x*x + y*y + z*z == radius
    ) % small_p
    actual = sphere_sum(test_weight, small_p, WorkBudget(500), base, center, dimension, radius)
    require(actual == expected, "sphere enumeration")
    return {"order": order, "recovered": [scalar for scalar, _ in samples],
            "rank_two_support_checks": support_checks, "gate_checks": 33}


def production_checks():
    # P-256 point generated independently with OpenSSL from the fixture scalar 65537.
    target = {
        "x": "1a32b7207dface203fdee0ce2a4c7e1d33d4003d227b23a5404751a0106a9bb7",
        "y": "5b09abf820d0206b43e965bfc80eaed843f80e06c545a705f400133a6c55bce4",
    }
    fixture = json.dumps({"Q": target})
    budget = WorkBudget(100_000)
    require(run_challenge(fixture, budget) == {"x": f"{65537:064x}"},
            "nontrivial P-256 known answer")
    expect_error(BudgetExhausted, lambda: run_challenge(fixture, WorkBudget(0)))

    for point, scalar in [(None, 0), (P256_GENERATOR, 1),
                          (P256.neg(P256_GENERATOR), P256_ORDER - 1)]:
        encoded = None if point is None else dict(zip(("x", "y"), (f"{v:064x}" for v in point)))
        payload = json.dumps({"Q": encoded})
        require(run_challenge(payload, WorkBudget(0)) == {"x": f"{scalar:064x}"},
                f"P-256 boundary scalar {scalar}")
    invalid_payloads = [
        '{"Q": null, "Q": null}',
        '{"Q": null, "extra": null}',
        json.dumps({"Q": dict(target, x=target["x"].upper())}),
        json.dumps({"Q": dict(target, x=f"{P256.p:064x}")}),
        json.dumps({"Q": dict(target, y="0" * 64)}),
    ]
    for payload in invalid_payloads:
        expect_error(ValueError, lambda: run_challenge(payload, WorkBudget(0)))
    return {"known_answer": 65537, "budget_steps": budget.used, "boundary_vectors": 3,
            "invalid_encodings": len(invalid_payloads), "budget_exhaustion": "checked"}
