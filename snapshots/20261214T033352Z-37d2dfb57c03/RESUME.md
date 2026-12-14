# Resume: research/s4-symbolic-20261213, PR after #2806
## Goal
Construct plain and graph relations from the grid and quartic alone.
## Lead / hypothesis
A quadratic coordinate may lower the cutoff but cost more columns.
## Spec
suite/research/s4_symbolic_20261213/protocol.txt pins all inputs and checks.
## State
Build slice under high memory pressure. Use public PR workflow to run the Rust and Lean tests.
## Next steps
Check the S4 graph replay job logs and compare checked rows.
## Runs in flight
No local runs. Check PR after #2806 S4 graph workflow.
## Stop and success conditions
All fixed cases match baseline and independent span ranks. Stop and diagnose mismatches. Report all rows and costs.
