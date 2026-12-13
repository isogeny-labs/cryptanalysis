# Resume: cryptanalysis @ research/s4-shared-grid-regularity-20261212

## Goal
Make the fixed finite-grid S4 algebra study replayable in Rust in PR #2725.
## Lead / hypothesis
A shared coordinate set can be described by Hasse products on the coefficients of a monic cubic. Compare the full reduced basis with one produced by closure under multiplication.
## Spec
suite/research/s4_shared_grid_20261212/README.md and compare.rs specify the exploratory fixtures, operation model and exact equality checks. No PRNG. Use the prior deterministic tables only, including the empty cases. Baseline is suite f4_fp in grevlex.
## State
The original external study at 500e4ac2051cb124f525279078343b7cbc6f9ec9 was copied in. Width 14 had 629 ordered points and 124 orbits, with counts in results.tsv and closure.tsv in that directory. [pcc:unverified]
## Next steps
Build with cargo build --locked --release --manifest-path suite/Cargo.toml --example s4_shared_grid from this checkout, then run suite/research/s4_shared_grid_20261212/verify.sh. Review the diff and mark PR ready after checks.
## Runs in flight
None.
## Stop and success conditions
One fixed-input replay only. Reject any dropped pairs, wrong roots, unequal bases or count drift. No changes to public commands or benchmarks.
## Open questions
Can degree and arithmetic benefits be separated from the cost of obtaining a common output representation?
