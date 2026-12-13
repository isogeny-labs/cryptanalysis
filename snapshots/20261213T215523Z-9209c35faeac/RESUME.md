# Resume: research/s4-bucket-check-20261213, PR #2772
## Goal
Measure exact regularity and quotient dimensions for the bucket construction.
## Lead / hypothesis
PR #2771 provides an asymptotic order. Small widths may regress.
## Spec
suite/research/s4_bucket_check_20261213/protocol.txt pins all inputs and checks.
## State
Generator and verifier in main.rs and verify.rs. Raw output in /tmp/T688out, copied into results.csv after verification.
## Next steps
From suite/research/s4_bucket_check_20261213 compile with exp build -- rustc --edition=2021 -O -C overflow-checks=yes --test main.rs -o /tmp/T688test and run exp compute -- /tmp/T688test --nocapture after checkpoint gate.
## Runs in flight
No detached jobs. Synchronous test in this session uses /tmp/T688out.
## Stop and success conditions
All twelve systems match the independent oracle. Stop and diagnose mismatches. Report all rows and storage.
