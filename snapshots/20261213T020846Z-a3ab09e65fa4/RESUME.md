# Resume: cryptanalysis @ research/s4-grid-relations-20261212

## Goal
Determine if finite cubic multiset grids with any fixed quartic can be solved by a deterministic O(N^(5/3) polylog N) field-operation algorithm. PR #2730.
## Lead / hypothesis
Use a cubic multiplication matrix and inclusion-exclusion for maximal grids, then a low displacement representation with a strictly upper triangular operator for all other cases. Grevlex order is fixed and dependent columns must stay in place.
## Spec
suite/research/s4_grid_relations_20261212/protocol.txt frozen at 406b14a47. Eighteen deterministic fixtures. No experimental inputs from outside the repo.
## State
Rust prototype at 4342a47db. The first three controls passed. The maximal-set test found a transposed adjugate cofactor in direct.rs at 4342a47db. Fixed the cofactor orientation and added a minimal companion test, then all five tests passed at a3ab09e65. No fixture counts reported yet. Raw outputs will be results.tsv and stages.tsv alongside the prototype.
## Next steps
Run suite/research/s4_grid_relations_20261212/verify.sh --test, then record the 18-fixture comparison via tools/benchrec.py and suite/research/s4_grid_relations_20261212/verify.sh --record. Use verify.sh without arguments to replay once recorded.
## Runs in flight
Launching suite/research/s4_grid_relations_20261212/verify.sh --record on the local host. The benchmark record path is captured in suite/target/grid/record-name. The wrapper places each build in exp build and the numerical comparison in exp compute on the batch CPU set.
## Stop and success conditions
Check all coefficients, compare actual stage totals, preserve regressions, write the bound including construction, rank defects and minimal-head recovery. No CLI changes.
## Open questions
Does the measured gain of the direct formula persist under arbitrary leading monomials? Which term dominates at intermediate solution counts?
