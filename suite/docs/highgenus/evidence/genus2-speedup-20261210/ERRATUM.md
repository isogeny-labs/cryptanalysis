# Harness erratum: invalid first campaign

The first campaign used the copied genus-3 size tuple 18/21/24/27 in
`make_seeds.py`, while `PREREG.md` froze 16/20/24/28. The mismatch was observed
in the live log and the process was stopped after 93 rows. Those rows are not
selected, fitted or cited as the frozen result. `[pcc:unverified]`

The raw reports and environment are retained as `invalid-runs.jsonl` and
`invalid-environment.json`. Benchrec record `20261210T1724Z-genus2-walk-fast-comb`
is closed as `invalid`. The generator now emits the registered sizes, and the
corrected `seeds.json` is committed before a new campaign under a new record.
`[pcc:unverified]`
