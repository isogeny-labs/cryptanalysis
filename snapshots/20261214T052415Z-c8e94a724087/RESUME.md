# Resume: research/s4-affine-20261213, PR after #2821
## Goal
Determine degree-three affine span minima.
## Lead / hypothesis
Count affine multiples and exploit degree falls on #2821 compact systems.
## Spec
suite/research/s4_affine_20261213/protocol.txt pins all inputs and checks.
## State
Use capped local jobs and replay on the public PR.
## Next steps
Run ./verify.sh under the spec directory and inspect the PR affine jobs.
## Runs in flight
No local runs. Check PR after #2821 S4 graph workflow.
## Stop and success conditions
All fixed cases match baseline and independent span ranks. Stop and diagnose mismatches. Report all rows and costs.
