# Frozen successor protocol: projective Stern and pivot-reuse PQND

Frozen before successor decoder implementation or outcomes: 2026-12-11.
Study ID: `PFRS-L5-PQND-NEXT-v1`. Integrated base: `4243f4d40`.
Parent evidence: lane 5 producer commit `59f8631b602e532eb79caf5d1dc645e6986c677b`.
All inputs are public toy/synthetic instances. Every result is `[pcc:unverified]`.
No PCC claim, wall-time speedup, Pollard-rho comparison, production target, or
full IC pipeline is in scope.

## Question and fixed comparison

Can either (1) a prescribed-target projective Stern collision arm or (2) PQND
with partial pivot reuse improve on the original fresh-RREF PQND on the same
frozen lane-5 fixtures when lower-weight certification, RREF, collision lists,
PRNG, and logical memory are all exposed? The original exhaustive and PQND
decoders are rerun as paired controls. A same-schedule fresh-RREF Gray control
isolates pivot reuse from the changed information-set order. `[pcc:unverified]`

The solver API remains only `p`, `k`, public column vectors, and public `w`.
Curve points, group operations, planted supports, scalars, and private witnesses
stay in the evaluator. The accepted lane-5 curve is `y^2=x^3+7` over
`F_1000003`, with prime group order `N=999007`.

## Frozen inputs and pairing

Restore `fixtures_private.json`, `fixtures_public.json`, `derived_seeds.json`,
and `results.json` from producer commit
`59f8631b602e532eb79caf5d1dc645e6986c677b` as documented in lane 5
`ARTIFACTS.json`. Their expected SHA-256 digests are respectively
`15d8db387ae9ff3d8022b3614efe6bf89df693102afb060f365a908b31741aaf`,
`a858e8f7fa6e9403b7f18aa8cc1ca9f02e46de28ed5df4cbd62cd0d6cf9deb0c`,
`cdeb5bf1667da92152cce93a16621944844185679f798be16bb671ebebcf67d3`, and
`e26735632ce5b041a5706b9b6d2ff4462859e9b9283b107eaeeed1669ce26077`.
The successor seed manifest pins these values before any successor run.

The main panel is exactly the lane-5 panel: `k=2,3,4`; respective base sizes
`{12,18,24}`, `{12,18,24}`, `{10,14,18}`; replicates `r00` through `r07`; four
targets; and paired jet/random arms. There are 144 cases and 576 targets. No
fixture is regenerated, rejected, selected, or retuned in this main stage.
Original PQND must reproduce every frozen circuit and every old field-operation
count. A mismatch invalidates the successor run until explained and rerun.

## Shared exact lower-weight certificate

Every decoder first scans every support of weights `1,...,k-1` with the original
counted RREF kernel. If a lower-weight circuit exists, it is returned after the
full scan at that weight. Otherwise the selected weight-`k` mechanism runs.
Thus a returned weight-`k` witness has an exact lower-weight exclusion certificate.
All lower-weight field operations, unranking, RREF calls, and witness checks are
charged to every arm. Final original-coordinate verification is also charged.

## Candidate S: prescribed-target projective Stern, `p=1`, `ell=2`

This is an exact, deliberately small-`p` projective Stern instantiation, not an
optimized asymptotic Stern implementation. The homogeneous parity-check matrix
is `H=[v_0 | ... | v_(B-1) | -w]`, with `n=B+1` columns and `m=k+1` rows. A
projective null vector of weight `k+1` and nonzero last coordinate yields the
prescribed circuit after dividing by that coordinate. Zero-last-coordinate
null vectors are base-only dependencies and are rejected.

Freeze Stern split weight `p=1` and collision-window length `ell=2` for every
cell. Larger coefficient lists are not feasible at the frozen field size and
are not explored after seeing outcomes.

1. Visit every `m`-column redundancy set `J` in a seeded affine permutation of
   lexicographic combination indices. The seed uses the successor KDF stream
   `phase=stern-schedule`. Start and nonzero stride are drawn with rejection
   sampling; redraw the stride until `gcd(stride, binomial(n,m))=1`.
2. Form `[H_J | H]` and RREF it. If `H_J` is singular, skip the set. Otherwise
   read `P=H_J^(-1)H`. All arithmetic and the RREF call are charged.
3. Let `I` be the complement of `J`. For each `i in I`, store the two-row window
   `P[0..2,i]` and column index in both cross-collision lists. Normalize a
   nonzero window by its first nonzero coordinate; retain `(0,0)` for the zero
   window. This is the projective representative. Charge every inversion and
   multiplication, both list insertions, and the logical payload of both lists.
4. Probe the right list once for every left entry. For each equal nonzero key,
   evaluate each unordered pair of distinct columns once. Their normalized
   representatives give `x_a=1`, `x_b=-1`, hence a zero collision window.
   For a zero-key pair, exactly enumerate `alpha=1,...,p-1` with
   `x_a=1`, `x_b=-alpha`; this exceptional branch is never silently dropped.
5. For each collision candidate compute `e_J=-P_J,a+alpha P_J,b`, leaving all
   other `I` coordinates zero. Accept only total homogeneous weight `k+1` and
   nonzero target coordinate. Normalize by the target coordinate, sort the base
   support, and verify `w=sum c_i v_i` in the original coordinates. Charge all
   candidate arithmetic and failed checks.
6. If all redundancy sets are exhausted without a witness, run the full
   weight-`k` exhaustive scan as an exact fallback and charge it. This fallback
   makes termination exact even outside the full-rank admitted fixtures. Its
   use is reported explicitly.

The full cross-list is intentional: it covers every unordered pair in `I`
without a random half-partition success assumption. For any full-rank weight-
`k+1` circuit, any `k-1` proper support columns are independent and can be
extended to a basis `J`; the remaining two support columns then form a covered
projective collision. This is a finite completeness argument, not a claim of
polynomial or asymptotic decoding.

## Candidate R: PQND with partial pivot reuse

The target contraction, nullspace lifting, degenerate-set resolution, and final
checks are exactly the original PQND. Only the information-set schedule and
RREF state change.

1. Use the successor KDF stream `phase=pqnd-gray-schedule` to Fisher--Yates
   permute the `B` column labels and to choose forward/reverse direction.
2. Visit every `(k+1)`-subset exactly once with the recursive revolving-door
   order `R(n,1)=(0,...,n-1)`, `R(n,n)=(0,...,n-1)`, and otherwise
   `R(n,k)=reverse(R(n-1,k)) ++ {S union {n-1}: S in R(n-1,k-1)}`.
   Consecutive sets differ by exactly one column. The seeded label permutation
   preserves that property. No schedule entry is omitted.
3. The first set uses fresh RREF. For each one-column replacement, retain the
   previous reduced matrix and its row-transform matrix `U`, transform only the
   entering original column by `U`, replace the departed reduced column, and
   rerun elimination from that reused state while updating `U`. All transform
   arithmetic, elimination arithmetic, and reuse events are charged. Nullspace
   extraction and degenerate resolution are unchanged.
4. Run `pqnd_gray_fresh` on the identical permuted revolving-door sequence with
   a fresh RREF for every set. This is the A/A schedule control for reuse.
   Original affine-schedule PQND remains the primary lane-5 baseline.

The reuse arm stores a `k by k` transform in addition to the reduced matrix.
Its logical auxiliary memory is reported, not treated as free.

## Cost and memory accounting

`A = additions + multiplications + inversions` is the original exact field-work
metric. Subtractions and additive inverses are additions. All stages above,
including failed candidates and final checks, contribute to `A`.

The primary fully exposed unit-work total is

`W = A + subset_unrank_steps + schedule_gcd_steps + degenerate_solves + rref_calls + prng_blake3_blocks + prng_uniform_draws + list_insertions + list_probes + collision_candidates + pivot_reuse_events`.

Each term is one declared unit. `W` is not wall time, CPU instructions, GAE,
Pollard-rho work, or an asymptotic cost model. Candidate solves are reported
separately and are not added again when their RREF call is already counted.
Fixture construction, hashing, serialization, evaluator-only group checks, and
relation-rank checks are outside decoder `W`; decoder-side verification is inside.
`[pcc:unverified]`

For every target retain all components, information sets, candidate solves,
degenerate solves, collision counts, and exact logical memory high-water marks.
List payload counts stored field elements and indices at 8 bytes each. RREF and
pivot-transform storage are separately reported at 8 bytes per field element.
These are allocator-independent logical bytes, not RSS or a memory-bandwidth
claim. Memory is never omitted to make a collision arm look better. `[pcc:unverified]`

## Correctness, rank, and replay

For every target, exhaustive, original PQND, Gray fresh, pivot-reuse PQND, and
projective Stern must return the same admitted support and normalized
coefficients. Every original-coordinate equation must hold. Every jet support
must additionally satisfy the evaluator-only group decomposition. Four-target
relation rank must equal the planted and exhaustive rank: modulo `N` with `+1`
support rows for jet, and modulo `p` with coefficient rows for random.

Replay one representative per `(k,arm,decoder)` and compare the complete
outcome, including exact counters. A second complete main run, if performed, is
a repeatability check rather than an independent replicate. All failures,
negative rows, exceptional zero-key collisions, fallbacks, and censored rows
remain in the raw output and report.

## Predictions and falsification

- **N1 (correctness):** all five decoders return the frozen unique witness on
  every main target, with rank four per case. Any mismatch invalidates cost
  interpretation until fixed and rerun from the same fixtures. `[pcc:unverified]`
- **N2 (Stern):** two-column projective collisions may reduce the number of
  systematic information sets relative to PQND, but list normalization, probes,
  candidate checks, and PRNG can erase the gain. A pooled candidate/PQND ratio
  at least one is a negative result.
- **N3 (pivot reuse):** reuse should reduce RREF arithmetic against
  `pqnd_gray_fresh` on the identical schedule. Against original PQND, the Gray
  schedule and transform memory may change or reverse the net result. A gain
  only against Gray fresh is a stage gain, not automatically a PQND improvement.
- **N4 (random control):** at largest `B`, compute jet/random ratios of median
  normalized candidate/PQND costs. The descriptive alert band remains outside
  `[2/3,3/2]`. An alert triggers investigation, not a jet-specific claim.
- **N5 (boundary):** no finite panel can establish `poly(B)` or an asymptotic
  decoder. The lane-5 finite PQND gain and absence of detected jet-specific
  separation remain in force unless directly contradicted by a fresh paired
  result; even then, no asymptotic conclusion follows.

## Larger-`B` validation gate and frozen holdout

A candidate qualifies for holdout validation only if every main output is
correct and its pooled fully exposed `W / original_PQND_W` is below one on both
jet and random arms at each largest-`B` cell (`k=2,B=24`; `k=3,B=24`;
`k=4,B=18`). If neither candidate qualifies, no larger-`B` fixture is generated
or run. If exactly one qualifies, only that candidate plus exhaustive and
original PQND controls enter holdout; if both qualify, both enter.

The holdout uses fresh master seed
`73086abe9c2cfb784fff33d5a3fe45d26bcce866f23ec655943c27d8ba64207c`,
fresh replicate IDs `v00` through `v03`, four targets per base, and cells
`k2B30`, `k2B36`, `k3B30`, `k3B36`, `k4B22`, `k4B26`. Fixture generation and
unique-minimum/rank admission follow lane 5 unchanged, including the 512-attempt
censoring limit. These are independent fresh streams, not repeated main seeds.
No parameter is changed after main outcomes. Holdout ratios are descriptive;
four replicates still do not support an asymptotic claim.

## Execution, records, and stop rules

Use local CPU Rust only. Build and unit-test the suite before the measured run.
Wrap the measured decoder command in `tools/benchrec.py run`; record exact
counted ratios as `ratio`, logical memory as `bytes`, and counts as `count`.
No timing metric or isolation tier is claimed. Preserve compressed raw output,
source/input hashes, hardware/environment metadata, and the bench record.

Stop the main stage after all 576 targets and representative replays, or retain
explicit failures/censoring. Run the frozen holdout only under the gate above.
Stop after the holdout panel and replay. Do not tune Stern `p/ell`, change the
Gray schedule, or add fresh seeds in response to outcomes. Negative and
inconclusive outcomes are valid results. The next mechanism after a negative
boundary is a nontrivial-cocycle construction, not an unsupported asymptotic
claim.

## Prior-art and evidence boundary

Carrier--Hatey--Tillich, *Projective Space Stern Decoding and Application to
SDitH* (`arXiv:2312.02607`, Sections 4--5), supplies the augmented-code,
projective-collision, and pivot-reuse prior art. MAGE/Reduce-and-Prange is
additional pivot-reuse prior art. This study tests only the exact prescribed-
target instantiations above. research-kb revision
`d47bbc4827ae4884b5df841f6110b2f2` was queried with positive and negative forms;
its principal MAGE hit is `source:c34499af1a0dec9393a9e8c664d7702d`
(`crypto-autoresearcher:knowledge/literature/KN-LIT-7565.md`). The catalog
predates lane 5, and a miss is not evidence of absence. Lane-5 source IDs and
primary-file reads remain incorporated by reference; no global novelty claim is
made.
