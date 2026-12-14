# Resume: research/s4-lift-20261213, PR #2801
## Goal
Test selective affine lifting on 891 width-11 cases.
## Lead / hypothesis
All 45 candidates may be used without building their full affine rows.
## Spec
suite/research/s4_lift_20261213/protocol.txt pins all inputs and checks.
## State
Local compiler stopped due to memory pressure. Use public PR workflow to run the Rust and Lean tests.
## Next steps
Check the S4 lift replay job logs and compare checked rows.
## Runs in flight
No local runs. Check PR #2801 S4 lift workflow.
## Stop and success conditions
All fixed cases match baseline and independent span ranks. Stop and diagnose mismatches. Report all rows and costs.
