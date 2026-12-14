# Resume: research/s4-universal-20261213, PR after #2805
## Goal
Seek one universal graph coordinate and audit its costs.
## Lead / hypothesis
A quadratic coordinate may lower the cutoff but cost more columns.
## Spec
suite/research/s4_universal_20261213/protocol.txt pins all inputs and checks.
## State
Build slice under high memory pressure. Use public PR workflow to run the Rust and Lean tests.
## Next steps
Check the S4 graph replay job logs and compare checked rows.
## Runs in flight
No local runs. Check PR after #2805 S4 graph workflow.
## Stop and success conditions
All fixed cases match baseline and independent span ranks. Stop and diagnose mismatches. Report all rows and costs.
