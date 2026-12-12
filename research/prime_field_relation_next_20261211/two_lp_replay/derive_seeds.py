#!/usr/bin/env python3
"""Deterministically materialize the frozen Track 26 replay seed manifest.

This script derives randomness only; all curve/target arithmetic is performed by
the C evaluator. It reads curve names from the pinned original registry.
"""
from __future__ import annotations

import hashlib
import json
import platform
import re
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
REGISTRY = ROOT / "research/prime_ecdlp_cuberoot_ic_20261209/src/ordinary_curves_phase6.h"
MASTER_SEED_HEX = "0xA1C0512AB7A9BDEF"
SCHEMA = "isogeny-labs/experiment-seeds/v1"
STUDY = "track26-two-lp-independent-replay-20261211"


def derive(domain: str, curve: str, index: int) -> str:
    msg = f"{STUDY}\0{domain}\0{curve}\0{index}\0{MASTER_SEED_HEX}".encode("utf-8")
    digest = hashlib.sha256(msg).digest()
    return f"0x{int.from_bytes(digest[:8], 'little'):016x}"


def main() -> None:
    text = REGISTRY.read_text()
    curves = re.findall(r'^\s*\{"([^"]+)",\s*"[^"]+",\s*(\d+),', text, re.MULTILINE)
    assert len(curves) == 26
    targets = []
    rho = []
    for curve_index, (curve, bits) in enumerate(curves):
        for target_index in range(5):
            case = f"{curve}/target-{target_index}"
            targets.append({
                "stream_id": f"target/{case}",
                "curve_index": curve_index,
                "curve": curve,
                "bits": int(bits),
                "target_index": target_index,
                "derived_seed_hex": derive("public-target-v1", curve, target_index),
                "sharing": "shared verbatim by every arm; solver receives coordinates only",
            })
            rho.append({
                "stream_id": f"rho-walk/{case}",
                "curve_index": curve_index,
                "curve": curve,
                "target_index": target_index,
                "derived_seed_hex": derive("strong-rho-walk-v1", curve, target_index),
                "sharing": "independent of IC streams; reused intentionally for A/A and replay",
            })
    manifest = {
        "schema": SCHEMA,
        "study": STUDY,
        "frozen_before_outcomes": True,
        "master_seed_hex": MASTER_SEED_HEX,
        "master_seed_width_bits": 64,
        "seed_encoding": "exact-width lowercase hexadecimal derived values; SHA-256 digest bytes 0..7 interpreted little-endian",
        "kdf": {
            "algorithm": "SHA-256",
            "library": f"Python {platform.python_version()} hashlib/OpenSSL backend",
            "input_encoding": "UTF-8 concatenation of study, domain, curve name, decimal target index, master seed; NUL separators",
            "truncation": "first 8 digest bytes, little-endian uint64",
        },
        "prng": {
            "algorithm": "SplitMix64",
            "source": "research/prime_ecdlp_cuberoot_ic_20261209/src/ec_wiedemann_core.h",
            "initialization": "derived uint64 is the initial state; each call first adds 0x9E3779B97F4A7C15 modulo 2^64",
            "target_scalar_rule": "first output modulo (n-2), plus 1; evaluator custody only",
        },
        "panel": {
            "curve_registry": "research/prime_ecdlp_cuberoot_ic_20261209/src/ordinary_curves_phase6.h",
            "curve_count": 26,
            "targets_per_curve": 5,
            "target_indices": [0, 1, 2, 3, 4],
            "public_solver_inputs": ["curve identity", "target_index", "Q.x", "Q.y"],
            "evaluator_only": ["derived target stream input", "synthetic scalar d"],
        },
        "replicates": [
            {"replicate_id": "historical-r0", "kind": "unchanged-source replay", "independent": False},
            {"replicate_id": "fresh-r0", "kind": "fresh public targets", "independent": True},
            {"replicate_id": "aa-r1", "kind": "same-seed A/A repeatability", "independent": False},
            {"replicate_id": "replay-r1", "kind": "same-seed semantic replay", "independent": False},
        ],
        "original_streams": [
            {"name": "two_stage_relation", "rule": "(0x50360000 ^ (mode << 40)) ^ (p * 2654435761) ^ (thread+1)", "sharing": "unchanged original arm-specific streams"},
            {"name": "two_stage_descent", "rule": "original seed_q=0xBEEFCAFE12340000 ^ (mode << 32) ^ n; advance SplitMix64 once per target while discarding historical scalar; pass seed_q ^ (target_index*991)", "sharing": "unchanged original arm-specific streams, fresh external Q"},
            {"name": "two_stage_wiedemann", "rule": "0x778899AA ^ p", "sharing": "unchanged"},
            {"name": "embedded_relation", "rule": "(0xACE60000 ^ (target_index << 36)) ^ (p * 2246822519) ^ (thread+1)", "sharing": "unchanged original streams with target indices 0..4"},
            {"name": "embedded_wiedemann", "rule": "0x55AA55AA ^ p ^ target_index", "sharing": "unchanged"},
        ],
        "target_streams": targets,
        "rho_walk_streams": rho,
        "aa": {
            "curve": "nist_a3_L30",
            "arms": ["2lp", "rho"],
            "rule": "reuse identical public targets and algorithm seeds; intentional duplicate stream identities",
        },
        "replay": {
            "curve": "nist_a3_L30",
            "arms": ["0lp", "1lp", "2lp", "embed2lp", "rho"],
            "rule": "reuse identical public targets and algorithm seeds; compare mathematical outputs exactly",
        },
        "scheduling": {
            "rule": "counterbalanced by registry parity; even=rho,0lp,1lp,2lp,embed2lp; odd=reverse",
            "seed": None,
            "reason": "deterministic counterbalancing, no randomized schedule",
        },
    }
    out = HERE / "seed_manifest.json"
    out.write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
    print(hashlib.sha256(out.read_bytes()).hexdigest())


if __name__ == "__main__":
    main()
