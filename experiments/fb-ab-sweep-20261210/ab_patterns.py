#!/usr/bin/env python3
"""(a,b) pattern analysis for the factor-base relation sweep.

Inputs (all written by suite/examples/koblitz_ab_relation_sweep.rs):

  --relations  JSONL, one row per verified relation: coef_a, coef_b, witness,
               divisor_indices, ell, m, r, q_scalar.
  --stats      JSONL, one row per (base, m): probes, relations.
  --probe-log  JSONL, one row per probe: coef_a, coef_b, s, ok.  In
               exhaustive mode (sweep argument 8 = "exhaustive") every probe
               hits each target scalar s in 1..r-1 exactly once, which makes
               the decomposable set per base exact and the structure tests
               below meaningful.  In random mode the probe log is a sample
               and closure tests are flagged as underestimates.

Reported:

  * per-base exact/sampled yield and the decomposable set S = {s : [s]G
    decomposes},
  * structure tests on S (exact mode): negation symmetry s -> -s (structural:
    the base is closed under negation since x-coordinates are unchanged),
    doubling s -> 2s (not structural: [2]P_i usually leaves the base),
  * Hamming-weight bias of s in S vs not in S (exact mode),
  * distributions of the probe scalars a, b, the effective scalar
    s = (a + b * q_scalar) mod r, and the direct scalar d = -a * b^-1 mod r.
    In exhaustive mode (a, b) are constructed from s (b = 1 or 2), so their
    marginal distributions carry no uniformity meaning; s is uniform by
    construction there.  Uniformity claims belong to random-mode runs.

Row analysis only: every curve/group fact was verified at collection time by
the Rust sweep (group re-check per relation) and by
suite/examples/koblitz_ab_planted_control.rs at the same degree.  Nothing
here computes new curve mathematics; modular arithmetic on stored scalars is
glue over produced rows.
"""

from __future__ import annotations

import argparse
import json
from collections import Counter, defaultdict


def _load(path):
    if not path:
        return None
    rows = []
    with open(path) as fh:
        for line in fh:
            line = line.strip()
            if line:
                rows.append(json.loads(line))
    return rows


def _hamming(x: int) -> int:
    return bin(x).count("1")


def invariance_group(S: set[int], r: int) -> list[int]:
    """G_S = {u in (Z/rZ)* : u*S = S}.  u invertible mod r, so u*S subseteq S
    with |u*S| = |S| already forces equality."""
    G = []
    for u in range(1, r):
        us = {(u * s) % r for s in S}
        if us <= S and len(us) == len(S):
            G.append(u)
    return G


def ord_mod(u: int, r: int) -> int:
    v, k = u % r, 1
    while v != 1:
        v = (v * u) % r
        k += 1
    return k


def analyze(relation_rows, stat_rows, probe_rows):
    out: dict = {"bases": []}
    if not relation_rows and not probe_rows:
        return out
    src = relation_rows or probe_rows
    out["n"] = src[0]["n"]
    r = int(src[0]["r"])

    # group probe log by (base, m)
    probe_groups: dict[tuple, dict[int, bool]] = defaultdict(dict)
    s_mismatch = 0
    for row in probe_rows or []:
        rr = int(row["r"])
        a, b, k = int(row["coef_a"]), int(row["coef_b"]), int(row["q_scalar"])
        s = (a + b * k) % rr
        if s != int(row["s"]):
            s_mismatch += 1
        probe_groups[(tuple(row["divisor_indices"]), row["m"])][s] = bool(row["ok"])
    out["probe_log_s_mismatches"] = s_mismatch

    stat_index = {}
    for row in stat_rows or []:
        stat_index[(tuple(row["divisor_indices"]), row["m"])] = row

    dec_weights: Counter = Counter()
    non_weights: Counter = Counter()
    a_all, b_all, s_all, d_all = [], [], [], []
    all_inv_groups: list = []

    for row in relation_rows or []:
        a, b, k = int(row["coef_a"]), int(row["coef_b"]), int(row["q_scalar"])
        s_all.append((a + b * k) % r)
        a_all.append(a)
        b_all.append(b)
        d_all.append((-a) * pow(b, -1, r) % r)

    for key in sorted(probe_groups):
        probes = probe_groups[key]
        stat = stat_index.get(key, {})
        # exact mode: every s in 1..r-1 present
        exact = len(probes) == r - 1 and all(s in probes for s in range(1, r))
        S = {s for s, ok in probes.items() if ok}
        base = {
            "divisor_indices": list(key[0]),
            "ell": stat.get("ell"),
            "m": key[1],
            "base_points": stat.get("base_points"),
            "probes": len(probes),
            "relations": len(S),
            "yield": len(S) / len(probes) if probes else None,
            "exact": exact,
            "distinct_s": len(S),
        }
        if exact:
            base["negation_closed"] = all((-s) % r in S for s in S)
            base["doubling_closed"] = all((2 * s) % r in S for s in S)
            if 0 < len(S) < r - 1:
                G = invariance_group(S, r)
                base["invariance_group_order"] = len(G)
                base["invariance_group_min"] = min(G)
                base["invariance_group_member_orders"] = sorted(
                    {ord_mod(u, r) for u in G}
                )
                base["invariance_generators"] = [
                    u for u in G if ord_mod(u, r) == max(
                        ord_mod(v, r) for v in G
                    )
                ]
                all_inv_groups.append((key, S, G))
            # Quantization check: is decomposability constant on the fibres of
            # s -> s^30 mod r?  (True iff S is a union of cosets of the unique
            # order-gcd(30, r-1) subgroup, here order 30, index 7.)
            fibres: dict[int, set[bool]] = defaultdict(set)
            for s in range(1, r):
                fibres[pow(s, 30, r)].add(s in S)
            base["s30_fibre_constant"] = all(len(v) == 1 for v in fibres.values())
            base["s30_fibre_count"] = len(fibres)
            base["decomposable_cosets"] = sorted(
                c for c, v in fibres.items() if v == {True}
            )
            # Frobenius-orbit probe: find lambda with lambda*S subset S is not
            # tested here; negation/doubling are the cheap structural gates.
            for s in S:
                dec_weights[_hamming(s)] += 1
            for s in range(1, r):
                if s not in S:
                    non_weights[_hamming(s)] += 1
        out["bases"].append(base)

    if all_inv_groups:
        common = set(all_inv_groups[0][2])
        for _, _, G in all_inv_groups[1:]:
            common &= set(G)
        out["cross_base_invariance"] = {
            "bases_with_nontrivial_S": len(all_inv_groups),
            "all_invariance_groups_equal": len(
                {frozenset(G) for _, _, G in all_inv_groups}
            )
            == 1,
            "common_subgroup_order": len(common),
            "common_subgroup_members": sorted(common),
        }

    tot_dec = sum(dec_weights.values())
    tot_non = sum(non_weights.values())
    if tot_dec and tot_non:
        out["hamming_bias"] = {
            "mode": "exact" if tot_dec + tot_non else "sampled",
            "decomposable": {w: dec_weights[w] / tot_dec for w in sorted(dec_weights)},
            "non_decomposable": {w: non_weights[w] / tot_non for w in sorted(non_weights)},
        }

    def summarize(vals):
        if not vals:
            return None
        return {
            "count": len(vals),
            "min": min(vals),
            "max": max(vals),
            "mean": sum(vals) / len(vals),
            "expected_mean_if_uniform": (r - 1) / 2,
        }

    out["scalar_distributions"] = {
        "coef_a": summarize(a_all),
        "coef_b": summarize(b_all),
        "effective_s": summarize(s_all),
        "direct_d": summarize(d_all),
    }
    if a_all:
        def corr(x, y):
            n = len(x)
            mx, my = sum(x) / n, sum(y) / n
            cov = sum((xi - mx) * (yi - my) for xi, yi in zip(x, y)) / n
            vx = sum((xi - mx) ** 2 for xi in x) / n
            vy = sum((yi - my) ** 2 for yi in y) / n
            return cov / (vx * vy) ** 0.5 if vx and vy else None

        out["correlations"] = {
            "a_b": corr(a_all, b_all),
            "a_s": corr(a_all, s_all),
            "b_s": corr(b_all, s_all),
        }
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--relations", required=True)
    ap.add_argument("--stats")
    ap.add_argument("--probe-log")
    ap.add_argument("--json-out")
    args = ap.parse_args()

    result = analyze(_load(args.relations), _load(args.stats), _load(args.probe_log))
    print(json.dumps(result, indent=2, default=str))
    if args.json_out:
        with open(args.json_out, "w") as fh:
            json.dump(result, fh, indent=2, default=str)


if __name__ == "__main__":
    main()
