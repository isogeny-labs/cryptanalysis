# Resume: research/s4-adaptive-20261213, PR after #2807
## Goal
Reduce image setup cost and verify both bases.
## Lead / hypothesis
Multiply reduced rows and skip descendants of dependent multipliers.
## Spec
suite/research/s4_adaptive_20261213/protocol.txt pins all inputs and checks.
## State
Build slice under high memory pressure. Use public PR workflow to run the Rust and Lean tests.
## Next steps
Check the S4 graph replay job logs and compare checked rows.
## Runs in flight
No local runs. Check PR after #2807 S4 graph workflow.
## Stop and success conditions
All fixed cases match baseline and independent span ranks. Stop and diagnose mismatches. Report all rows and costs.
