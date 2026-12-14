# Resume research/multiset-packing-20261214 after #2880
## Goal
Minimize the degree-ten count.
## Lead / hypothesis
Use disjoint covers with full support kernel vectors.
## Spec
suite/research/multiset_packing_20261214/protocol.txt freezes accounting and cases.
## State
Use /tmp/T783 for reproduction and see protocol.txt for controls.
## Next steps
Run ./replay.sh in the research directory once present. Use exp build and exp compute locally.
## Runs in flight
No outstanding local jobs at this checkpoint. Check PR #2881.
## Stop and success conditions
Prove sharp bounds, verify degree profiles and equivalent row bases.
