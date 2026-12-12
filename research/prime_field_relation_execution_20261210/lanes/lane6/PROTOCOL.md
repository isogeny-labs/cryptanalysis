# Lane 6 protocol — selected generalized-Jacobian section falsifier

Status: frozen before lane-6 experiment outcomes, 2026-12-10. All results remain `[pcc:unverified]`; no PCC claim, benchmark promotion, or ECDLP speedup is in scope.

## Question and decision rule

Test whether the public inversion-invariant degree-three torsion section produces more fully split divisors or more independent relation rank than uniform full-fiber selection on the exact small controls and the frozen S59 class samples. Also test whether any advantage is free of hidden scalar information and cheaper than direct divisor sampling.

A **positive** requires, on both S59 fixtures and both holdout replicates: (1) selected fully split yield exceeds the uniform arm and the exact full-fiber reference, with the selected 95% Wilson lower bound above the uniform 95% Wilson upper bound; (2) selected independent-rank yield per attempt exceeds uniform, not merely through a target-column tautology; and (3) selected evaluation plus witness recovery is cheaper in charged outer operations than uniform selection. A **negative** is no such joint improvement, a rank effect explained only by split count/fresh target columns, or higher selected cost. An **inconclusive/invalid** run is any failed exact-census, torsion-frame, inversion, sum, A/A, replay, or cost-conservation guard. The cost question is **obstructed for a complete operation-count ranking** if root-finder internals remain unpriced; the preregistered outer-operation comparison is still decisive when selected adds strictly more outer work to the same recovery routine. `[pcc:unverified]`

## Exact mathematical inputs

The implementation is the existing Rust Miller-jet construction copied from `crypto:examples/prime_lead_section.rs` at source commit `630c0f9fe5c4ffea917469a52d0608c7a3aac529` (original SHA-256 `3cb84aa882eb5c70c48da60ee8df25200861bad7dbac52a122ad412950b4034d`), with only the pre-outcome accounting and cohort-count amendments recorded in `AMENDMENT-20261210.md`. The lane-local crate uses `crypto` checkout `157d2bce8d61b18648c6dcf04930090ede4d3d28` with `default-features=false`; the two unconditional root modules are pinned by SHA-256 in `inputs/lane6-seed-manifest.json`.

For nonzero odd-order `T`, set `R=-T` and `h=x^2+u*x+v*y+w` with `h(R)=0`. The residual effective divisor `D` has elliptic sum `T`. With `V=x-x(R)`, `(h/V)^r f_{r,T}` has divisor `r(D-3[O])`. The unique `r`-torsion rigidification is selected by constancy on `3[O]`, using `t=x/y` modulo `t^3`. Selection receives only public curve coefficients, `p,r`, and target coordinates. The scalar used to construct a public target is evaluator-side fixture material and is never passed to `selected_section`.

Small exact controls, with no sampling seed:

1. `E/F_5: y^2=x^3+2x+1`, full group order 7: all six nonidentity classes.
2. `E/F_5: y^2=x^3+1`, order-three subgroup: both nonidentity classes.
3. For every class, enumerate the selected section and all `5^2=25` `(u,v)` full-fiber divisors. Check the torsion frame, exact polynomial division, fully split signed-point sums, inversion, negation parity, and rank/cost conservation.

S59 fixtures, unchanged:

| fixture | p | a | b | group order N | largest prime subgroup r |
|---|---:|---:|---:|---:|---:|
| Rosetta | 288230445959117953 | 288230445959117950 (`-3 mod p`) | 11 | 288230445966535312 | 263904811 |
| Archived F4 | 288230445959117953 | 112459185902291534 | 225627685978838802 | 288230445453696349 | 313634869916971 |

The deterministic public generator is the first nonidentity cofactor projection found by increasing `x`, using the library square-root sign rule. Target construction is `[1 + seed_target mod (r-1)]G`; only the resulting coordinates enter the arms.

## Frozen cohorts and arms

`inputs/selected-seeds.json` is the exact lane-5/stream-2,3,4 subset of `crypto:research/prime_field_new_leads_execution_20261210/derived-seeds.jsonl` (source SHA-256 `f9626d936b73b851cae98121f0f33b04594498dd75324df6a1826b1cdc5020b5`). No rows, values, or logical identities are changed. The source config's 64 development and 32 holdout cases are **per replicate**:

- development: replicates 1,2,3, 64 cases each (192 total);
- holdout: replicates 101,102, 32 cases each (64 total);
- replay: replicate 201, one case.

Every case runs four arms on the same target: `selected`, `uniform_full_fiber`, independently seeded `randomized_section`, and `uniform_aa`. Uniform and randomized `(u,v)` are two SplitMix64 outputs modulo `p` from their independent frozen stream seeds; `w` is fixed by `h(-T)=0`. A/A repeats the uniform arm exactly. Holdout replicates are primary and are reported separately; pooled holdout counts are secondary. Development is not used to tune a post-hoc rule.

## Observations and correctness gates

For every arm and cohort record attempts, rejected divisors, distinct/double-and-single/triple, mixed rational-plus-degree-two, degree-three closed support, signed rational support with multiplicity, `u,v,w`, sum status, and all cost phases. Fully split means distinct, double-and-single, or triple with three rational signed points; 2-smooth additionally includes mixed degree-two. Fully split sums are independently replayed on the elliptic curve. Other categories are certified by the exact quartic division and construction; their partial rational sums are not mislabeled as the Frobenius trace.

The exact full-fiber references are the committed census values: fully split approximately `1/6` and 2-smooth approximately `2/3` on each S59 fixture. Report every category count and rate with two-sided 95% Wilson intervals for fully split and 2-smooth rates. Do not replace the frozen sample by a larger or easier one.

For each split relation, form the signed row `sum(support)-T=0 (mod r)` and compute sparse exact rank over `F_r`. Also compute rank after deleting the target column (`support_incidence_rank`) to expose dependencies hidden by fresh target columns. Report split relations, relation columns, independent rank, support columns, support-incidence rank, rank/attempt, and rank/split relation. A unique target column per row is disclosed as a possible tautology, not celebrated as rank yield.

Check `D(-T)=iota(D(T))` through `u(-T)=u(T)`, `v(-T)=-v(T)`, `w(-T)=w(T)`, equal category, and negated signed support with multiplicity. The exhaustive small populations are closed under negation and every category count must be even. Each S59 cohort is tested for closure and actual negation pairs; if not closed, no even-count constraint applies to that bounded sample. The exact full-subgroup parity bound is not an estimate of the sampled frequency.

## Cost accounting and replay

Charge separately: public generator setup; target fixture construction; section evaluation (including Miller jets); rejected divisors; witness recovery (including root calls); relation-matrix construction; and sparse linear algebra. Record outer field additions/multiplications/squares/inversions, group additions, jet multiplications/divisions, root calls, Miller additions/doublings, and diagnostic nanoseconds per phase. `RadicalRootCtx` and `residual_walk::sqrt_mod` do not expose internal operation counters: root calls and wall time include them, but operation totals are explicitly outer-operation lower bounds. Selected and uniform use the same recovery routine, so the extra selected Miller evaluation is charged even where a complete root-internal total is unavailable.

Run the full panel twice with identical inputs. Compare every mathematical field, signed witness, deterministic operation count, rank, and guard exactly; exclude only nanosecond timings from bitwise replay. A/A must match within each run. Replay is repeatability, not an independent sample. Any error aborts the affected run and is retained as a failure rather than silently dropping a case.

## Execution and artifacts

Local, single-process, no paid cloud, at most the frozen 1,800-second/4-GiB diagnostic envelope. The feasible build uses development opt-level 0, debuginfo 0, no incremental compilation, and one Cargo job in `/home/adamburan/.cache/prime-field-lane6-target`; the retained SIGKILL/quota failures motivate this build-only choice. Wall time is non-scientific and no isolation tier or speedup is claimed. Preserve exact commands, toolchain, dependency lock, hardware/cgroup manifest, stdout/stderr, failures, raw JSON, compact analysis, source/input/output hashes, an editable SVG, and a combined report+visual PDF. Large raw data are stored through the repository artifact manifest when credentials exist; if the store is unavailable, they remain out of Git and are retained in the append-only Git checkpoint with a committed SHA-256 manifest. Canonical IC/rho dashboards and graph sources are not changed: this bounded component falsifier supplies no qualified end-to-end or graphable improvement. `[pcc:unverified]`

## Sources checked

- KB revision `d47bbc4827ae4884b5df841f6110b2f2`, refreshed 2026-11-20 (stale for these December records). Searches: `generalized Jacobian section symmetry`, `selected torsion section split`, `S59 degree three census`, and negative form `no selected section falsifier`. No current selected-section result was supplied by KB; this is not evidence of absence.
- `crypto:research/generalized_jacobian_degree_three_census_20261209/RESULTS.md`, SHA-256 `b407674ca4685720a7e26a8f22ccfb915624bcb640fe54cd21e4c51b087d9dbb`.
- `crypto:research/generalized_jacobian_degree_three_census_20261209/SECTION_SYMMETRY.md`, SHA-256 `92ae7a326e1cb9cd23ceb1dc50ff0dd9dc56d73fe281712bfc98b20e8faec676`.
- `crypto:research/generalized_jacobian_degree_two_census_20261208/RESULTS.md` (exact F5 and whole-fiber controls).
- `crypto:examples/prime_lead_section.rs` and `crypto:research/prime_field_new_leads_execution_20261210/{PROTOCOL.md,seed-manifest.json,derived-seeds.jsonl,launch/config-section.json}`.
- `cryptanalysis:research/gj_section_smoothness_20261209/{REPORT.md,PREFLIGHT.md,gj_section.py}` (separate normalized cuspidal model; not substituted for the S59 rigidification construction).
