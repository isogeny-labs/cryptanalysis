# Resume: research/s4-qbudget-20261213, PR after #2819
## Goal
Determine regularity thresholds and minimum filtered equation counts.
## Lead / hypothesis
Combine #2816 staircases with #2819 flats. Test cheap eight-coordinate lists.
## Spec
suite/research/s4_qbudget_20261213/protocol.txt pins all inputs and checks.
## State
Use capped local jobs and replay on the public PR.
## Next steps
Run ./verify.sh under the spec directory and inspect the PR qbudget jobs.
## Runs in flight
No local runs. Check PR after #2819 S4 graph workflow.
## Stop and success conditions
All fixed cases match baseline and independent span ranks. Stop and diagnose mismatches. Report all rows and costs.
