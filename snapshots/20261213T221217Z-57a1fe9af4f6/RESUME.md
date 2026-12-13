# Resume: research/s4-one-round-20261213, PR #2778
## Goal
Measure one round of variable multiples on both finite inputs.
## Lead / hypothesis
The extended span of PR #2775 may expose lower heads at preprocessing cost.
## Spec
suite/research/s4_one_round_20261213/protocol.txt pins all inputs and checks.
## State
All twelve profiles completed on commit 17404f4c4. Eight deficits shrank, no cutoff fell. Replaying the full script.
## Next steps
From suite/research/s4_one_round_20261213 compile with exp build -- rustc --edition=2021 -O -C overflow-checks=yes --test main.rs -o /tmp/T691test and run exp compute -- /tmp/T691test --exact one_round_pairs --nocapture after checkpoint gate.
## Runs in flight
No detached jobs. Synchronous test in this session uses /tmp/T691out.
## Stop and success conditions
All twelve systems match baseline and independent span ranks. Stop and diagnose mismatches. Report all rows and storage.
