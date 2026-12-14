# Resume: research/s4-support-20261213, PR #2800
## Goal
Measure mandatory support for 891 width-11 cases.
## Lead / hypothesis
The kernel support may force every candidate in #2798.
## Spec
suite/research/s4_support_20261213/protocol.txt pins all inputs and checks.
## State
Local compiler stopped due to memory pressure. Use public PR workflow to run the Rust and Lean tests.
## Next steps
Check the S4 support replay job logs and compare checked rows.
## Runs in flight
No local runs. Check PR #2800 S4 support workflow.
## Stop and success conditions
All fixed cases match baseline and independent span ranks. Stop and diagnose mismatches. Report all rows and costs.
