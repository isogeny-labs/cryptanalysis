"""Fixed public coefficient checks. Exact integer counts, no target input."""

import sys
from csv import DictReader, writer
from fractions import Fraction as F
from math import comb
from math import factorial as fac
from pathlib import Path


def add(dst, src, shifts, r):
    for s in shifts:
        for i, a in enumerate(src):
            dst[(i + s) % r] += a


def distinct(Y, h, q, g, r):
    # Place the labels in order. A role has one, one, or two independent signs.
    dp = {(0, 0, 0): [1] + [0] * (r - 1)}
    for x in Y:
        nxt = {}
        for (a, b, c), d in dp.items():
            if a < h:
                add(nxt.setdefault((a + 1, b, c), [0] * r), d, (x, -x), r)
            if b < h:
                add(nxt.setdefault((a, b + 1, c), [0] * r), d, (x * g, -x * g), r)
            if c < q:
                add(
                    nxt.setdefault((a, b, c + 1), [0] * r),
                    d,
                    (x * (1 + g), x * (1 - g), -x * (1 + g), -x * (1 - g)),
                    r,
                )
        dp = nxt
    A = dp[h, h, q]
    return [z * fac(h) ** 2 * fac(q) for z in A]


def private(Y, h, r, unique):
    v = [[1] + [0] * (r - 1)] + [[0] * r for _ in range(h)]
    if unique:
        for x in Y:
            for j in reversed(range(h)):
                add(v[j + 1], v[j], (x, -x), r)
        return [a * fac(h) for a in v[h]]
    for j in range(h):
        for x in Y:
            add(v[j + 1], v[j], (x, -x), r)
    return v[h]


def combined(Y, P, q, g, r):
    z = [0] * r
    for i, a in enumerate(P):
        for j, b in enumerate(P):
            z[(i + g * j) % r] += a * b
    for _ in range(q):
        w = [0] * r
        for x in Y:
            add(w, z, (x * (1 + g), x * (1 - g), -x * (1 + g), -x * (1 - g)), r)
        z = w
    return z


def joint(Y, P, q, r):
    # Keep both residues, then sum the nonparallel kernel in one step.
    z = [[a * b for b in P] for a in P]
    for _ in range(q):
        w = [[0] * r for _ in range(r)]
        for x in Y:
            for i, src in enumerate(z):
                for j, d in enumerate(src):
                    for t in (i - x, (i + x) % r):
                        w[t][j - x] += d
                        w[t][(j + x) % r] += d
        z = w
    tot = sum(map(sum, z))
    both = r * r * z[0][0]
    axes = r * (sum(z[0]) + sum(row[0] for row in z))
    diag = r * sum(row[i] + row[-i] for i, row in enumerate(z))
    return tot, both - axes - diag + 3 * tot, diag - 2 * tot, both - axes + tot


def balanced(k):
    return 0 if k % 2 else comb(k, k // 2)


def zero_blocks(h, q):
    blocks = [
        (a, b, c, balanced(a + c) * balanced(b + c))
        for a in range(h + 1)
        for b in range(h + 1)
        for c in range(q + 1)
        if a + b + c and balanced(a + c) * balanced(b + c)
    ]
    # Count partitions of named positions by choosing the block containing the first.
    from functools import cache

    @cache
    def parts(i, j, k):
        if not i + j + k:
            return (1,)
        p = [0] * (1 + (i + j + k) // 2)
        for a, b, c, ways in blocks:
            if a > i or b > j or c > k:
                continue
            opts = comb(i, a) * comb(j, b) * comb(k, c)
            opts = opts * a // i if i else (opts * b // j if j else opts * c // k)
            for l, v in enumerate(parts(i - a, j - b, k - c)):
                p[l + 1] += opts * ways * v
        return tuple(p)

    p = parts(h, h, q)
    # Check against the coefficient of the ordered block generating function.
    dp = {(0, 0, 0): F(1)}
    for l in range(1, len(p)):
        nx = {}
        for (i, j, k), v in dp.items():
            for a, b, c, w in blocks:
                t = (i + a, j + b, k + c)
                if t[0] <= h and t[1] <= h and t[2] <= q:
                    nx[t] = nx.get(t, 0) + v * F(w, fac(a) * fac(b) * fac(c))
        dp = nx
        assert dp.get((h, h, q), 0) * fac(h) ** 2 * fac(q) == p[l] * fac(l)
    return p


def read(name):
    path = Path(__file__).resolve().parent / "inputs" / (name + ".csv")
    with path.open(encoding="ascii", newline="") as f:
        return list(DictReader(f))


def run(r, m, q, coeff, orbit, proof, ratios, polys):
    h = 2 * m - q
    T = 2 * h + q
    Y = range(1, T + 1)
    omit = (1 << ((r - 1) // 2)) - (1 << T)
    sign = 2 ** (4 * m)
    normal = fac(T) * sign
    p = zero_blocks(h, q)
    assert F(p[-1], sign) == (F(225, 256) if m == 4 else F(49 * 5 * 225 * 3, 4096))
    for j, v in enumerate(p):
        if v:
            polys.writerow([r, m, q, j, F(v, sign), j - h + 1])
    zero = (r - 1) * (r - 3) * sum(v * comb(T, j) * fac(j) for j, v in enumerate(p))
    P = [private(Y, h, r, u) for u in (False, True)]
    totals = [0] * 3
    for g in range(2, r - 1):
        d = distinct(Y, h, q, g, r)
        assert sum(d) == normal
        values = [r * d[0] - normal]
        for k, v in enumerate(P):
            w = combined(Y, v, q, g, r)
            assert sum(w) == (fac(T) // fac(T - h) if k else T**h) ** 2 * T**q * sign
            values.append(r * w[0] - sum(w))
        ratios.writerow([r, m, q, g, *values])
        totals = [u + v for u, v in zip(totals, values)]
    for j, v in enumerate(P):
        size, other, par, allpairs = joint(Y, v, q, r)
        assert other == totals[j + 1] and other + par == allpairs and allpairs >= 0
        assert size == sum(v) ** 2 * (4 * T) ** q
        if j:
            diagonal = par
    (signed,) = [
        int(d["signed"])
        for d in coeff
        if int(d["r"]) == r and int(d["omitted"]) == omit
    ]
    old = F(signed, comb(T, 2 * m) * comb(2 * m, q) * sign)
    terms = [
        F(d["contribution"])
        for d in orbit
        if int(d["r"]) == r
        and int(d["q"]) == q
        and int(d["omitted_representative"]) == omit
    ]
    assert len(terms) == q + 1 and old - sum(terms) == F(totals[0], normal)
    a, b, c = totals
    proof.writerow(
        [
            r,
            m,
            q,
            T,
            omit,
            normal,
            a,
            b,
            c,
            zero,
            b - a - zero,
            c - a,
            diagonal,
            c + diagonal,
            F(a, normal),
        ]
    )
    print(
        "Exact residual",
        m,
        F(a, normal),
        "zero coefficient",
        F(p[-1], sign),
        flush=True,
    )


if not __debug__:
    sys.exit("Enable Python assertions for this check.")
coeff = read("coeff")
orbit = read("orbits")
with (
    open("proof.csv", "w") as a,
    open("ratios.csv", "w") as b,
    open("polynomial.csv", "w") as c,
):
    out, ratios, polys = [writer(x, lineterminator="\n") for x in (a, b, c)]
    out.writerow(
        [
            "r",
            "m",
            "q",
            "T",
            "omitted",
            "normal",
            "distinct",
            "unrestricted",
            "private_distinct",
            "all_zero",
            "unrestricted_remainder",
            "private_correction",
            "private_parallel",
            "private_energy",
            "archived_residual",
        ]
    )
    ratios.writerow(
        ["r", "m", "q", "ratio", "distinct", "unrestricted", "private_distinct"]
    )
    polys.writerow(
        ["r", "m", "q", "blocks", "coefficient", "power_after_normalization"]
    )
    for r, m, q in [(31, 4, 2), (43, 6, 5)]:
        run(r, m, q, coeff, orbit, out, ratios, polys)
