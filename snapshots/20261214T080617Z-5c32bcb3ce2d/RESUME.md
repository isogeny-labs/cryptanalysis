# Resume research/s4-factorgrid-20261213 after #2845
## Goal
Cheaper compact tables on 106483 input cases.
## Lead / hypothesis
Use coprime factors and local stabilizer averages in blocks through dimension 12.
## Spec
suite/research/s4_factorgrid_20261213/protocol.txt fixes inputs and accounting.
## State
39 hashes matched at 13756969 products. Full digest checked. See summary.txt and costs.csv.
## Next steps
Run ./replay.sh /tmp/T748 in the research directory to keep tables. Use exp build and exp compute.
## Runs in flight
No outstanding local jobs at this checkpoint. Check PR #2846.
## Stop and success conditions
Prove ideal equality and cubic closure. Check all 106483 dimensions and matched costs independently.
