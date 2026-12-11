#!/usr/bin/env python3
"""Generate the frozen public seed panel for genus2-walk-fast-comb-20261210."""
import hashlib
import json
from pathlib import Path

STUDY = "genus2-walk-fast-comb-20261210"
MASTER = hashlib.sha256(b"isogeny-labs/genus2-walk-fast-comb-20261210/master/v1").hexdigest()


def derive(stream: str, nbits: int, replicate: str) -> int:
    msg = (
        bytes.fromhex(MASTER)
        + STUDY.encode()
        + b"/v1\0"
        + stream.encode()
        + b"\0"
        + f"{nbits}/{replicate}".encode()
    )
    return int.from_bytes(hashlib.sha256(msg).digest()[:8], "big") % (1 << 63)


def main() -> None:
    cells = []
    seen = {}
    for nbits in (16, 20, 24, 28):
        for ri in range(3):
            replicate = f"r{ri}"
            curve = derive("curve", nbits, replicate)
            run = derive("run", nbits, replicate)
            for stream, seed in (("curve", curve), ("run", run)):
                key = (stream, seed)
                if key in seen:
                    raise SystemExit(f"duplicate {key}: {seen[key]} and {(nbits, replicate)}")
                seen[key] = (nbits, replicate)
            cells.append({
                "requested_nbits": nbits,
                "replicate": replicate,
                "replicate_index": ri,
                "curve_seed": curve,
                "run_seed": run,
            })
    doc = {
        "schema": "genus2-walk-fast-comb-seeds/v1",
        "study": STUDY,
        "master_seed_hex": MASTER,
        "master_derivation": "SHA256('isogeny-labs/genus2-walk-fast-comb-20261210/master/v1')",
        "child_derivation": "first 8 bytes big-endian of SHA256(master_bytes || study || '/v1\\0' || stream || '\\0' || '<nbits>/<replicate>'), reduced mod 2^63",
        "streams": ["curve", "run"],
        "stream_sharing": "curve and run seeds are shared by fold and no-fold; five timing repetitions intentionally reuse them",
        "prng": "Rust StdRng from the repository lockfile; Python hashlib SHA-256 for derivation only",
        "requested_nbits": [16, 20, 24, 28],
        "replicates": ["r0", "r1", "r2"],
        "timing_repetitions": 5,
        "cells": cells,
    }
    out = Path(__file__).with_name("seeds.json")
    out.write_text(json.dumps(doc, indent=2) + "\n")
    print(f"master={MASTER}")
    print(f"cells={len(cells)} unique_streams={len(seen)}")
    print(f"sha256={hashlib.sha256(out.read_bytes()).hexdigest()}  {out}")


if __name__ == "__main__":
    main()
