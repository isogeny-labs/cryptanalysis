# Prime-field lane 5 successor: projective Stern and pivot-reuse PQND

## Did either fully charged candidate improve original PQND?

### Takeaway

No on the frozen 576-target panel. Both candidates regress on every pooled
jet/random cell, so neither passed the fresh larger-`B` gate and no holdout was
generated. All outcomes are `[pcc:unverified]`. [Full report](../../research/prime_field_relation_next_20261211/pqnd/REPORT.md)

### Cited Findings

- At largest `B`, reuse/PQND `W` ratios are 8.913627/8.893874 (`k=2`),
  7.263717/6.742892 (`k=3`), and 3.372045/2.877261 (`k=4`) for jet/random.
  Stern/PQND ratios are 1.208833/1.521454, 2.759211/3.370047, and
  5.856807/4.273540. [Main table](../../research/prime_field_relation_next_20261211/pqnd/REPORT.md#main-result-no-candidate-improves-original-pqnd) `[pcc:unverified]`
- Across the six largest-`B` arm cells, pooled candidate/PQND `W` is 4.034316
  for reuse and 4.584094 for Stern. [Raw Rust results](../../research/prime_field_relation_next_20261211/pqnd/evidence/main/results.json.xz) `[pcc:unverified]`
- Reuse against the identical Gray fresh schedule has pooled `W` ratios
  1.245422 (`k=2`), 1.077553 (`k=3`), and 0.922498 (`k=4`). The `k=4` stage gain
  does not beat original affine PQND. [Reuse section](../../research/prime_field_relation_next_20261211/pqnd/REPORT.md#pivot-reuse-a-limited-k4-stage-gain-still-a-pqnd-loss) `[pcc:unverified]`
- Stern charges 2,322,464 list insertions, 1,157,478 probes, and 560 collision
  candidates. Sixteen targets use the exact exhaustive fallback after exhausting
  the fixed first-two-row window; no zero-key pair occurred. [Stern limitations](../../research/prime_field_relation_next_20261211/pqnd/REPORT.md#projective-stern-collision-overhead-and-fallback-rows) `[pcc:unverified]`
- Individual negative-target counts are 474/576 for Gray fresh, 477/576 for
  reuse, and 401/576 for Stern. The maximum Stern ratio is 100.401866 on a
  retained fallback row. [Negative rows](../../research/prime_field_relation_next_20261211/pqnd/REPORT.md#negative-rows-and-uncertainty) `[pcc:unverified]`

### Inferences

- The frozen projective Stern and pivot-reuse variants do not improve the
  original PQND baseline after lower-weight, RREF, PRNG, list, candidate, and
  logical-memory exposure. `[pcc:unverified]`
- The fixed-window Stern result does not establish that a schedule enumerating
  alternative windows would fail. Its 16 fallback rows are an explicit coverage
  limitation, not evidence for a pure collision-stage result. `[pcc:unverified]`
- No finite result here supports `poly(B)`, asymptotic decoding, wall-time
  speedup, natural relation yield, or Pollard-rho improvement. `[pcc:unverified]`

## Were witnesses, parent gains, rank, and the random boundary preserved?

### Takeaway

Yes on all producer checks. Original PQND exactly matches every parent field
count, all decoders recover the frozen witnesses, every relation rank is four,
and no random-control alert occurs. `[pcc:unverified]` [Validation section](../../research/prime_field_relation_next_20261211/pqnd/REPORT.md#correctness-parent-preservation-rank-and-replay)

### Cited Findings

- All 576 outputs match the admitted support/coefficients; all 288 jet group
  decompositions pass; all 30 representative exact-counter replays pass.
  `[pcc:unverified]`
- Parent largest-`B` PQND/exhaustive `A` ratios remain 0.263564/0.260617,
  0.239820/0.250890, and 0.283586/0.285691 for `k=2/3/4` (jet/random).
  `[pcc:unverified]`
- Largest-`B` jet/random median normalized-`W` ratios stay inside `[2/3,3/2]`:
  reuse 1.307397/0.995309/1.277129 and Stern 0.931742/1.249535/1.008892.
  No new jet-specific separation is detected. [Random control](../../research/prime_field_relation_next_20261211/pqnd/REPORT.md#random-control-and-jet-specific-boundary) `[pcc:unverified]`
- Lean declarations `projective_key_collision_first_nonzero` and
  `projective_key_collision_first_zero` build with only `[propext,
  Classical.choice, Quot.sound]`. Full decoder completeness and pivot correctness
  remain unformalized. [Proof map](../../research/prime_field_relation_next_20261211/pqnd/REPORT.md#lean-proof-map)

### Gaps

- Fixtures are planted, unique-minimum, rank-four toy instances; eight main
  replicates support descriptive summaries only. `[pcc:unverified]`
- Logical payload bytes are not RSS, and `W` is not wall time or a calibrated
  hardware cost. No timing tier is claimed. `[pcc:unverified]`
- Exact full clippy retains 33 pre-existing errors outside the successor files;
  scoped strict clippy and both debug/release module tests pass. Initial schedule
  failure and harness timeout logs are retained. [Validation](../../research/prime_field_relation_next_20261211/pqnd/REPORT.md#validation-and-retained-failures)
- Conductor conflict checks returned `allow`; `coord_start_work(attach_to=
  "T-173")` returned an internal error, so no lease is claimed. No `docs/ACTIVE`
  edit, PR, or research-branch push was made. Checkpoint refs were pushed as
  required.

## Next action

The frozen next distinct mechanism is a nontrivial-cocycle construction. If
Stern is revisited, first freeze a new protocol that enumerates alternative
collision-window placements and charges the enlarged schedule; do not tune this
completed panel post hoc. The parent finite PQND gain and absence of detected
jet-specific separation remain the boundary. `[pcc:unverified]`

## Sources checked

- Parent [lane-5 report](../../research/prime_field_relation_execution_20261210/lanes/lane5/REPORT.md),
  producer commit `59f8631b602e532eb79caf5d1dc645e6986c677b`, and restored raw
  fixture/result pins.
- Carrier–Hatey–Tillich, [Projective Space Stern Decoding](https://arxiv.org/abs/2312.02607),
  Sections 4–5 and Algorithm 2.
- Knuth/Sage revolving-door R3–R5 source recorded in the [pre-outcome amendment](../../research/prime_field_relation_next_20261211/pqnd/AMENDMENT-20261211.md).
- research-kb revision `d47bbc4827ae4884b5df841f6110b2f2`; positive and negative
  queries. Principal MAGE source `source:c34499af1a0dec9393a9e8c664d7702d`,
  `crypto-autoresearcher:knowledge/literature/KN-LIT-7565.md`, read in full.
  Parent source IDs `2d29141bb4e2f53da242afb768f5db85`,
  `598335d2ee90dcba1b60dbddb0fdde7d`, and
  `7cbf92fe4a4732339b525368f269f5d0` remain recorded. A catalog miss is not
  evidence of absence.
