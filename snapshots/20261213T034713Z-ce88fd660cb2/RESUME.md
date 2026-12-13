# Resume: cryptanalysis @ research/s4-grid-peel-20261212

## Goal
Use complete root slices and correction columns to compute reduced multiset bases at positive defect in Rust. Compare against PR #2733 and #2734. Scope is standalone polynomial algebra.
## Lead / hypothesis
Subtract the leading monomial normal form on complete slices, interpolate on the residual points, and assemble full coefficients after selecting pivots. If b <= 5w, O(w) columns of length O(w²) on O(w) remaining rows suffice.
## Spec
suite/research/s4_grid_peel_20261212/protocol.txt frozen at 0a2220787, actual fresh inputs and all prior tables pinned at aef8ef9f6. Original 38 cases plus 20 new rows up to width 32 and including F16 and F27.
## State
PR #2738 follows merged #2737 (1827efced). The first test at d5d8bbd87 found an unreduced degree-w boundary term after slice division. The extra pass at bf960545f passes all four Rust tests. First panel invalid, recorded at e07bdaf50. The width-23 ternary domain contains -1 and is maximal. The corrected driver uses the prime-subfield trace constants there with the same selection rule. All frozen rows unchanged.
## Next steps
Run suite/research/s4_grid_peel_20261212/verify.sh --test. Use --record under benchrec after the tests pass. Call verify.sh to compare all four tables byte for byte after recording.
## Runs in flight
All five Rust controls passed at b2dbed74c. Panel complete at ce88fd660. 28 lower and 30 equal, all coefficients agree. Closed record 20261213T0334Z-s4-grid-peel. New family test at 23aec758f. Replay all four tables byte for byte via verify.sh with exp build and exp compute. See suite/target/peel/record-name for the benchmark path.
## Stop and success conditions
All exact bases and previous stage counts must agree. Report all regressions. Target 25% lower operation totals on the original near and interior families.
## Open questions
Can we handle an arbitrary linear residual with quadratically many points at quartic cost?
