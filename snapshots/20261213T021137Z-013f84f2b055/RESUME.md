# Resume: cryptanalysis @ research/s4-grid-relations-20261212

## Goal
Determine if finite cubic multiset grids with any fixed quartic can be solved by a deterministic O(N^(5/3) polylog N) field-operation algorithm. PR #2730.
## Lead / hypothesis
Use a cubic multiplication matrix and inclusion-exclusion for maximal grids, then a low displacement representation with a strictly upper triangular operator for all other cases. Grevlex order is fixed and dependent columns must stay in place.
## Spec
suite/research/s4_grid_relations_20261212/protocol.txt frozen at 406b14a47. Eighteen deterministic fixtures. No experimental inputs from outside the repo.
## State
All 18 original measurements matched at a3ab09e65 after the adjugate orientation correction. Ten regressions for structured elimination are preserved in commit 3a6e708ab. Maximal width 20 took 11,780,142 operations versus 212,498,652 for the old hybrid. refinement.txt freezes a follow-up with factored products at equality and scalar streaming under a proven cost cap.
## Next steps
From 013f84f2b run suite/research/s4_grid_relations_20261212/verify.sh --record-selected under tools/benchrec.py, then replay via verify.sh without flags once tables exist.
## Runs in flight
Launching selected dispatch via the script on the local machine. Record path in suite/target/grid/record-name2. Each build uses exp build and the panel uses exp compute.
## Stop and success conditions
Require exact agreement on all coefficients, exact replay of original measurements and a worst case proof separate from measured results.
## Open questions
Do the factored products lower the maximal cost? What regression if any remains after selecting by rank?
