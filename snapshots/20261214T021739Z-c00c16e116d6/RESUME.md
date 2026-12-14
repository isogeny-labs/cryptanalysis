# Resume: research/s4-direction-20261213, PR #2793
## Goal
Classify projective directions and test one extra row.
## Lead / hypothesis
A single row may fill the last missing direction from PR #2781.
## Spec
suite/research/s4_direction_20261213/protocol.txt pins all inputs and checks.
## State
Local compiler stopped due to memory pressure. Use public PR workflow to run the Rust and Lean tests.
## Next steps
Check the S4 direction replay job logs and compare checked rows.
## Runs in flight
No local runs. Check PR #2793 S4 direction workflow.
## Stop and success conditions
All fixed cases match baseline and independent span ranks. Stop and diagnose mismatches. Report all rows and costs.
