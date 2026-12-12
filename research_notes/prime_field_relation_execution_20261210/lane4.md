# Coordinate-specific six-term multi-output locator with rank-valid residual batches

## Can coordinate structure reduce table and miss work below the generic cubic 3+3 route?

### Takeaway

Not in the tested exact S3/pair-table cascade: it removes the cubic triple table but charges exactly B times the generic probe count through root/degenerate queries. A small-x filter can reduce counted work, but its useful-output coverage collapses on the natural 12-bit panel and it cannot certify misses. `[pcc:unverified]` — [Measured report](../../research/prime_field_relation_execution_20261210/lanes/lane4/REPORT.md)

### Cited Findings

- The generic baseline has cubic table and full-miss work; its ideal charged model is `Theta(B^3 + p/B^2 + B^2)`, not a cube-root route. `[pcc:unverified]` — [SIX_SUM_PROTOCOL.md](crypto:research/prime_cube_threshold_20261207/SIX_SUM_PROTOCOL.md); [SIX_PROBE_MODEL.md](crypto:research/prime_cube_threshold_20261207/SIX_PROBE_MODEL.md)
- The candidate `cascade_full` stores only the signed pair table, streams outer triples, and uses Semaev's quadratic in the last x-coordinate to locate complementary pairs. It returns every verified witness without receiving target scalars or base logs. — [Frozen protocol](../../research/prime_field_relation_execution_20261210/lanes/lane4/PROTOCOL.md); [Rust implementation](../../suite/examples/prime_coordinate_locator_lane4.rs)
- The exact identity `S3_quadratics + degenerate_queries = B * generic_probes` held in all 12 checked cells. Thus the exact cascade's pair-table saving is paid for by a B-factor increase on the complete outer stream. — [SUMMARY.md](../../research/prime_field_relation_execution_20261210/lanes/lane4/SUMMARY.md); [raw.jsonl](../../research/prime_field_relation_execution_20261210/lanes/lane4/raw.jsonl)
- On the exhaustive signed F_101/B8 control, generic and full cascade both returned 1,770 witnesses with zero truth mismatches. Full cascade used 376,424 S3 quadratics plus 10,648 degenerate queries versus 48,384 generic probes. — [SUMMARY.md](../../research/prime_field_relation_execution_20261210/lanes/lane4/SUMMARY.md)
- On the natural B28 aggregate, full cascade used 2,199,347 S3 quadratics plus 2,125 degenerate queries, exactly 28 times the 78,624 generic probes. Small-x used only 20,121 S3 quadratics but retained just 6/2995 witnesses and had zero accepted cells. — [Natural aggregates](../../research/prime_field_relation_execution_20261210/lanes/lane4/SUMMARY.md)
- Small-x returned a witness on every one of the 108 exhaustive F_101/B8 residuals, but retained only 1234/1770 witnesses. This is positive finite coverage, not an exact-miss certificate. — [Exhaustive control](../../research/prime_field_relation_execution_20261210/lanes/lane4/SUMMARY.md)
- On the useful F_101/B35 rank control, small-x retained 44,608/44,642 witnesses and determined d=17, but used 443,237 S3 quadratics versus 19,635 generic probes. Where it preserves rank on this toy, it is not cheaper than the generic probe route. — [Rank control](../../research/prime_field_relation_execution_20261210/lanes/lane4/REPORT.md)
- The compact target-intersection route already has a recorded cubic eliminant-state obstruction and a B^4 pair-product-state obstruction; low resultant displacement rank alone does not locate a common root from the compact circuit. — [target_intersection.md](crypto:research/m61_root_relation_20261126/target_intersection.md)
- Research-kb's relevant x-orbit/compressed-locator records are scoped toy negatives, not evidence of universal absence. The KB snapshot predates the December primary files, which were read directly. — [KB source](crypto-autoresearcher:experiments/EXP-ECDLP-TT-SOURCE-ORBIT-QUOTIENT-001/analysis.md); [KB source](crypto-autoresearcher:experiments/EXP-ECDLP-TT-PROJECTIVE-COMPRESSED-LOCATOR-001/analysis.md); [Sources checked](../../research/prime_field_relation_execution_20261210/lanes/lane4/PROTOCOL.md)

### Inferences

- The exact S3 cascade is not a sub-cubic 3+3 locator: the measured operation identity is a direct movement of work from a cubic table to a B-times-larger root cascade, not an improvement over the generic route. `[pcc:unverified]` — [Cost analysis](../../research/prime_field_relation_execution_20261210/lanes/lane4/REPORT.md)
- Small-x has two regimes: on F_101 it can retain useful output at higher probe cost; on the larger natural toys its work falls below generic probes only after witness recall becomes 0.2003% at B28. A cheap hit-only subset must not be promoted to an exact locator. — [Small-x regimes](../../research/prime_field_relation_execution_20261210/lanes/lane4/REPORT.md)
- The next mechanism must avoid both the cubic triple eliminant and the quartic pair grid while preserving exact misses; repeating the unchanged small-x filter does not address that obstruction. — [Next action](../../research/prime_field_relation_execution_20261210/lanes/lane4/REPORT.md)

### Gaps

- No exact sub-cubic coordinate locator was exhibited. The experiments reject only the tested cascade and filtered implementations, not every coordinate-specific algorithm. — [Limits](../../research/prime_field_relation_execution_20261210/lanes/lane4/REPORT.md)
- The panels are public/toy and do not establish growing-family coverage, a wall-time ratio, a rho comparison, or a cryptographic-size conclusion. — [Limits](../../research/prime_field_relation_execution_20261210/lanes/lane4/REPORT.md)
- A compact `(D2,G,w)` common-root/witness operator remains unimplemented; its acceptance must include exact misses and all output/rank costs. — [Next action](../../research/prime_field_relation_execution_20261210/lanes/lane4/REPORT.md)

## Does the returned witness set determine the target scalar modulo r?

### Takeaway

Only when the information and scalar gates both pass. One or two fixed-sum residual batches remained ambiguous despite tens of thousands of witnesses; three non-collinear descriptors plus full matrix rank determined d=17. A naturally found same-residual/different-beta collision also determined d=17 and was verified by two arithmetic implementations. `[pcc:unverified]` — [Rank and collision evidence](../../research/prime_field_relation_execution_20261210/lanes/lane4/REPORT.md)

### Cited Findings

- In the all-positive F_101/B35 control, one batch returned 14,874 rows with matrix rank 34 and no unique target; two returned 29,757 rows with rank 35 and no unique target; three returned 44,642 rows with descriptor rank 3, matrix rank 36 and verified d=17. Generic and full-cascade sets were identical. `[pcc:unverified]` — [Rank table](../../research/prime_field_relation_execution_20261210/lanes/lane4/SUMMARY.md)
- Small-x also passed that F_101/B35 control with 44,608 rows and full rank 36, but its one/two-batch prefixes remained ambiguous at ranks 34/35. — [Rank table](../../research/prime_field_relation_execution_20261210/lanes/lane4/SUMMARY.md)
- On natural curve seed `0x4c04000000000003` at B28, small-x produced five rows with descriptor rank 3 but matrix rank 5 and no unique target. Descriptor rank alone is therefore insufficient under the frozen acceptance rule. — [Natural cell, raw line 23](../../research/prime_field_relation_execution_20261210/lanes/lane4/raw.jsonl)
- At B20 and B28, all three generic and all three full-cascade natural cells determined and verified their targets. At B12, only two witness rows were found per curve and no cell determined the target. — [Natural results](../../research/prime_field_relation_execution_20261210/lanes/lane4/REPORT.md)
- The unselected F_101/B12 stream found residual R=(21,66) at batches 0 and 15 with `(alpha,beta)=(100,53)` and `(73,61)`, witnesses in both batches, and `(73-100)/(53-61)=27/8=17 mod 109`. Both representations have residual log 20; u64 and BigUint checks verified `[17]G=Q`. — [Special-collision row](../../research/prime_field_relation_execution_20261210/lanes/lane4/raw.jsonl); [SUMMARY.md](../../research/prime_field_relation_execution_20261210/lanes/lane4/SUMMARY.md)
- The existing frozen affine-rank source control also passed: one/two/three batches have ranks 34/35/36, its constructed special case determines d, and its mixed-sign controls match the lemma. That known-log fixture is a rank control, not a locator. — [Source-control log](../../research/prime_field_relation_execution_20261210/lanes/lane4/affine_rank_source_control.log); [check_affine_rank.py](crypto:research/prime_cube_threshold_20261207/check_affine_rank.py)
- The amended run and replay are byte-identical, SHA-256 `e4aca268d4874d24ae7258cbf1250ce8431da79c30f37577d5c7fb7774b43019`. This is repeatability, not independent replication or PCC verification. — [raw.jsonl](../../research/prime_field_relation_execution_20261210/lanes/lane4/raw.jsonl); [raw_replay.jsonl](../../research/prime_field_relation_execution_20261210/lanes/lane4/raw_replay.jsonl)

### Inferences

- A large witness count is not an information measure. The target is determined only after the actual relation matrix has no target-changing null vector and the recovered scalar passes coordinate replay. — [Acceptance criteria](../../research/prime_field_relation_execution_20261210/lanes/lane4/PROTOCOL.md)
- The special collision is a valid exception to the three-descriptor route, but the experiment supplies no efficient way to manufacture such collisions at large subgroup order. — [Collision interpretation](../../research/prime_field_relation_execution_20261210/lanes/lane4/REPORT.md)
- The B28 small-x counterexample justifies keeping the scalar gate even after three non-collinear descriptors are present. — [Raw cell](../../research/prime_field_relation_execution_20261210/lanes/lane4/raw.jsonl)

### Gaps

- The special collision was found on order 109; collision frequency and cost at growing orders were not measured. — [Special panel](../../research/prime_field_relation_execution_20261210/lanes/lane4/INPUTS.json)
- BigUint replay is a separate arithmetic implementation, not an independent PCC verifier or independent agent sign-off. — [Validation boundaries](../../research/prime_field_relation_execution_20261210/lanes/lane4/REPORT.md)
- Some small-x natural cells return too few rows to answer the scalar question; those outcomes remain inconclusive rather than negative proofs about all targets. — [Natural aggregates](../../research/prime_field_relation_execution_20261210/lanes/lane4/SUMMARY.md)

## What is the exact cost/rank obstruction otherwise?

### Takeaway

The cost obstruction is an exact B-factor in the full coordinate cascade, while the rank obstruction is an explicit target-changing nullspace for one or two fixed-sum residual batches. Three non-collinear descriptors remove only that particular nullspace allowance; they do not guarantee target uniqueness. `[pcc:unverified]` — [Obstruction analysis](../../research/prime_field_relation_execution_20261210/lanes/lane4/REPORT.md)

### Cited Findings

- For every outer complement, full cascade visits B next-base candidates and either solves one S3 quadratic or takes a degenerate direct path. Hence `S3 + degenerate = B * generic_probes`, verified numerically in every cell. `[pcc:unverified]` — [Cost identity](../../research/prime_field_relation_execution_20261210/lanes/lane4/SUMMARY.json)
- For one nonzero residual of log r, `[beta*x_1,...,beta*x_B,r]` is a relation-matrix null vector with nonzero d-coordinate, so any number of witnesses from that residual leaves d ambiguous. — [AFFINE_RANK_BARRIER.md](crypto:research/prime_cube_threshold_20261207/AFFINE_RANK_BARRIER.md)
- For two distinct residuals with fixed coefficient sum h, the published formulas `lambda=beta_2-beta_1`, `u=alpha_2-alpha_1`, `t=(beta_1*alpha_2-beta_2*alpha_1)/h` construct a null vector whose d-coordinate is the nonzero difference of residual logs. — [AFFINE_RANK_BARRIER.md](crypto:research/prime_cube_threshold_20261207/AFFINE_RANK_BARRIER.md)
- Three non-collinear descriptor rows remove that `3-rank` allowance but not the need for useful row rank. The lane's B28 small-x cell has descriptor rank 3 and no unique target, directly demonstrating the remaining gap. — [Raw line 23](../../research/prime_field_relation_execution_20261210/lanes/lane4/raw.jsonl)
- A same-residual/different-beta collision subtracts two known representations and determines d directly; the lane actually found and verified such a collision at batches 0 and 15. — [Special-collision evidence](../../research/prime_field_relation_execution_20261210/lanes/lane4/SUMMARY.md)
- The full-cascade/generic correctness result is finite evidence, not a general theorem. The new report therefore includes a proof map and an explicit no-new-theorem statement rather than claiming a new Lean result. — [Proof map](../../research/prime_field_relation_execution_20261210/lanes/lane4/REPORT.md)

### Inferences

- A successful successor must return exact misses with less than `B*C(B,3)` work while avoiding a cubic materialized object; otherwise it reproduces either the generic cubic route or the cascade's quartic route. `[pcc:unverified]` — [Next admission gate](../../research/prime_field_relation_execution_20261210/lanes/lane4/REPORT.md)
- The most discriminating next implementation is a circuit-aware target-intersection operator on `(D2,G,w)`, not another truncation of the same triple stream. It must preserve all candidate classes and pass the same rank/scalar gates. — [Next action](../../research/prime_field_relation_execution_20261210/lanes/lane4/REPORT.md)
- No canonical graph or leaderboard should move: there is no promoted improvement, and the new SVG/PDF are explanatory evidence for this lane only. — [Graph decision](../../research/prime_field_relation_execution_20261210/lanes/lane4/REPORT.md)

### Gaps

- The exact identity is source-loop accounting for this implementation, not a lower bound on every possible coordinate algorithm. — [Proof map](../../research/prime_field_relation_execution_20261210/lanes/lane4/REPORT.md)
- A general proof that three non-collinear descriptors yield useful rank is unavailable and is contradicted as a universal statement by the finite rank-3/rank-5 cell. — [Raw line 23](../../research/prime_field_relation_execution_20261210/lanes/lane4/raw.jsonl)
- The next operator's compact-circuit complexity, natural coverage and complete cold one-target cost remain open. — [Limits and next action](../../research/prime_field_relation_execution_20261210/lanes/lane4/REPORT.md)
