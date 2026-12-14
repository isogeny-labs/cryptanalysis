# Resume: research/s4-selector-20261213, PR after #2811
## Goal
Use quotient pivot gaps to select a minimal graph before building.
## Lead / hypothesis
Iterated rank bounds may be tight on all 891 cases.
## Spec
suite/research/s4_selector_20261213/protocol.txt pins all inputs and checks.
## State
Build slice under high memory pressure. Use public PR workflow to run the Rust and Lean tests.
## Next steps
Check the S4 graph replay job logs and compare checked rows.
## Runs in flight
No local runs. Check PR after #2811 S4 graph workflow.
## Stop and success conditions
All fixed cases match baseline and independent span ranks. Stop and diagnose mismatches. Report all rows and costs.
