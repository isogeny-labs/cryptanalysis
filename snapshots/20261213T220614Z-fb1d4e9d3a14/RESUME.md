# Resume: research/s4-row-span-20261213, PR #2775
## Goal
Check optimal regularity by degree-filtered row elimination.
## Lead / hypothesis
The filtered span of PR #2772 may expose lower heads at preprocessing cost.
## Spec
suite/research/s4_row_span_20261213/protocol.txt pins all inputs and checks.
## State
Generator and verifier in main.rs. Raw output in /tmp/T689out, copied into results.csv after verification.
## Next steps
From suite/research/s4_row_span_20261213 compile with exp build -- rustc --edition=2021 -O -C overflow-checks=yes --test main.rs -o /tmp/T689test and run exp compute -- /tmp/T689test --exact filtered_pairs --nocapture after checkpoint gate.
## Runs in flight
No detached jobs. Synchronous test in this session uses /tmp/T689out.
## Stop and success conditions
All twelve systems match baseline and reverse-order ranks. Stop and diagnose mismatches. Report all rows and storage.
