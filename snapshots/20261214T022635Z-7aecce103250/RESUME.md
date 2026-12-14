# Resume: research/s4-extension-20261213, PR #2797
## Goal
Determine extension sizes at degree w-2.
## Lead / hypothesis
Lower degree pivots may reduce the number of extra rows required in #2793.
## Spec
suite/research/s4_extension_20261213/protocol.txt pins all inputs and checks.
## State
Local compiler stopped due to memory pressure. Use public PR workflow to run the Rust and Lean tests.
## Next steps
Check the S4 extension replay job logs and compare checked rows.
## Runs in flight
No local runs. Check PR #2797 S4 extension workflow.
## Stop and success conditions
All fixed cases match baseline and independent span ranks. Stop and diagnose mismatches. Report all rows and costs.
