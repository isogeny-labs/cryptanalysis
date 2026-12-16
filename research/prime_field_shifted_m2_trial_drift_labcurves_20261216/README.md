# The shifted-m2 hybrid at the lab's M31 and M61 curves (addendum to PR isogeny-labs/cryptanalysis#2947)

Status: complete (retrospective addendum). Decision: obstructed at lab sizes — the arm is exact at M31 (8 of 8 logs recovered) and costs 3.5e5 to 1.3e6 times rho there; no subgroup base exists for it on the lab's M61 curve.

`REPORT.md` carries the tables and reading; `PROTOCOL.md` the (retrospective) hypothesis, predictions and falsifiers; `SEEDS.json` the seeds; `data/bench.jsonl` and `data/solves.jsonl` the measurements; `lean/YieldModel.lean` the core-Lean counting lemma with `axioms.txt`; the crate lives in `research/prime_field_shifted_m2_trial_drift_20261215/native/trial-drift` (`bench`, `drift-one` subcommands).

Every number is an unverified assertion tagged `[pcc:unverified]`; no `PCC-*` id is minted; no speed, sub-rho or NIST-size claim.
