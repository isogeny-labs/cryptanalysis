#!/usr/bin/env python3
"""Coordinate-only prime-field ECDLP evaluator for `ca-icx m3-pencil-ratchet solve-target`.

Strictly enforces challenge-scalar custody: `eval_point(curve, generator, target_q)` passes
ONLY public curve parameters `(p, a, b, order)`, generator `G = (gx, gy)`, and target affine
coordinates `Q = (qx, qy)` to the Rust solver binary. Challenge scalars `d` are generated and
checked strictly inside this evaluator harness and never cross into solver arguments.
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[3]
BINARY = ROOT / "suite/target/release/ca-icx"

# Frozen control curve from SEEDS.json (`fresh-p131-d3`, cell_seed = 0x627d95d5a3245177)
CONTROL_CURVE = {"p": 131, "a": 7, "b": 104, "order": 139, "d": 3, "seed": 0x627D95D5A3245177}
CONTROL_GENERATOR = (1, 51)


def curve_add(p: int, a: int, p1: tuple[int, int] | None, p2: tuple[int, int] | None) -> tuple[int, int] | None:
    if p1 is None:
        return p2
    if p2 is None:
        return p1
    x1, y1 = p1
    x2, y2 = p2
    if x1 == x2:
        if (y1 + y2) % p == 0:
            return None
        lam = ((3 * x1 * x1 + a) * pow(2 * y1, -1, p)) % p
    else:
        lam = ((y2 - y1) * pow(x2 - x1, -1, p)) % p
    x3 = (lam * lam - x1 - x2) % p
    y3 = (lam * (x1 - x3) - y1) % p
    return (x3, y3)


def curve_mul(p: int, a: int, base: tuple[int, int], k: int) -> tuple[int, int] | None:
    acc = None
    cur: tuple[int, int] | None = base
    while k > 0:
        if k & 1:
            acc = curve_add(p, a, acc, cur)
        k >>= 1
        if k:
            cur = curve_add(p, a, cur, cur)
    return acc


def eval_point(
    curve: dict[str, int],
    generator: tuple[int, int],
    target_q: tuple[int, int],
    arm: str = "ratchet-hybrid-m2-m3all8",
) -> dict:
    cmd = [
        str(BINARY),
        "--json",
        "m3-pencil-ratchet",
        "solve-target",
        "--p",
        str(curve["p"]),
        "--a",
        str(curve["a"]),
        "--b",
        str(curve["b"]),
        "--gx",
        str(generator[0]),
        "--gy",
        str(generator[1]),
        "--order",
        str(curve["order"]),
        "--qx",
        str(target_q[0]),
        "--qy",
        str(target_q[1]),
        "--d",
        str(curve["d"]),
        "--seed",
        str(curve["seed"]),
        "--arm",
        arm,
    ]
    res = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, check=True)
    payload = json.loads(res.stdout)
    if payload.get("status") != "complete":
        raise RuntimeError(f"solver failed: {payload}")
    return payload["outcome"]


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--arm", default="ratchet-hybrid-m2-m3all8")
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--exhaust", action="store_true")
    args = ap.parse_args()

    p, a, b, order = (
        CONTROL_CURVE["p"],
        CONTROL_CURVE["a"],
        CONTROL_CURVE["b"],
        CONTROL_CURVE["order"],
    )
    gx, gy = CONTROL_GENERATOR
    assert (gy * gy - (gx * gx * gx + a * gx + b)) % p == 0
    assert curve_mul(p, a, CONTROL_GENERATOR, order) is None

    scalars = list(range(1, order)) if args.exhaust else ([1, 2, 7, 42, 99, order - 1] if args.self_test else [17])
    total_s = 0.0
    total_ops = 0
    for scalar_d in scalars:
        target_q = curve_mul(p, a, CONTROL_GENERATOR, scalar_d)
        assert target_q is not None
        out = eval_point(CONTROL_CURVE, CONTROL_GENERATOR, target_q, arm=args.arm)
        if out["recovered_scalar"] != scalar_d:
            raise AssertionError(f"scalar mismatch for d={scalar_d}: got {out['recovered_scalar']}")
        total_s += out["s_group_over_sqrt_r"]
        total_ops += out["charged_field_ops"]

    print(
        json.dumps(
            {
                "status": "ok",
                "arm": args.arm,
                "checked_scalars": len(scalars),
                "order": order,
                "mean_s_group_over_sqrt_r": total_s / len(scalars),
                "mean_charged_field_ops": total_ops / len(scalars),
            }
        )
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
