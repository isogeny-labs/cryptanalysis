# Resume: research/s4-menu-20261213, PR after #2804
## Goal
Measure graph coordinate cutoffs and costs.
## Lead / hypothesis
A quadratic coordinate may lower the cutoff but cost more columns.
## Spec
suite/research/s4_menu_20261213/protocol.txt pins all inputs and checks.
## State
Local compiler stopped due to memory pressure. Use public PR workflow to run the Rust and Lean tests.
## Next steps
Check the S4 graph replay job logs and compare checked rows.
## Runs in flight
No local runs. Check PR after #2804 S4 graph workflow.
## Stop and success conditions
All fixed cases match baseline and independent span ranks. Stop and diagnose mismatches. Report all rows and costs.
