# Lane 3 successor: cross-cell resultant/product-tree `Report_T`

## Does the exact RPT discriminator recover misses and selectors on the actual rectangles?

Yes for correctness on the frozen public toy panel, but no for the required cost. The Rust candidate computes `R_a(X)=Res_Z(D_512(Z),S_3(a,X,Z))` without Dickson-root enumeration, uses root/child gcds on the actual right-list product tree, and directly verifies every selected leaf. All prefixes and all six empty/planted `2 x 2` controls match explicit ordered occurrences exactly. `[pcc:unverified]`

- Full signed-pair output: 50 hits from the actual `24 x 24` rectangle; 100 resultant zero leaves include 50 difference-only candidates, all handled by direct leaf checks — [evidence](../research/prime_field_relation_next_20261211/report_t/evidence.json), [Rust](../research/prime_field_relation_next_20261211/report_t/src/main.rs).
- Full translated outputs: 18 residual and 17 held hits from the actual `16 x 16` rectangles; independent scalar Euclidean-resultant controls have zero mismatches — [report §§2--4](../research/prime_field_relation_next_20261211/report_t/REPORT.md).
- The residual empty control has two zero leaves but zero sum hits, demonstrating why resultant selectors are not emitted without point verification.
- False-empty, dropped-child, wrong-sign, wrong-index, overlap and false-final-empty mutations are rejected.

## Does it support exact eight-label replay?

Yes on both frozen coordinate targets. The residual intersection has one row and the held target has two, equal to direct `50 x 256` truth and the frozen lane 3 row IDs. Every row replays eight distinct signed public base-coordinate terms to the target without using a scalar logarithm. `[pcc:unverified]`

## Does it meet fully charged `o(n^2)` work?

No. The full signed-pair RPT candidate charges 271,605,016 field operations; residual and held translated candidates including translation/intersection/replay charge 180,839,099 and 180,826,122. All polynomial products, divisions, gcds, tree coefficients, selected leaves and replay operations are counted; explicit truth is separate. `[pcc:unverified]`

The decisive obstruction is architectural rather than the naive constant: `n` independent row resultants each perform a root gcd against a degree-`n` product. Fast arithmetic still gives `O-tilde(n^2)` for fixed `D_512`, not strict `o(n^2)`; empty instances cannot benefit from output-sensitive child pruning. This is `NEGATIVE_COST_RPT` only for the row-wise RPT construction. It does not generalize APB(w) to cross-cell resultants/products, SAT/FFT, distinct-only lists or restricted `E2` rectangles.

## Lean and failed attempts

Ten abstract Lean declarations build under Lean 4.35.0 with only `[propext, Classical.choice, Quot.sound]`. They cover common-root resultant vanishing, nonzero-product misses, left/right child recovery and coprime product-tree leaf exclusion. The concrete gcd certificate exposes `hspecialize` as an unproved bivariate-to-scalar resultant premise. The nine-round quotient recurrence, concrete `E40` instantiation, Rust equivalence and cost wrapper remain partial. `[pcc:unverified]` See [proof map](../research/prime_field_relation_next_20261211/report_t/lean4_receipt.json).

The first full Rust run failed at `n=12` because `S_3` mistakenly used curve coefficient `+3` instead of `-3`; the correction and regression are preserved in [DEVIATIONS](../research/prime_field_relation_next_20261211/report_t/DEVIATIONS.md). Initial Lean zero-polynomial and scalar/bivariate mistakes were likewise corrected rather than cited. Final evidence and replay have identical SHA-256 `83a784b92b62a462f318e0956d35be8c1029b2fd719095846987ed802f904c32`.

## Next action

Freeze a cross-row or genuinely `E2`-structured successor that avoids `n` independent degree-`n` root gcds. Require the same exact selectors, empty/planted controls and eight-label replay, and kill it if it materializes `n` row remainders or a dense `n^2` bivariate state. Do not repeat RPT, APB(w), SAT or a supply census. `[pcc:unverified]`
