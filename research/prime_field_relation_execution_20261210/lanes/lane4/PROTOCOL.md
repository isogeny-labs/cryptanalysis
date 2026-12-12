# Lane 4 frozen protocol: coordinate six-term locator and affine-rank gate

Frozen before outcomes on 2026-12-10. Study ID `prime-field-relation-lane-4-20261210`.
Parent commit `0ec8a6ce0578426ecbdac91cdeababeeb54aaec1`. No PCC claim is made.

## Question and acceptance criteria

Given a residual point only by its affine coordinates, seek a six-term 3+3
locator whose table and exact-miss work are both below the generic cubic
route. A returned batch is useful only if it meets both of these gates:

1. **Information gate:** at least three non-collinear residual descriptor rows
   `[alpha_j,h_j,-beta_j]` over the prime subgroup order, or a
   same-residual/different-beta collision actually detected in the algorithm's
   residual stream with a locator witness in both batches; and
2. **Scalar gate:** the returned linear equations determine one target scalar
   modulo the subgroup order, and that scalar is verified from coordinates by
   `[d]G=Q`. Three descriptor rows alone do not waive this check. `[pcc:unverified]`

A filtered arm that finds no witness reports `unknown_filtered`, never an
exact miss. Planted/known-positive relations are correctness controls only.
No known-scalar enumeration is accepted as a locator.

## Candidate and controls

### Generic full control (`generic_full`)

Materialize every distinct-index signed triple modulo overall negation, retain
every x-collision, and scan the complete 3+3 route. Return every verified
witness, not just the first. This is the exact baseline, not the proposed
coordinate mechanism. Its expected table and full-miss probe count is cubic. `[pcc:unverified]`

### Coordinate cascade (`cascade_full`)

Do not materialize a triple table. Build only the signed pair table. Enumerate
an outer triple, then use Semaev's quadratic `S3` in the last x-coordinate to
locate pair-table matches for the complementary triple. Resolve both signs and
index disjointness by direct curve arithmetic and return every verified
witness. This uses the curve coordinates through `S3`, rather than replacing
the locator by a generic triple table. The frozen prediction is that removing
the cubic table moves exact-miss work to a quartic root-cascade. `[pcc:unverified]`

### Small-x coordinate filter (`cascade_smallx`)

Run the same cascade but (a) admit an outer signed pair only when its affine
x-coordinate is at most the largest factor-base x-coordinate and (b) pursue an
inner `S3` root only when that root satisfies the same bound. This tests the
specific hypothesis that small-x intermediates retain enough six-term
relations to justify the discarded work. Every returned witness is verified;
a zero-witness result is inconclusive. The arm is not allowed to certify a
miss or a complete coverage claim. `[pcc:unverified]`

### Independent arithmetic checks

Every accepted witness is replayed by the `u64` curve implementation. The
exhaustive control compares complete witness sets with direct six-index
enumeration. Recovered scalars and any special residual collision are also
replayed through the suite's separate `BigUint` elliptic-curve point type.
These are implementation cross-checks, not independent PCC verification.

## Frozen inputs

Exact machine-readable inputs and stream derivations are in `INPUTS.json` and
`SEED_MANIFEST.json`.

1. **Exhaustive correctness:** public curve `E/F_101: y^2=x^3+98x+6`, prime
   order 109, `G=(1,2)`, the first eight small-x base points, all 108
   nonidentity residual points, signed six-term mode. Compare `generic_full`
   and `cascade_full` against direct enumeration; require `cascade_smallx`
   outputs to be a subset and record its recall and unknowns.
2. **Affine-rank control:** same curve, `Q=[17]G`, the first 35 small-x base
   points, all-positive six-term mode. The evaluator-only residual-log choices
   are `(3,beta=1),(21,beta=2),(56,beta=3)`, giving public residual
   representations `(alpha,beta)=(95,1),(96,2),(5,3)`. The locator receives
   only residual coordinates and the base. Analyze prefixes of one, two and
   three batches. Prediction: one and two fixed-sum batches leave the target
   ambiguous; three descriptors are non-collinear, but scalar uniqueness is
   still decided by the actual matrix.
3. **Natural residual panel:** three independently seeded 12-bit prime-order
   curves from the existing Rust `generate_instance`, base sizes 12, 20 and 28,
   eight unselected residuals per cell, all-positive six-term mode. All arms
   receive identical residual coordinates and representations. Record all
   failures and do not fit an exponent to three sizes.
4. **Special-collision panel:** the public F_101 curve, base size 12, 24
   unselected seeded residual representations, all-positive mode. A special
   collision counts only if duplicate residual coordinates have different
   beta, both batches contain locator witnesses, and the recovered scalar
   passes both arithmetic paths. No collision is planted and no seed is
   rerolled.

## Measurements and stopping rules

Count pair/triple table entries, outer pairs and triples, `S3` quadratics,
pair lookups, collision/candidate checks, group operations, verified witness
sets and their SHA-256 digests, exact misses, filtered unknowns, descriptor
rank, matrix rank, target ambiguity and verified scalar recovery. Do not use
wall time as evidence and do not create a benchmark record. Run serially on
the local host with no paid cloud. `[pcc:unverified]`

Stop after all frozen cells, or preserve a cell as `timeout`, `oom`, or
`implementation_error` with its partial row. A mismatch between direct truth,
`generic_full`, and `cascade_full` is an implementation failure, not a negative
algorithmic result. A small-x subset is never promoted to complete coverage.

## Predictions / falsifiers

- **P1:** `cascade_full` is exact but its full-miss `S3` count grows like the
  outer-triple count times B, so it does not beat cubic table-plus-miss work.
  Falsifier: an exact full-cascade cell with asymptotically smaller charged
  work and no hidden cubic object. `[pcc:unverified]`
- **P2:** `cascade_smallx` lowers admitted work by discarding most of the
  intermediate spectrum and loses exact coverage. Falsifier: complete
  held-out witness recovery with sub-cubic charged work and independently
  checked exact misses.
- **P3:** many witnesses from one or two fixed-sum residual batches do not
  determine d. Three non-collinear descriptors remove only the stated
  fixed-sum nullspace obstruction; the actual matrix decides uniqueness.
- **P4:** a special same-residual/different-beta collision, if naturally
  found, determines d without three descriptor rows. Absence in the frozen
  panel is inconclusive.

## Sources checked before freezing

- `crypto:research/prime_cube_threshold_20261207/README.md`, especially the
  generic 3+3 cost and multi-witness rank paragraphs.
- `crypto:research/prime_cube_threshold_20261207/AFFINE_RANK_BARRIER.md` and
  `check_affine_rank.py` (known-log fixture used there is a rank control, not
  a locator).
- `crypto:research/prime_cube_threshold_20261207/SIX_SUM_PROTOCOL.md`,
  `SIX_PROBE_MODEL.md`, `sixsum.rs`, and `sixdlp.rs`.
- `crypto:research/prime_field_lead_assessment_20261208/REPORT.md` sections
  2.5, 3, 4.1 and 6.
- `crypto:research/m61_root_relation_20261126/target_intersection.md` and
  `locator_contract.md` (cubic eliminant state and pair-level B^4 wall).
- research-kb revision `d47bbc4827ae4884b5df841f6110b2f2` (stale for December
  primary files): queries `prime cube threshold affine rank`, `six term
  coordinate locator`, `3+3 residual descriptor`, and negative form `no
  subcubic coordinate locator`. Best relevant sources:
  `source:a7a05940c27f916c496628104fedc345`
  (`crypto-autoresearcher:experiments/EXP-ECDLP-TT-SOURCE-ORBIT-QUOTIENT-001/analysis.md`),
  `source:6d32716d0d97d63acdf3a39fb0e67c50`
  (`.../EXP-ECDLP-TT-PROJECTIVE-COMPRESSED-LOCATOR-001/analysis.md`), and
  `source:067554b9cc83695c94c5d1145b179fe6`
  (`.../EXP-ECDLP-TT-SAMPLED-REPLICATION-001/analysis.md`). These records are
  scoped toy negatives, not evidence of universal absence.
