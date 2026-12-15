#!/usr/bin/env python3
"""Row-analysis glue for the elliptic-code-decoding measurements (PR #2757).

Reads the full measurements.json (which embeds every verified relation and is
too large for Git over 1 MiB) and writes measurements-summary.json: one entry
per cell with all work counts, the agreement profile, the seeds and target,
and the SHA-256 digest of each arm's sorted relation list.  Equal digests for
the two arms certify the set equality from the committed summary alone; the
full relation lists are reproducible from the recorded seeds and the exact
command in REPORT.md.  This file is non-arithmetic glue around already-
produced rows (AGENTS.md Rust-first exception 3).

Usage: python3 summarize.py [measurements.json] [measurements-summary.json]
"""
import hashlib
import json
import sys

DEFAULT_IN = "measurements.json"
DEFAULT_OUT = "measurements-summary.json"


def digest(relations):
    """SHA-256 over the canonical JSON of the relation list, sorted."""
    canonical = json.dumps(sorted([list(map(int, r)) for r in relations]),
                           separators=(",", ":"), sort_keys=True)
    return hashlib.sha256(canonical.encode()).hexdigest()


def summarize(rec):
    out = {k: v for k, v in rec.items() if k not in ("enumerate", "list_decode")}
    e = rec.get("enumerate")
    l = rec.get("list_decode")
    if e is not None:
        out["enumerate"] = {
            "work": e["work"],
            "relation_count": len(e["relations"]),
            "relations_sha256": digest(e["relations"]),
            "rejected": e["rejected"],
        }
    else:
        out["enumerate"] = None
    if l is not None:
        out["list_decode"] = {
            "work": l["work"],
            "relation_count": len(l["relations"]),
            "relations_sha256": digest(l["relations"]),
            "unverified": l["unverified"],
        }
    else:
        out["list_decode"] = None
    return out


def main():
    src = sys.argv[1] if len(sys.argv) > 1 else DEFAULT_IN
    dst = sys.argv[2] if len(sys.argv) > 2 else DEFAULT_OUT
    recs = json.load(open(src))
    summary = [summarize(r) for r in recs]
    with open(dst, "w") as f:
        json.dump(summary, f, indent=1, sort_keys=True)
        f.write("\n")
    full = hashlib.sha256(open(src, "rb").read()).hexdigest()
    print(f"full record sha256: {full}")
    for s in summary:
        e = s.get("enumerate")
        l = s.get("list_decode")
        ec = e["relation_count"] if e else "-"
        lc = l["relation_count"] if l else "-"
        eq = s.get("relation_sets_equal")
        print(f"{s['name']}: E={ec} L={lc} equal={eq}")


if __name__ == "__main__":
    main()
