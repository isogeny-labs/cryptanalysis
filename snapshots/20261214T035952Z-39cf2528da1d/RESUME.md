# Resume: research/s4-fourth-20261213, PR after #2810
## Goal
Test a fourth quadratic coordinate and audit every output.
## Lead / hypothesis
A fourth quadratic may attain the absolute substitution bound.
## Spec
suite/research/s4_fourth_20261213/protocol.txt pins all inputs and checks.
## State
Build slice under high memory pressure. Use public PR workflow to run the Rust and Lean tests.
## Next steps
Check the S4 graph replay job logs and compare checked rows.
## Runs in flight
No local runs. Check PR after #2810 S4 graph workflow.
## Stop and success conditions
All fixed cases match baseline and independent span ranks. Stop and diagnose mismatches. Report all rows and costs.
