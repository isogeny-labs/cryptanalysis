# Frozen predictions for the lane 3 RPT successor

Frozen with `PROTOCOL.md` before successor candidate source and experiment
execution. All outcomes remain `[pcc:unverified]`.

1. **Exactness:** the row-wise resultant/product-tree reporter will return the
   same ordered indexed occurrences as explicit truth on every frozen prefix
   and on both `2 x 2` empty/planted controls. Resultant zeros on the
   difference branch or at equal abscissae may create extra selected leaves,
   but direct leaf verification will reject them. A direct hit with nonzero
   resultant is a correctness failure.
2. **Full actual rectangles:** the signed-pair arm will return 50 hits; the
   residual and held translated arms will return 18 and 17 hits. Their target
   intersections will contain one and two unique eight-label rows respectively,
   with the frozen first row IDs in `inputs.json`. These are prior replay
   expectations, not new supply estimates.
3. **Empty and planted controls:** each full `24 x 24` or `16 x 16` truth table
   is expected to contain both a `2 x 2` all-miss block and a `2 x 2` block with
   a hit. The empty RPT output will be exactly empty and the planted RPT output
   will equal explicit truth. If a shape is absent, that control is
   inconclusive rather than silently replaced.
4. **Cost:** the candidate will not meet strict fully charged `o(n^2)` work.
   It constructs one degree-`O(512)` resultant per row and performs one root
   gcd against a degree-`n` product per row. Actual naive field work is expected
   to scale quadratically for fixed `D_512` once row-gcd work dominates, and the
   idealized fast row-wise version remains `O~(n^2)`. This rejects the tested
   RPT architecture only; it is not a general cross-cell, SAT/FFT,
   distinct-only or restricted-`E2` lower bound.
5. **Selectors and mutations:** every nonconstant product-tree child will be
   followed to all zero leaves, including repeated abscissae. False empty,
   dropped-child, wrong-sign, wrong-index and overlapping-support mutations
   will be rejected.
6. **Lean:** the abstract common-root and product/child-selector lemmas will
   build with standard Lean/Mathlib foundations. The concrete quotient
   recurrence and Rust equivalence are expected to remain an explicitly named
   partial-formalization gap unless completed without holes.
7. **Next action:** if exactness passes but the cost gate fails, the next
   discriminating candidate must share work across rows or exploit the actual
   signed-pair/translated structure, with the same exact-output and charged-cost
   gates. Repeating RPT, APB(w), a pointwise scan or a supply census will not
   address that gap.
