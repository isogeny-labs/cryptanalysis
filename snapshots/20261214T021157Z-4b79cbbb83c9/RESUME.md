# Resume: research/s4-collision-20261213, PR #2781
## Goal
Check the degree w-1 map and its lower degree corrections.
## Lead / hypothesis
A rank crossover at width 12 from PR #2779 may expose earlier regularity drops.
## Spec
suite/research/s4_collision_20261213/protocol.txt pins all inputs and checks.
## State
Local compiler stopped due to memory pressure. Use public PR workflow to run the Rust and Lean tests.
## Next steps
Check the S4 collision replay job logs and compare checked rows.
## Runs in flight
No local runs. Check PR #2781 S4 collision workflow.
## Stop and success conditions
All fixed cases match baseline and independent span ranks. Stop and diagnose mismatches. Report all rows and costs.
