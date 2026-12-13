# Resume: cryptanalysis @ research/s4-grid-rank-profile-20261212

## Goal
Test whether recursive ordered elimination gives a strictly subquadratic arithmetic bound for coefficient-grid ideals. PR #2728.
## Lead / hypothesis
The quartic bounds both dimensions by O(w^2). Use recursive rank factorization, rectangular seven-product multiplication and triangular solves to recover actual coefficients.
## Spec
suite/research/s4_rank_profile_20261212/protocol.txt frozen at 120e9339af6dd05cdc8be716fae4f79dfe4dd3bc. Identical algebra fixtures as in the earlier local study at 11dd2deee09a893836ea0d11f36e1ba8598dd878. No random inputs.
## State
Ten pinned layouts in baseline/fixtures.tsv with saved reduced bases, baseline/ and stage counters pinned by sources.sha256. Four tests passed after fixing the independent scalar reference.
## Next steps
Run suite/research/s4_rank_profile_20261212/verify.sh --record-hybrid once if the outputs do not yet exist, otherwise suite/research/s4_rank_profile_20261212/verify.sh. Review counts at all sizes and write the arithmetic proof before promoting PR #2728.
## Runs in flight
None. Initial factorization results are in results.tsv and stages.tsv. Second rule frozen at 041b0db5d2 with the extra arm in refinement.txt.
## Stop and success conditions
Require every pinned coefficient and stage baseline to match, retain all regressions, state the field model and record an independent proof of the bound. No production command changes.
## Open questions
Which stage accounts for the largest remaining field cost?
