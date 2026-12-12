# Lane 6: selected generalized-Jacobian torsion-section split and rank census

**Decision: negative for a useful selected-section advantage on the frozen panel.** The exact controls and every frozen S59 case completed; all mathematical guards, A/A checks, structural validation, and exact replay excluding nanosecond timings passed. No PCC claim, end-to-end ECDLP recovery, or qualified speedup is made. All results below are producer-side `[pcc:unverified]`.

## Question and frozen inputs

The lane tests whether the public inversion-invariant degree-three torsion section improves fully split yield or independent relation rank over uniform full-fiber selection, and whether any such improvement avoids hidden scalar information and is cheaper than direct divisor sampling. `[pcc:unverified]`

The [protocol](PROTOCOL.md), [predictions](PREDICTIONS.md), [pre-outcome amendment](AMENDMENT-20261210.md), and [lane seed manifest](inputs/lane6-seed-manifest.json) were frozen and checkpointed before outcomes. The exact input fixture has 771 unique stream rows and seed values: 192 development cases (replicates 1/2/3), 64 holdout cases (replicates 101/102), and one replay case, evaluated on both S59 fixtures. No case was truncated, rerolled, or replaced. [Input validation](evidence/input-validation.json) `[pcc:unverified]`

For nonzero odd-order `T`, the evaluator uses `R=-T` and `h=x^2+u*x+v*y+w` with `h(R)=0`. The residual divisor has elliptic sum `T`; Miller jets modulo `t^3`, `t=x/y`, select the unique `r`-torsion rigidification. The selected function receives only public curve data and target coordinates. Each target is paired across selected, uniform-fiber, independently randomized, and uniform A/A arms. [Rust source](src/main.rs) `[pcc:unverified]`

## Exact small-field controls

The two F5 controls were enumerated exhaustively, including all 25 full-fiber `(u,v)` choices per class. Fully split signed points were recovered with multiplicity and their elliptic sums replayed. `[pcc:unverified]`

| control | arm | attempts | distinct | double+single | triple | mixed degree 2 | degree 3 closed | split | 2-smooth | target rank | support rank |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| order 7 | selected | 6 | 0 | 2 | 2 | 2 | 0 | 4/6 | 6/6 | 3 | 2 |
| order 7 | uniform | 150 | 18 | 24 | 6 | 72 | 30 | 48/150 | 120/150 | 5 | 6 |
| order-3 subgroup | selected | 2 | 0 | 2 | 0 | 0 | 0 | 2/2 | 2/2 | 1 | 1 |
| order-3 subgroup | uniform | 50 | 4 | 6 | 0 | 26 | 14 | 10/50 | 36/50 | 4 | 4 |

The seven-point selected census exactly reproduced the prior development control, and the uniform census reproduced the published 18/24/6/72/30 category counts. The small controls therefore show a real **finite, curve-specific selection effect**, not a held-out advantage: selected split rates are high on these tiny curves, while their relation rows also exhibit dependencies (order-seven selected target rank 3 and support rank 2 from four split rows). No large-field law is inferred from them. [Raw small control](evidence/small.json) · [Compact analysis](analysis.md) `[pcc:unverified]`

## S59 holdout split and rank census

The exact full-fiber references are 0.166666666675 fully split and 0.666666666675 2-smooth on Rosetta, and 0.166666666082 fully split and 0.666666666082 2-smooth on Archived F4. These are exact census fractions rounded to twelve decimals, not fitted probabilities. [Primary census](https://github.com/isogeny-labs/crypto/blob/048e72d1029e9e72df1a440a9fe8d907343ccc64/research/generalized_jacobian_degree_three_census_20261209/RESULTS.md) `[pcc:unverified]`

Each cell below has 32 held-out classes. Intervals are two-sided 95% Wilson intervals. `rank` is exact rank of signed rows `sum(support)-T=0 mod r`; `support rank` deletes the target column. `[pcc:unverified]`

| fixture | replicate | arm | distinct/double/triple | mixed | degree 3 | fully split rate [95%] | 2-smooth rate [95%] | rank | support rank |
|---|---|---|---|---:|---:|---|---|---:|---:|
| Rosetta | 101 | selected | 5/0/0 | 17 | 10 | 0.1562 [0.0686,0.3175] | 0.6875 [0.5143,0.8205] | 5 | 5 |
| Rosetta | 101 | uniform | 2/0/0 | 15 | 15 | 0.0625 [0.0173,0.2015] | 0.5312 [0.3645,0.6913] | 2 | 2 |
| Rosetta | 101 | randomized | 6/0/0 | 17 | 9 | 0.1875 [0.0889,0.3531] | 0.7188 [0.5463,0.8444] | 6 | 6 |
| Rosetta | 102 | selected | 4/0/0 | 17 | 11 | 0.1250 [0.0497,0.2807] | 0.6562 [0.4831,0.7959] | 4 | 4 |
| Rosetta | 102 | uniform | 7/0/0 | 14 | 11 | 0.2188 [0.1102,0.3875] | 0.6562 [0.4831,0.7959] | 7 | 7 |
| Rosetta | 102 | randomized | 7/0/0 | 11 | 14 | 0.2188 [0.1102,0.3875] | 0.5625 [0.3933,0.7183] | 7 | 7 |
| Archived F4 | 101 | selected | 7/0/0 | 14 | 11 | 0.2188 [0.1102,0.3875] | 0.6562 [0.4831,0.7959] | 7 | 7 |
| Archived F4 | 101 | uniform | 3/0/0 | 20 | 9 | 0.0938 [0.0324,0.2422] | 0.7188 [0.5463,0.8444] | 3 | 3 |
| Archived F4 | 101 | randomized | 4/0/0 | 19 | 9 | 0.1250 [0.0497,0.2807] | 0.7188 [0.5463,0.8444] | 4 | 4 |
| Archived F4 | 102 | selected | 6/0/0 | 11 | 15 | 0.1875 [0.0889,0.3531] | 0.5312 [0.3645,0.6913] | 6 | 6 |
| Archived F4 | 102 | uniform | 9/0/0 | 15 | 8 | 0.2812 [0.1556,0.4537] | 0.7500 [0.5789,0.8675] | 9 | 9 |
| Archived F4 | 102 | randomized | 4/0/0 | 15 | 13 | 0.1250 [0.0497,0.2807] | 0.5938 [0.4226,0.7448] | 4 | 4 |

Secondary pooled counts expose the sign of the fluctuations without replacing the per-replicate primary cells:

- Rosetta: selected 9/64 fully split and 43/64 2-smooth; uniform 9/64 and 38/64; randomized 13/64 and 41/64.
- Archived F4: selected 13/64 fully split and 38/64 2-smooth; uniform 12/64 and 47/64; randomized 8/64 and 42/64.

No holdout cohort meets the frozen frequency-excess criterion. In every S59 arm and cohort, target rank and support rank both equal the split-relation count, so rank/attempt merely equals split yield and rank/split is one. There is no independent-rank advantage beyond the observed split count. These are generic bounded relation rows, not a completed fixed-factor-base logarithm solve. [Full category/cost table](analysis.md) · [Structured summary](summary.json) `[pcc:unverified]`

## Public-input audit and charged costs

Selection uses public `(a,b,p,r,x(T),y(T))`; the evaluator-side scalar used to construct a target is never passed to selection, recovery, or rank code. Thus the implementation contains no hidden target-scalar input. This code audit does not prove that the public algebraic selection is unbiased. `[pcc:unverified]`

Evaluation is decisively more expensive in charged outer operations. The table gives per-attempt evaluation costs; direct uniform selection has no Miller or jet work. `[pcc:unverified]`

| fixture | arm | field mul | field square | field inversion | Miller double/add | jet mul/div |
|---|---|---:|---:|---:|---|---|
| Rosetta | selected | 3798 | 8066 | 135 | 27/18 | 120/44 |
| Rosetta | uniform | 2 | 1 | 0 | 0/0 | 0/0 |
| Archived F4 | selected | 6270 | 13270 | 222 | 48/26 | 199/73 |
| Archived F4 | uniform | 2 | 1 | 0 | 0/0 | 0/0 |

Including the separately charged outer witness-recovery work, selected/uniform field multiplications per attempt were:

| fixture | replicate | selected | uniform | selected/uniform |
|---|---|---:|---:|---:|
| Rosetta | 101 | 3968.3125 | 163.4375 | 24.2803 |
| Rosetta | 102 | 3960.0625 | 201.6250 | 19.6407 |
| Archived F4 | 101 | 6447.6250 | 187.0000 | 34.4793 |
| Archived F4 | 102 | 6430.1875 | 221.1875 | 29.0712 |

Every arm averaged one root call per attempt and had zero rejected divisors. Generator setup, target fixture construction, evaluation, witness recovery, matrix construction, both rank computations, and inversion correctness are separately recorded in [analysis.md](analysis.md) and [summary.json](summary.json). Linear-algebra outer-operation totals by cohort are also in [analysis.md](analysis.md). `[pcc:unverified]`

`RadicalRootCtx` and `residual_walk::sqrt_mod` do not expose internal operation counters. Consequently no complete operation total or qualified speed ratio is claimed. The cost conclusion still holds in the charged outer model: selected evaluation adds Miller work and both arms invoke the same recovery routine once. Missing internal work is unknown, not zero. `[pcc:unverified]`

## Exact negation parity

All six order-seven and both order-three selected classes passed inversion equivariance, and every exhaustive small-control category count is even. Each S59 fixture passed 257/257 coefficient/category/signed-support inversion checks. `[pcc:unverified]`

Every frozen S59 cohort had **zero** `T/-T` pairs and was not closed under negation. Therefore an odd category count in those bounded samples is not a parity violation. The exact statement applies to the full nonidentity odd-order subgroup: inversion pairs divisors and makes every splitting-type count even. In degree three, exact `1/6` would require an odd number of successes on both full S59 populations, so it is unattainable there; the minimum discrepancy is `1/(r-1)`. This exact full-population constraint is separate from Wilson sampling uncertainty and does not make a nonclosed 32-case sample obey an even-count rule. [Symmetry source](https://github.com/isogeny-labs/crypto/blob/048e72d1029e9e72df1a440a9fe8d907343ccc64/research/generalized_jacobian_degree_three_census_20261209/SECTION_SYMMETRY.md) · [Cohort closure records](analysis.md) `[pcc:unverified]`

## Validation, replay, and resource receipts

- Rust test: one exhaustive F5 test passed; zero failures. [Test receipt](evidence/cargo-test.txt)
- Full panel and replay exit status: 0. [Status](evidence/run-status.txt)
- Both fixtures: 257 cases, 24 cohort/arm summaries, zero sum mismatches, zero rejected divisors, and 257 inversion checks. [Structural validation](evidence/validation.json)
- Full replay matched every mathematical field, signed witness, deterministic operation count, rank, and guard after deleting only nanosecond fields. [Analysis](analysis.md)
- Binary SHA-256: `d8b3a7fc81698102acad420d85b976273899e8414b251e1a95854cab54aac100`. [Binary receipt](evidence/binary.sha256)
- Full-panel diagnostic wall times were 0.94 s and 3.18 s on an unreserved host with co-runners; these are not a timing comparison or isolation-tier result. [Run 1](evidence/s59-run1.time.txt) · [Replay](evidence/s59-replay.time.txt)
- The initial analysis mislabeled two split-driven rank cells; the anti-tautology clause was corrected before this report without changing raw outputs or acceptance criteria. [Correction receipt](evidence/analysis-correction.txt)
- Optimized/debug build SIGKILLs and the subsequent disk-quota failure are retained. The successful build used opt-level 0, debuginfo 0, no incremental compilation, one job, and the root-filesystem cache. [Resource diagnosis](evidence/resource-limits.txt)

Raw S59 outputs are 4,431,521 and 4,432,323 bytes and are not committed as Git blobs. Their SHA-256 values and durable append-only Git-checkpoint restore command are in [RAW_MANIFEST.md](evidence/RAW_MANIFEST.md); all other hashes are in [SHA256SUMS.txt](evidence/SHA256SUMS.txt). `[pcc:unverified]`

## Interpretation and next action

The selected section is publicly evaluable, and the tiny exact controls show that its finite sampling law can differ sharply from uniform selection. On the frozen S59 holdout classes, however, there is no consistent split excess, no rank benefit beyond split count, and a large charged evaluation overhead. The preregistered joint positive test fails in every holdout cohort; the bounded useful-advantage hypothesis is negative, while an asymptotic or different-section law remains untested.

This is consistent with the prior projected-success collapse: a generalized-Jacobian fiber cannot enlarge the projected relation set, so a surviving benefit would have to find the same projected decomposition more cheaply. [Prior preflight](../../../gj_section_smoothness_20261209/PREFLIGHT.md) `[pcc:unverified]`

**Next discriminating action:** do not enlarge the frequency sample under the same expensive evaluator. If a materially cheaper selected-evaluation variant is proposed, instrument `RadicalRootCtx` and `sqrt_mod` internals and rerun this identical frozen panel with complete phase totals and fixed-factor-base relation rank. Otherwise close this selected-section variant as a relation source. No canonical IC/rho dashboard or graph source changes are warranted.

## Reproduction and proof scope

```sh
research/prime_field_relation_execution_20261210/lanes/lane6/run_panel.sh
python3 research/prime_field_relation_execution_20261210/lanes/lane6/render_pdf.py \
  --report research/prime_field_relation_execution_20261210/lanes/lane6/REPORT.md \
  --svg research/prime_field_relation_execution_20261210/lanes/lane6/lane6.svg \
  --output research/prime_field_relation_execution_20261210/lanes/lane6/lane6.pdf
```

The [proof map](PROOF_MAP.md) states **no new theorem** and links the existing partial Lean coefficient proof. The geometric Miller/divisor argument, inversion pairing, and empirical census are not promoted to new Lean or PCC results. The editable figure is [lane6.svg](lane6.svg), and [lane6.pdf](lane6.pdf) contains this report and the figure.
