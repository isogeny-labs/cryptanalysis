# Resume research/s4-orbitbase-20261214 after #2847
## Goal
Sharp quadratic tables retaining elementary coordinates over finite fields.
## Lead / hypothesis
Use distinct orbit sums and representative coefficients, then augment 1,u,v,r greedily.
## Spec
suite/research/s4_orbitbase_20261214/protocol.txt freezes accounting and cases.
## State
Use /tmp/T750 for reproduction and see protocol.txt for controls.
## Next steps
Run ./replay.sh in the research directory once present. Use exp build and exp compute locally.
## Runs in flight
No outstanding local jobs at this checkpoint. Check PR #2848.
## Stop and success conditions
Prove counts and closure, verify characteristic 2 and 3 controls and full F13 panel.
