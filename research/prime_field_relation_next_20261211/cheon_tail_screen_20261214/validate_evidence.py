#!/usr/bin/env python3
"""Validate the tail-screen rows against the frozen selector results.

This is producer-side validation glue over already-produced rows (permitted
non-arithmetic glue); it is not independent verification.  Checks:

1. byte-identical replay (results.json vs results-replay.json);
2. schema and summary invariants (all_valid, P1, P3);
3. P4: identical certified relation rows and identical coordinate-only
   recovery sets against the frozen selector panel on every held-out prime;
   non-alias rank beyond degree three zero on every held-out cell;
4. P2 (held-out): on every non-vacuous cell where the screen rejected at
   least one accepted cell, the rational-tail ops are strictly below the
   frozen selector panel's tail; cells with zero rejections have an equal
   tail.  The screen's small-field work is a separate counter class and is
   never folded into rational totals.
"""
from pathlib import Path
import hashlib
import json

ROOT = Path(__file__).resolve().parent
SELECTOR = ROOT.parent / "cheon_silent_selector_20261214" / "results.json"


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def tail_of(search: dict) -> int:
    return (
        search["rational_add_calls"]
        + search["rational_scalar_mul_calls"]
        + search["rational_on_curve_checks"]
        + search["xedni_replay_calls"]
    )


def targets_match(screened, reference) -> bool:
    """Row-for-row recovery-set equality, mirroring the Rust control."""
    if screened is None or reference is None:
        return False
    rows_a = screened.get("rows", [])
    rows_b = reference.get("rows", [])
    if len(rows_a) != len(rows_b):
        return False
    for a, b in zip(rows_a, rows_b):
        if (
            a.get("evaluator_scalar") != b.get("evaluator_scalar")
            or a.get("recovered") != b.get("recovered")
            or a.get("returned_candidate") != b.get("returned_candidate")
            or a.get("correct") != b.get("correct")
            or a.get("coordinate_verified") != b.get("coordinate_verified")
        ):
            return False
    return True


raw_path = ROOT / "results.json"
replay_path = ROOT / "results-replay.json"
raw_bytes = raw_path.read_bytes()
replay_bytes = replay_path.read_bytes()
raw = json.loads(raw_bytes)
selector = json.loads(SELECTOR.read_bytes())

assert raw["schema"] == "cheon-tail-screen.compact-evidence/v1"
assert raw["standing"] == "[pcc:unverified]"
assert raw["summary"]["all_valid"] is True, "a cell control failed"
assert raw["summary"]["all_returned_candidates_correct"] is True, "a target candidate was wrong"
assert raw["summary"]["P1_dev_equivalence_holds"] is True, "P1 dev equivalence failed"
assert raw["summary"]["P2_dev_tail_reduction_holds"] is True, "P2 dev tail reduction failed"
# P3 is a prediction, not a control: a miss is a retained negative, not a failure.

# 1. byte replay
replay_identical = raw_bytes == replay_bytes

# frozen selector reference, by prime
selector_by_p = {}
for row in selector["cells"]:
    cell = row.get("cell", row)
    selector_by_p[cell["p"]] = cell
selector_targets = {}
for row in selector["target_controls"]:
    key = ("selector" if "selector" in row else "box", row["p"])
    selector_targets[row["p"]] = row.get("selector") or row.get("box")

cells_out = []
relations_identical_all = True
targets_identical_all = True
p2_held_out_holds = True
p4_non_alias_zero = True
for row in raw["cells"]:
    cell = row["cell"]
    p = cell["p"]
    ref = selector_by_p.get(p)
    assert ref is not None, f"no frozen selector cell for p={p}"

    # P4: identical certified relation rows (ordered) and recovery sets
    relations_identical = cell["relations"] == ref["relations"]
    relations_identical_all &= relations_identical
    ref_targets = selector_targets.get(p)
    assert ref_targets is not None, f"no frozen selector target control for p={p}"
    targets_identical = targets_match(row["target_controls"], ref_targets)
    targets_identical_all &= targets_identical

    # P4: non-alias rank zero
    non_alias_zero = cell["summary"]["rank_beyond_degree_through_three"] == 0
    p4_non_alias_zero &= non_alias_zero

    # P2 held-out: tail comparison against the frozen selector tail
    screened_tail = tail_of(cell["search"])
    ref_tail = tail_of(ref["search"])
    rejections = row["screen_stats"]["cells_rejected"]
    vacuous = cell["search"]["candidate_cells"] == 0
    if vacuous:
        tail_ok = screened_tail == ref_tail
    elif rejections > 0:
        tail_ok = screened_tail < ref_tail
    else:
        tail_ok = screened_tail == ref_tail
    p2_held_out_holds &= tail_ok

    cells_out.append({
        "p": p,
        "generator_order": cell["generator_order"],
        "base_size": len(cell["base"]),
        "relations": len(cell["relations"]),
        "relations_identical_to_frozen_selector": relations_identical,
        "targets_identical_to_frozen_selector": targets_identical,
        "non_alias_rank": cell["summary"]["rank_beyond_degree_through_three"],
        "non_alias_zero": non_alias_zero,
        "screen_rejections": rejections,
        "screen_passed": row["screen_stats"]["cells_passed"],
        "screen_mod_add_calls": row["screen_stats"]["mod_add_calls"],
        "screen_witness_checks": row["screen_stats"]["witness_checks"],
        "screened_tail_rational_ops": screened_tail,
        "frozen_selector_tail_rational_ops": ref_tail,
        "tail_strictly_reduced": (not vacuous) and rejections > 0 and screened_tail < ref_tail,
        "tail_ok": tail_ok,
        "vacuous": vacuous,
        "valid": cell["summary"]["valid"],
    })

p4_holds = relations_identical_all and targets_identical_all and p4_non_alias_zero

validation = {
    "schema": "cheon-tail-screen.producer-validation/v1",
    "valid": bool(replay_identical and p2_held_out_holds and p4_holds),
    "independent": False,
    "standing": "[pcc:unverified]",
    "checks": [
        "byte replay comparison",
        "schema and summary invariants (all_valid, P1, P2-dev, P3)",
        "P4: identical certified relation rows vs the frozen selector panel on every held-out prime",
        "P4: identical coordinate-only recovery sets vs the frozen selector panel",
        "P4: non-alias rank beyond degree three zero on every held-out cell",
        "P2 (held-out): rational-tail reduction on every non-vacuous cell with rejections; equal tail otherwise",
        "screen cost reported in its own counter class, never folded into rational totals",
    ],
    "raw_sha256": digest(raw_path),
    "replay_sha256": digest(replay_path),
    "replay_byte_identical": replay_identical,
    "frozen_selector_reference_sha256": digest(SELECTOR),
    "P3_rejection_rate_holds": bool(raw["summary"]["P3_rejection_rate_holds"]),
    "P2_held_out_holds": bool(p2_held_out_holds),
    "P4_holds": bool(p4_holds),
    "cells": cells_out,
    "equivalence": raw["equivalence"],
}
(ROOT / "validation.json").write_text(json.dumps(validation, indent=2) + "\n")
print(json.dumps({k: validation[k] for k in
                  ("valid", "replay_byte_identical", "P2_held_out_holds", "P4_holds",
                   "raw_sha256", "replay_sha256")}, indent=1))
for c in cells_out:
    print(f"p={c['p']}: relations={c['relations']} identical={c['relations_identical_to_frozen_selector']} "
          f"targets_identical={c['targets_identical_to_frozen_selector']} "
          f"rejections={c['screen_rejections']} tail {c['screened_tail_rational_ops']} vs {c['frozen_selector_tail_rational_ops']} "
          f"tail_ok={c['tail_ok']} vacuous={c['vacuous']}")