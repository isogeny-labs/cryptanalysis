# Resume: cryptanalysis @ research/s4-grid-relations-20261212

## Goal
Determine if finite cubic multiset grids with any fixed quartic can be solved by a deterministic O(N^(5/3) polylog N) field-operation algorithm. PR #2730.
## Lead / hypothesis
Use a cubic multiplication matrix and inclusion-exclusion for maximal grids, then a low displacement representation with a strictly upper triangular operator for all other cases. Grevlex order is fixed and dependent columns must stay in place.
## Spec
suite/research/s4_grid_relations_20261212/protocol.txt frozen at 406b14a47. Eighteen deterministic fixtures. No experimental inputs from outside the repo.
## State
All measurements are recorded. The first comparison is at 3a6e708ab, with ten structured regressions. The follow-up at 0595f55c8 has six lower counts and twelve ties. Maximal width 20 used 4,358,999 operations against 212,498,652. Moved the dispatch into an independently tested function.
## Next steps
Replay suite/research/s4_grid_relations_20261212/verify.sh and complete the mathematical report and local gates. All four TSV tables and the five unit tests must pass.
## Runs in flight
Replaying with verify.sh, no records to create. Builds use exp build, counted replay uses exp compute.
## Stop and success conditions
Match every coefficient and table entry and provide the written argument covering all fixed quartics, no unrelated CLI edits.
## Open questions
What structure can reduce the highest remaining exponent?
