"""Materialize matched supports, exact integer answers and untimed routing traces."""

import argparse
import hashlib
import itertools
import json
import os
from pathlib import Path
import random
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "break-even"))
import study  # Frozen independent monomial sum, hash and Linux worker limits.

SCHEMA = "horner-gaps/v1"
SEEDS = (0x5E16B90C7A43D821, 0xAFA0327D1884C65E, 0x1936BE7245D0CA8F)
SHAPES = ((3, 8, 72), (4, 6, 240), (3, 10, 90), (4, 7, 300))
COUNTS = (1, 256, 1024, 2048, 8192)
ARMS = ("horner", "taylor", "select", "cutoff", "gaps")
ORDERS = []
for offset in range(5):
    order = [ARMS[(i + offset) % 5] for i in (0, 1, 4, 2, 3)]
    ORDERS.extend([order, order[::-1]])
ORDERS.append(["select", "select"])


def groups():
    for dim, degree, terms in SHAPES:
        yield dim, degree, terms, 1
    for dim, degree, terms in SHAPES[:2]:
        yield dim, degree, terms, 2
    for dim, degree in ((3, 8), (4, 6), (3, 4), (4, 3)):
        yield dim, degree, (degree + 1) ** dim, 1


def supports(dim, degree, n, radius, rng):
    axis = range(degree + 1)
    tensor = list(itertools.product(axis, repeat=dim))
    if n == len(tensor):
        return {"dense": tensor}
    uniform = [tensor[0], *sorted(rng("uniform").sample(tensor[1:-1], n - 2)), tensor[-1]]
    if radius == 2:
        return {"uniform": uniform}
    prefixes = list(itertools.product(axis, repeat=dim - 1))
    middle = rng("prefixes").sample(prefixes[1:-1], n // 3 - 2)
    chosen = [prefixes[0], *sorted(middle), prefixes[-1]]
    adjacent, spaced = [], []
    for prefix in chosen:
        low = degree - 2 if prefix == prefixes[-1] else 0
        adjacent.extend(prefix + (e,) for e in range(low, low + 3))
        spaced.extend(prefix + (e,) for e in (0, degree // 2, degree))
    return {"adjacent": adjacent, "spaced": spaced, "compact": tensor[:n - 1] + tensor[-1:],
            "uniform": uniform}


def inspect(binary, path):
    result = study.invoke(binary, path, "inspect", min(os.sched_getaffinity(0)), COUNTS)
    if result["status"] != 0:
        raise ValueError(result)
    header, *rows = result["stdout"].lower().splitlines()
    tag, wide = header.split()
    if tag != "wide" or len(rows) != len(COUNTS):
        raise ValueError("unexpected inspection response")
    routes = {}
    for count, row in zip(COUNTS, rows):
        actual, *choices = row.split()
        if int(actual) != count or not set(choices) <= set(ARMS[:2]):
            raise ValueError("invalid route")
        routes[str(count)] = dict(zip(ARMS[2:], choices, strict=True))
    return int(wide), routes


def group(folder, binary, seed, dim, degree, n, radius, seen):
    identity = f"{seed:016x}|{dim}|{degree}|{n}|{radius}"
    streams = {}

    def rng(role):
        digest = hashlib.sha256(f"{SCHEMA}|{identity}|{role}".encode("ascii")).hexdigest()
        if digest in seen:
            raise ValueError("duplicate stream")
        seen.add(digest)
        streams[role] = digest
        return random.Random(int(digest, 16))

    layouts = supports(dim, degree, n, radius, rng)
    coeff = rng("coefficients")
    values = [coeff.choice((-3, -2, -1, 1, 2, 3)) for _ in range(n)]
    points = list(itertools.product(range(-radius, radius + 1), repeat=dim))
    shuffle = rng("queries")
    queries = []
    while len(queries) < COUNTS[-1]:
        cycle = list(range(len(points)))
        shuffle.shuffle(cycle)
        queries.extend(cycle)
    query_line = " ".join(map(str, queries[:COUNTS[-1]]))
    cases = []
    for layout, powers in layouts.items():
        if (len(powers) != n or sorted(set(powers)) != powers
                or powers[0] != (0,) * dim or powers[-1] != (degree,) * dim):
            raise ValueError("invalid support")
        name = f"{seed:016x}-{dim}v-d{degree}-n{n}-r{radius}-{layout}"
        path = folder / (name + ".tsv")
        terms = list(zip(powers, values, strict=True))
        lines = [f"{dim} {radius} {n} {len(points)}"]
        lines.extend(f"{v}\t" + " ".join(map(str, e)) for e, v in terms)
        lines.extend(f"{study.reference(p, terms, degree)}\t" + " ".join(map(str, p)) for p in points)
        path.write_text("\n".join([*lines, query_line]) + "\n", encoding="ascii")
        wide, routes = inspect(binary, path)
        cases.append(dict(id=name, layout=layout, wide=wide, routes=routes, sha256=study.sha256(path)))
    if "spaced" in layouts and cases[1]["wide"] - cases[0]["wide"] != 2 * (n // 3) - 1:
        raise ValueError("unexpected matched prefix gap difference")
    return dict(seed=f"{seed:016x}", dimension=dim, degree=degree, terms=n, radius=radius,
                streams=streams, cases=cases)


def generate(folder, binary):
    folder.mkdir(parents=True, exist_ok=False)
    seen = set()
    data = [group(folder, binary.resolve(), seed, *shape, seen) for seed in SEEDS for shape in groups()]
    manifest = dict(schema=SCHEMA, counts=COUNTS, orders=ORDERS, groups=data,
                    limit_bytes=study.MAX_BYTES, timeout_seconds=study.TIMEOUT)
    path = folder / "manifest.json"
    path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="ascii")
    print(study.sha256(path), " manifest.json")


def validate(folder):
    path = folder / "manifest.json"
    digest = (HERE / "FIXTURES.sha256").read_text().split()[0]
    if study.sha256(path) != digest:
        raise ValueError("unrecognized manifest")
    manifest = json.loads(path.read_text())
    if (manifest["schema"] != SCHEMA or manifest["counts"] != list(COUNTS)
            or manifest["orders"] != ORDERS or manifest["limit_bytes"] != study.MAX_BYTES
            or manifest["timeout_seconds"] != study.TIMEOUT):
        raise ValueError("incompatible experiment")
    cases = []
    for spec in manifest["groups"]:
        metadata = {k: spec[k] for k in ("seed", "dimension", "degree", "terms", "radius")}
        for case in spec["cases"]:
            if study.sha256(folder / (case["id"] + ".tsv")) != case["sha256"]:
                raise ValueError(f"modified input {case['id']}")
            cases.append({**metadata, **case})
    if len(cases) != 66 or len({c["id"] for c in cases}) != 66:
        raise ValueError("unexpected fixture count")
    return digest, cases


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("binary", type=Path)
    args = parser.parse_args()
    generate(args.folder, args.binary)
