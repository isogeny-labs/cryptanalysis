# Lane 6: selected generalized-Jacobian torsion-section split and rank census

## Does selected-section split or independent-rank yield exceed the full-fiber reference on held-out classes?

### Takeaway

No joint split/rank advantage survives the frozen S59 holdout cells. The tiny exact controls do show a curve-specific selection effect, but S59 rank is exactly split count in every nonempty cell, and all charged selected-section costs are higher. `[pcc:unverified]`

### Cited Findings

- On the exhaustive seven-point F5 control, selected divisors give 2 double-plus-single, 2 triple, and 2 mixed cases (4/6 fully split), while all 150 uniform divisors give 18 distinct, 24 double-plus-single, 6 triple, 72 mixed, and 30 degree-three-closed cases (48/150 fully split). Selected target/support ranks are 3/2 from four split rows, versus 5/6 from 48 uniform split rows. The order-three control gives selected 2/2 split versus uniform 10/50. These are exact small-curve results, not a scaling law. [Raw controls](../../research/prime_field_relation_execution_20261210/lanes/lane6/evidence/small.json) · [Analysis](../../research/prime_field_relation_execution_20261210/lanes/lane6/analysis.md) `[pcc:unverified]`
- Rosetta holdout selected/uniform fully split counts are 5/2 of 32 in replicate 101 and 4/7 of 32 in replicate 102; Archived F4 counts are 7/3 and 6/9, respectively. Every 95% Wilson interval overlaps the exact full-fiber neighborhood of 1/6, and no cell meets the frozen frequency-excess rule. [Per-cell table](../../research/prime_field_relation_execution_20261210/lanes/lane6/analysis.md) `[pcc:unverified]`
- Secondary pooled Rosetta selected and uniform counts are both 9/64 fully split; Archived F4 selected is 13/64 versus uniform 12/64. Selected 2-smooth counts are 43/64 versus uniform 38/64 on Rosetta, but 38/64 versus uniform 47/64 on Archived F4, reversing direction across fixtures. [Structured summary](../../research/prime_field_relation_execution_20261210/lanes/lane6/summary.json) `[pcc:unverified]`
- In every nonempty S59 cohort/arm, target-bearing independent rank and support-incidence rank both equal split-relation count. Thus rank/attempt is just split yield and rank/split is one; there is no independent-rank benefit beyond splitting. [Structural validation](../../research/prime_field_relation_execution_20261210/lanes/lane6/evidence/validation.json) · [Rank table](../../research/prime_field_relation_execution_20261210/lanes/lane6/analysis.md) `[pcc:unverified]`
- The exact full-fiber references are 0.166666666675 fully split on Rosetta and 0.166666666082 on Archived F4, with 2-smooth references 0.666666666675 and 0.666666666082. [Primary census](https://github.com/isogeny-labs/crypto/blob/048e72d1029e9e72df1a440a9fe8d907343ccc64/research/generalized_jacobian_degree_three_census_20261209/RESULTS.md) `[pcc:unverified]`
- The KB catalog was queried at revision `d47bbc4827ae4884b5df841f6110b2f2` but was stale for the December primary records; current committed sources govern, and a KB miss is not an absence claim. [Source receipt](../../research/prime_field_relation_execution_20261210/lanes/lane6/PROTOCOL.md) `[pcc:unverified]`

### Inferences

- The preregistered joint positive test fails in all four fixture/replicate holdout cells. The bounded useful-advantage hypothesis is negative; the small-field effect should be retained as an exact control, not extrapolated. [Decision table](../../research/prime_field_relation_execution_20261210/lanes/lane6/analysis.md) `[pcc:unverified]`
- The rank census is a generic relation-row diagnostic, not a completed fixed-factor-base logarithm solve. Fresh generic rows can all be independent without yielding an IC improvement. [Protocol rank definition](../../research/prime_field_relation_execution_20261210/lanes/lane6/PROTOCOL.md) `[pcc:unverified]`

### Gaps

- Each holdout replicate has only 32 classes; the panel does not enumerate the full S59 subgroup or estimate an asymptotic selected-section law.
- No fixed-factor-base end-to-end relation matrix, target descent, scalar recovery, or matched Pollard-rho run was performed.
- Development and replay cohorts are retained in raw output, but the primary frequency decision is intentionally the two holdout replicates.

## Is any bias free of hidden scalar information and cheaper than direct divisor sampling?

### Takeaway

The implementation selects from public coordinates without a target-scalar input, including on the biased tiny controls, but it is not cheaper. Selected evaluation adds substantial Miller-jet work, and total charged outer operations remain higher after shared witness recovery. `[pcc:unverified]`

### Cited Findings

- `selected_section` receives only `(a,b,p,r,target)`; target scalars are used solely to construct public fixtures and are not passed to selection, recovery, or rank functions. This is an implementation input audit, not a proof of statistical independence. [Rust evaluator](../../research/prime_field_relation_execution_20261210/lanes/lane6/src/main.rs) · [Custody rule](../../research/prime_field_relation_execution_20261210/lanes/lane6/inputs/lane6-seed-manifest.json) `[pcc:unverified]`
- Per selected evaluation on Rosetta, the charged cost is 3798 field multiplications, 8066 squarings, 135 inversions, 27 Miller doublings, 18 Miller additions, 120 jet multiplications, and 44 jet divisions; uniform evaluation uses 2 multiplications, 1 squaring, and no inversion/Miller/jet work. Archived F4 selected evaluation costs 6270/13270/222 with 48/26 Miller and 199/73 jet work, versus the same uniform 2/1/0. [Cost table](../../research/prime_field_relation_execution_20261210/lanes/lane6/analysis.md) `[pcc:unverified]`
- Including outer witness recovery, selected/uniform field multiplications per attempt are 3968.3125/163.4375 and 3960.0625/201.625 on the two Rosetta holdouts, and 6447.625/187 and 6430.1875/221.1875 on Archived F4. The exact ratios are approximately 24.28, 19.64, 34.48, and 29.07. [Report cost table](../../research/prime_field_relation_execution_20261210/lanes/lane6/REPORT.md) `[pcc:unverified]`
- Every arm averages one root call per attempt and has zero rejected divisors; setup, target construction, evaluation, recovery, matrix construction, linear algebra, and inversion correctness have separate receipts. [Summary](../../research/prime_field_relation_execution_20261210/lanes/lane6/summary.json) · [Validation](../../research/prime_field_relation_execution_20261210/lanes/lane6/evidence/validation.json) `[pcc:unverified]`
- Prior work proves the projected-success set is unchanged by kernel dithering; a surviving advantage would need cheaper discovery of the same projected decomposition rather than a larger relation set. [Projected-collapse preflight](../../research/gj_section_smoothness_20261209/PREFLIGHT.md) `[pcc:unverified]`

### Inferences

- The small-control bias is implementable without hidden scalar information, but it fails the cost gate and does not persist as a consistent S59 advantage. The selected variant is therefore not a useful direct-sampling replacement in this panel. [Report decision](../../research/prime_field_relation_execution_20261210/lanes/lane6/REPORT.md) `[pcc:unverified]`
- Missing root-internal counters cannot reverse the outer-cost ordering: selected and uniform arms each make one recovery root call, while selected adds the charged Miller evaluation. Unknown internal work is not zero and no complete total is claimed. [Accounting limit](../../research/prime_field_relation_execution_20261210/lanes/lane6/PROTOCOL.md) `[pcc:unverified]`

### Gaps

- `RadicalRootCtx` and `residual_walk::sqrt_mod` internal operations are unpriced, so complete operation totals and a qualified speed ratio remain unavailable.
- Wall times come from an unreserved host with co-runners and are diagnostic only; no Tier 0/1 timing claim exists.
- Public-input audit establishes the absence of a hidden scalar argument in this implementation, not a theorem that every possible selected-section bias is scalar-independent.

## How do the exact negation parity constraints affect interpretation?

### Takeaway

Negation forces even splitting-type counts only on a population closed under `T -> -T`. The exhaustive small controls satisfy that rule; every frozen S59 cohort is nonclosed with zero negation pairs, so bounded odd counts are permissible and parity must not be confused with sampling error. `[pcc:unverified]`

### Cited Findings

- For the inversion-invariant shift, `D(-T)=iota(D(T))`; on the full nonidentity odd-prime subgroup, negation has no fixed point and every splitting-type count is even. In degree three the S59 full-population factorial target is unattainable, with minimum discrepancy `1/(r-1)`. [Primary symmetry argument](https://github.com/isogeny-labs/crypto/blob/048e72d1029e9e72df1a440a9fe8d907343ccc64/research/generalized_jacobian_degree_three_census_20261209/SECTION_SYMMETRY.md) `[pcc:unverified]`
- All exhaustive small-control category counts are even: order-seven selected has 2 double-plus-single, 2 triple, and 2 mixed; the order-three selected row has 2 double-plus-single. [Raw controls](../../research/prime_field_relation_execution_20261210/lanes/lane6/evidence/small.json) `[pcc:unverified]`
- Each S59 fixture passes 257/257 coefficient, category, and signed-support inversion checks. Every development, holdout, and replay cohort has zero `T/-T` pairs and is not closed under negation. [Validation](../../research/prime_field_relation_execution_20261210/lanes/lane6/evidence/validation.json) · [Closure table](../../research/prime_field_relation_execution_20261210/lanes/lane6/analysis.md) `[pcc:unverified]`

### Inferences

- An odd category count in a 32-class nonclosed holdout sample is not evidence against inversion equivariance. Conversely, passing sampled inversion checks does not replace the exact full-subgroup parity argument. [Symmetry source](https://github.com/isogeny-labs/crypto/blob/048e72d1029e9e72df1a440a9fe8d907343ccc64/research/generalized_jacobian_degree_three_census_20261209/SECTION_SYMMETRY.md) · [Checks](../../research/prime_field_relation_execution_20261210/lanes/lane6/evidence/validation.json) `[pcc:unverified]`
- Wilson intervals quantify finite-sample uncertainty; the parity gap is an exact full-population arithmetic constraint. They answer different questions and should not be combined into a claimed asymptotic discrepancy. [Protocol](../../research/prime_field_relation_execution_20261210/lanes/lane6/PROTOCOL.md) `[pcc:unverified]`

### Gaps

- No full S59 selected-subgroup enumeration was performed, so the exact full-population split count and its actual distance from 1/6 remain unknown.
- The parity argument does not determine a limiting frequency and does not cover a different degree shift, weighted sampling, or a population with rational two-torsion without a separate analysis.
- No new theorem is claimed; the existing partial Lean coefficient proof and remaining geometric obligations are mapped in [PROOF_MAP.md](../../research/prime_field_relation_execution_20261210/lanes/lane6/PROOF_MAP.md). `[pcc:unverified]`
