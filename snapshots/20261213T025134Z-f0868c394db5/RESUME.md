# Resume: cryptanalysis @ research/s4-grid-blocks-20261212

## Goal
Prove and measure a deterministic O(w^(2+log2 7)) method for the cubic multiset grid and any fixed quartic. PR #2734 follows PR #2733.
## Lead / hypothesis
A shear enables one strictly degree-decreasing shift. Eliminate rows in degree blocks, reconstruct original pivots using diagonal products, and recover only the O(w) tails via two coupled descending systems.
## Spec
suite/research/s4_grid_blocks_20261212/protocol.txt frozen at fa14226b6 with the same 18 original cases and 20 prospectively frozen rows used in PR #2733. These are deterministic prefixes and were already measured with the earlier methods.
## State
Rust prototype at d01510d87. All three Rust tests passed on the prototype including the final instrumentation at f0868c394. No block measurements yet. The proof covers all degree-four leading monomials, zero and dependent columns and the full coefficient output.
## Next steps
Run suite/research/s4_grid_blocks_20261212/verify.sh --test. Run --record under tools/benchrec.py after the tests pass. Use verify.sh without flags to replay once results.tsv and stages.tsv exist.
## Runs in flight
Build and test through exp build and exp compute. The #2733 clean replay passed and that PR is ready. Running verify.sh --record with record path in suite/target/blocks/record-name.
## Stop and success conditions
Compare complete coefficient lists, profile decisions and all field counts by stage. Publish regressions even when the written upper bound improves.
## Open questions
Can the observed overhead of the block approach be contained in a selector with the same bound?
