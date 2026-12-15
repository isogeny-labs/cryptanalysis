"""Materialize the original Python study inputs and reference answers as TSV."""

import argparse
from itertools import groupby
from pathlib import Path
from random import Random

from algebra import TaylorTable, dense_coefficients, direct_evaluate, pack_signed
from run import adaptive_trace, random_polynomial, shell_sweep

SEEDS = (24719, 95011)
SHELL_FIELDS = (
    "formal_vectors", "identity_vectors", "distinct_orbits", "orbit_energy",
    "max_orbit_multiplicity", "new_orbits", "cumulative_orbits",
)


def encode(values):
    return ",".join(map(str, values))


def records():
    for seed in SEEDS:
        for (order, family), rows in groupby(shell_sweep(seed), lambda row: (row["order"], row["family"])):
            rows = list(rows)
            metrics = ";".join(encode(row[field] for field in SHELL_FIELDS) for row in rows)
            yield ("S", seed, order, family, encode(rows[0]["weights"]), metrics)
        rng = Random(seed + 1)
        for dimension in (1, 2, 3):
            radii = (9,) * dimension
            for index in range(12):
                polynomial = random_polynomial(rng, dimension)
                bases = (2, 3, 5) if index % 2 else (4, 3, 5)
                table = TaylorTable(polynomial, radii, bases=bases)
                terms = ";".join(f"{coefficient}:{encode(exponents)}" for exponents, coefficient in polynomial.items())
                yield ("P", seed, dimension, index, encode(bases), encode(radii), table.bound, terms)
                points = [tuple(rng.randint(-r, r) for r in radii) for _ in range(32)]
                values = [direct_evaluate(polynomial, point) for point in points]
                for point, value in zip(points, values):
                    yield ("Q", encode(point), value)
                for point, value in adaptive_trace(lambda p: direct_evaluate(polynomial, p), points[0], radii, 16):
                    yield ("A", encode(point), value)
                for start in range(0, len(values), 4):
                    lanes = values[start : start + 4]
                    yield ("K", encode(lanes), pack_signed(lanes, table.bound))

    degrees = (4, 8, 16, 32, 64)
    offset = 0
    disjoint = []
    for degree in degrees:
        disjoint.append(tuple(range(offset, offset + degree)))
        offset += degree
    for family, factors in {
        "nested": [tuple(range(d)) for d in degrees],
        "disjoint": disjoint,
        "repeated_block": [(0, 1, 2, 3) * (d // 4) for d in degrees],
    }.items():
        yield (
            "C", family, 257, ";".join(encode(roots) for roots in factors),
            ";".join(encode(dense_coefficients(roots, 257)) for roots in factors),
        )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    with args.output.open("w", encoding="ascii", newline="\n") as output:
        for record in records():
            output.write("\t".join(map(str, record)) + "\n")


if __name__ == "__main__":
    main()
