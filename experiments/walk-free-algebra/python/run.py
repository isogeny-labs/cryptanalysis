"""Run deterministic algebra checks and optional local time and memory measurements."""

import argparse
import json
import platform
import tracemalloc
from dataclasses import asdict
from functools import partial
from hashlib import sha256
from itertools import accumulate, pairwise, product
from math import comb
from pathlib import Path
from random import Random
from statistics import median
from time import perf_counter_ns

from algebra import (
    CRT,
    ProductCircuit,
    TaylorTable,
    dense_coefficients,
    direct_evaluate,
    horner,
    pack_signed,
    sign_orbits,
    signed_shell,
    unpack_signed,
)


def json_bytes(data):
    return json.dumps(data, separators=(",", ":"), sort_keys=True).encode("ascii")


def shell_sweep(seed):
    rng = Random(seed)
    rows = []
    for order in (101, 1009, 8191):
        size = 10
        families = {
            "consecutive": list(range(1, size + 1)),
            "ternary": [3**i for i in range(size)],
            **{f"uniform_{i}": rng.sample(range(1, order), size) for i in range(8)},
        }
        for family, weights in families.items():
            covered = set()
            for arity in range(1, 6):
                counts = signed_shell(order, weights, arity)
                orbits = sign_orbits(order, counts)
                formal = 2**arity * comb(size, arity)
                affine_count = formal - counts[0]
                energy = sum(m**2 for m in orbits.values())
                assert counts.total() == formal
                assert sum(1 for point in counts if point) == 2 * len(orbits)
                assert affine_count**2 <= energy * len(orbits)
                new = orbits.keys() - covered
                covered.update(orbits)
                rows.append({
                    "order": order,
                    "family": family,
                    "weights": weights,
                    "arity": arity,
                    "formal_vectors": formal,
                    "identity_vectors": counts[0],
                    "distinct_orbits": len(orbits),
                    "orbit_energy": energy,
                    "max_orbit_multiplicity": max(orbits.values(), default=0),
                    "new_orbits": len(new),
                    "cumulative_orbits": len(covered),
                })
    return rows


def random_polynomial(rng, dimension):
    return {exponent: rng.randint(-9, 9) for exponent in product(range(3), repeat=dimension)}


def adaptive_trace(evaluate, start, radii, count):
    point = start
    for step in range(count):
        value = evaluate(point)
        yield point, value
        point = tuple((x + value + step) % (2 * r + 1) - r for x, r in zip(point, radii))


def taylor_checks(seed):
    rng = Random(seed)
    rows = []
    for dimension in (1, 2, 3):
        radii = (9,) * dimension
        counts = {"fixed_queries": 0, "adaptive_queries": 0, "packed_words": 0, "modular_congruences": 0}
        for index in range(12):
            polynomial = random_polynomial(rng, dimension)
            evaluate = partial(direct_evaluate, polynomial)
            bases = (2, 3, 5) if index % 2 else (4, 3, 5)
            table = TaylorTable(polynomial, radii, bases=bases)
            points = [tuple(rng.randint(-r, r) for r in radii) for _ in range(32)]
            values = [evaluate(point) for point in points]
            assert values == [table.evaluate(point) for point in points]
            counts["fixed_queries"] += len(points)
            for point, value in zip(points, values):
                for base, modulus, entries in zip(bases, table.crt.moduli, table.tables):
                    center = tuple(x % base for x in point)
                    increment = tuple(x - u for x, u in zip(point, center))
                    truncated = direct_evaluate(dict(zip(table.orders, entries[center])), increment)
                    assert (value - truncated) % modulus == 0
                    counts["modular_congruences"] += 1
            expected = list(adaptive_trace(evaluate, points[0], radii, 16))
            observed = list(adaptive_trace(table.evaluate, points[0], radii, 16))
            assert expected == observed
            counts["adaptive_queries"] += len(expected)

            width = 4
            radix = max(2, 2 * table.bound + 1)
            power = 1
            while 30**power < radix**width:
                power += 1
            packed_crt = CRT(base**power for base in (2, 3, 5))
            for start in range(0, len(values), width):
                lanes = tuple(values[start : start + width])
                packed = pack_signed(lanes, table.bound)
                residues = [
                    sum((value + table.bound) * pow(radix, i, modulus) for i, value in enumerate(lanes)) % modulus
                    for modulus in packed_crt.moduli
                ]
                assert packed_crt.combine(residues) == packed
                assert unpack_signed(packed, width, table.bound) == lanes
                counts["packed_words"] += 1
        rows.append({"variables": dimension, "polynomials": 12, **counts})
    return rows


def circuit_checks():
    modulus = 257
    degrees = (4, 8, 16, 32, 64)
    cases = {
        "nested": [tuple(range(degree)) for degree in degrees],
        "disjoint": [tuple(range(start, stop)) for start, stop in pairwise(accumulate(degrees, initial=0))],
        "repeated_block": [(0, 1, 2, 3) * (degree // 4) for degree in degrees],
    }
    rows = []
    for family, factors in cases.items():
        dense = [dense_coefficients(roots, modulus) for roots in factors]
        circuit = ProductCircuit.from_factors(factors, modulus)
        for x in range(modulus):
            assert circuit.evaluate(x) == tuple(horner(coefficients, x, modulus) for coefficients in dense)
        rows.append({
            "family": family,
            "degrees": degrees,
            "field_size": modulus,
            "checked_outputs": modulus * len(degrees),
            "distinct_roots_per_output": [len(set(roots)) for roots in factors],
            "dense_coefficient_slots": sum(degree + 1 for degree in degrees),
            "dense_horner_multiplications": sum(degrees),
            "dense_horner_depth": max(degrees),
            "dense_model_bytes": len(json_bytes({"modulus": modulus, "coefficients": dense})),
            "circuit_model_bytes": len(json_bytes(asdict(circuit))),
            **circuit.operation_counts(),
        })
    return rows


def measure(operation, samples=5):
    times = []
    for _ in range(samples):
        start = perf_counter_ns()
        result = operation()
        times.append(perf_counter_ns() - start)
        del result
    tracemalloc.start()
    try:
        result = operation()
        _, peak = tracemalloc.get_traced_memory()
    finally:
        tracemalloc.stop()
    return {"median_ns": median(times), "python_peak_bytes": peak, "samples_ns": times}, result


def benchmark(seed):
    rng = Random(seed)
    timing = {"python": platform.python_version(), "machine": platform.machine(), "taylor": [], "batch": []}
    for dimension in (1, 2, 3):
        radii = (9,) * dimension
        polynomial = random_polynomial(rng, dimension)
        points = [tuple(rng.randint(-r, r) for r in radii) for _ in range(640)]
        build, table = measure(lambda: TaylorTable(polynomial, radii))
        assert all(direct_evaluate(polynomial, point) == table.evaluate(point) for point in points)
        direct, expected = measure(lambda: sum(direct_evaluate(polynomial, point) for point in points))
        warm, observed = measure(lambda: sum(table.evaluate(point) for point in points))
        assert expected == observed
        timing["taylor"].append({
            "variables": dimension,
            "queries": len(points),
            "workload_sha256": sha256(json_bytes({"coefficients": list(polynomial.items()), "points": points})).hexdigest(),
            "direct": direct,
            "table_preprocessing": build,
            "warm_table": warm,
            "direct_model_bytes": len(json_bytes({"radii": radii, "coefficients": list(polynomial.items())})),
            "table_model_bytes": len(json_bytes(table.representation())),
            "table_centers": sum(len(entries) for entries in table.tables),
            "table_orders_per_center": len(table.orders),
        })

    polynomial = {(0,): -7, (1,): 2, (2,): 5, (4,): -1}
    for size in (512, 2048, 8192):
        def points():
            for index in range(size):
                yield ((73 * index) % 503 - 251,)

        def values():
            return (direct_evaluate(polynomial, point) for point in points())

        materialized, materialized_sum = measure(lambda: sum(list(values())))
        streamed, streamed_sum = measure(lambda: sum(values()))
        assert materialized_sum == streamed_sum
        timing["batch"].append({
            "points": size,
            "workload_sha256": sha256(json_bytes({"coefficients": list(polynomial.items()), "points": list(points())})).hexdigest(),
            "materialized": materialized,
            "streamed": streamed,
        })
    return timing


def write_json(path, data):
    path.write_text(json.dumps(data, sort_keys=True, indent=2) + "\n", encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--seed", type=int, default=24719)
    parser.add_argument("--results", type=Path, help="write deterministic results to this JSON file")
    parser.add_argument("--timings", type=Path, help="run wall time and allocation checks and write this JSON file")
    args = parser.parse_args()
    results = {
        "seed": args.seed,
        "signed_shells": shell_sweep(args.seed),
        "taylor_crt": taylor_checks(args.seed + 1),
        "product_circuits": circuit_checks(),
    }
    if args.results:
        write_json(args.results, results)
    if args.timings:
        write_json(args.timings, {"seed": args.seed, **benchmark(args.seed + 2)})
    print(f"Checked {len(results['signed_shells'])} shells, {sum(row['polynomials'] for row in results['taylor_crt'])} integer polynomials, and {sum(row['checked_outputs'] for row in results['product_circuits'])} circuit outputs.")


if __name__ == "__main__":
    main()
