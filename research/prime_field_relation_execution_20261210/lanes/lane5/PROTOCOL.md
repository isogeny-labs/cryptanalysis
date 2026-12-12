# Lane 5 frozen protocol: pinned quotient nullspace decoding

Frozen before fixture generation or decoder outcomes: 2026-12-10.
Study ID: `PFRS-L5-PQND-v1`. Parent commit: `0ec8a6ce0578426ecbdac91cdeababeeb54aaec1`.
All inputs are public toy/synthetic instances. No PCC claim, benchmark-record claim,
wall-time speedup, or production target is in scope. `[pcc:unverified]`

## Question and decoder construction

The input is a prime `p`, a jet length `m=k+1`, `B` public column vectors
`v_i in F_p^m`, and a public prescribed vector `w in F_p^m`. A weight-`t`
prescribed-element circuit is a set `S` of `t` distinct columns and nonzero
coefficients `c_i` such that `w = sum_{i in S} c_i v_i`; every proper subset of
`S` is independent and does not contain `w` in its span. The decoder must return
the minimum `t`, the support, and the coefficients. The solver API receives no
curve points, group operation, planted support, scalar, or private witness.

The new decoder instantiated here is the **pinned quotient nullspace decoder
(PQND)**. It is not Berlekamp--Massey, Prony interpolation, or a determinant
identity test.

1. For weights `1,...,k-1`, exhaustively exclude every prescribed-element
   circuit. This is what makes a returned weight-`k` witness a minimum-weight
   witness rather than merely the first relation found.
2. Contract `w`: choose its first nonzero coordinate `j`, and map every `v` to
   the `k` coordinates `v_l - (w_l/w_j) v_j` for `l != j`. A weight-`k` circuit
   containing `w` becomes a circuit on `k` columns in the `k`-dimensional
   quotient.
3. Visit `(k+1)`-column information sets in a seeded affine permutation of
   lexicographic subset indices. Compute the quotient nullspace. For a
   one-dimensional nullspace, lift its dependency to `span(sample, w)`. If the
   lift has nonzero target coefficient and exactly one zero sample coefficient,
   the other `k` sample columns are the desired circuit. Normalize so the
   target coefficient is `-1`, recover `w = sum c_i v_i`, and verify directly in
   the original coordinates.
4. If the quotient nullity exceeds one, resolve that information set by exact
   checks of its `k+1` possible `k`-subsets. Charge every such extra check.
   Base-only dependencies with zero lifted target coefficient are rejected.
5. If the permutation exhausts all information sets, report no weight-`k`
   circuit. Thus the algorithm is exact and terminating, not a capped Prange
   success estimate.

The new contribution claimed for this lane is only the prescribed-target
contraction, projective nullspace lifting, degenerate-set resolution, exact
lower-weight screen, and witness/rank receipt as one decoder for the Wronskian
formulation. Information-set sampling itself is Prange-like and is **not**
claimed as a new generic decoding paradigm.

## Exact fixtures and pairing

### Jet arm

- Start from the published toy family `y^2 = x^3 + 7`, with candidate primes
  `1000003, next_prime(1000003), ...` in increasing order (the first is the
  exact Wronskian fixture prime; subsequent entries are the next primes).
  Accept the first prime `p` for which the enumerated elliptic-curve group order
  `N` is prime, `N != p`, and `N >= 64`. Record the exact accepted `p,N` before
  decoding. The pre-outcome `AMENDMENT-20261210.md` explains the change from
  the initially proposed start at 1009 and the exact Tonelli--Shanks enumerator.
- For replicate `r00`, use the canonical base: one point per abscissa, scanning
  `x=0,...,p-1`, choosing the least nonnegative square root `y`, then taking the
  first `B` points. For `r01,...,r07`, sample `B` distinct nonidentity points
  without replacement using the frozen base stream. The curve and group order
  remain fixed within a cell.
- Jet coordinates are exactly `(1, x, 2y)` for `m=3`, append `6x^2` for `m=4`
  (the curve has `a=0`), and append `24xy` for `m=5`. This is the convention in
  `crypto:research/prime_field_ic_lab_20261205/notes/frob_test.sage`.
- For each of four targets per base, sample `k` distinct base indices. The
  private evaluator sets `R = sum P_i` and publishes only `w=v(-R)`. Reject
  `R=O`, a repeated/identity target vector, or a target vector already equal to
  a base vector.
- The evaluator computes the unique planted coefficients and exhaustively
  screens the fixture before any measured decoder run. Accept only a fixture
  with exactly one minimum circuit, of weight `k`. This uniqueness restriction
  is intentional: it makes witness equality and relation-rank preservation
  exact rather than dependent on which of several relations a decoder returns.
  It is not a natural-relation-yield sample.
- Accept a four-target base only when the four planted integer `+1` support rows
  have rank four modulo `N`. Fixture-construction rejections are recorded and
  are outside decoder cost.

### Random-base control

- Match `p,m,k,B`, replicate, target index, planted support, and normalized
  planted coefficients to the accepted jet fixture.
- Sample independent vectors with first coordinate one and all remaining
  coordinates uniform in `F_p`; set `w=sum c_i v_i` using the paired
  coefficients. No elliptic-curve operation is used.
- Apply the same unique-minimum-weight-`k` exhaustive admission screen. Require
  the four planted coefficient rows to have rank four modulo `p`. Resample only
  the random base from its frozen attempt stream if admission fails. Record all
  rejections. The control therefore tests the same prescribed-element circuit
  problem, not an easier no-solution instance.

### Panel

- `k=2,m=3`: `B in {12,18,24}`.
- `k=3,m=4`: `B in {12,18,24}`.
- `k=4,m=5`: `B in {10,14,18}`.
- Eight independent replicate IDs (`r00` through `r07`) and four targets per
  replicate in every cell; both arms run on every accepted paired fixture.
- Maximum 512 fixture attempts per target or random-base admission. A cell that
  exceeds this limit is retained as censored and is not silently replaced.

The public and private fixture files, their SHA-256 digests, all derived seeds,
and the source revision are frozen before the measured decoding command.

## Baselines, accounting, and correctness

- **Exhaustive reference:** for every target, scan every support of weights
  `1,...,k`; at weight `k`, scan the full set even after finding a witness.
  Return the unique admitted witness. This charges the complete prescribed-
  element search, not a lucky early stop. `[pcc:unverified]`
- **PQND:** identical lower-weight scans, followed by the affine information-set
  permutation and any degenerate-set resolution. Include final witness checks.
- Primary cost is exact field work `A = additions + multiplications +
  inversions`, with each operation charged one. Additions include subtractions
  and additive inverses. Report the components separately.
  Secondary costs are candidate linear-system solves, subset-unrank steps, and
  peak stored information-set count (PQND uses O(1) stored sets). No operation
  is converted to wall time or to Pollard-rho steps.
- The exhaustive and PQND implementations share the same modular arithmetic and
  RREF kernel. Fixture construction, hashing, serialization, and evaluator-only
  rank checks are outside `A`; all decoder-side lower-weight and final checks
  are inside `A`.
- A decomposition witness is valid only when all support indices are distinct,
  all coefficients are nonzero, the original-coordinate equation holds exactly,
  and the exhaustive admission witness has the same weight and support. For the
  jet arm, the evaluator additionally checks `R=sum P_i` from the recovered
  support.
- Independent relation rank is computed from recovered rows: modulo prime group
  order `N` with `+1` at each recovered jet support, and modulo `p` with the
  recovered coefficients for the random arm. Compare with the planted rank and
  the exhaustive-recovered rank on the same four targets.

## Predictions and falsification

- **P1 (correctness):** PQND and exhaustive search return the admitted unique
  support and coefficients on every uncensored fixture. Any mismatch, invalid
  group decomposition, or lower-weight miss invalidates the implementation.
- **P2 (below exhaustive cost):** for each `k`, pooled PQND/exhaustive `A` at
  the largest `B` is below one. The information-set stage has expected first-hit
  position on the order of `binom(B,k)/(k+1)`, versus `binom(B,k)` full
  weight-`k` supports; the lower-weight screen and degenerate resolutions can
  reduce the gain. A ratio at least one is a negative result, not a relabelled
  win.
- **P3 (random control):** the normalized PQND/exhaustive cost ratio is similar
  on jet and random arms; the preregistered descriptive alert band is a
  jet/random ratio of median normalized costs outside `[2/3,3/2]` at the
  largest `B` for any `k`. A separation triggers investigation of fixture or
  degeneracy effects, not an immediate curve-specific claim.
- **P4 (witness/rank):** every recovered four-target relation set has rank four
  and exactly matches the exhaustive rank. Rank loss falsifies preservation;
  rank gain is reported and investigated rather than hidden.
- **P5 (replay):** a representative case for every `(k,arm,decoder)` replays
  with identical mathematical output, support, coefficients, rank, and exact
  operation counts. Timing is not compared.

Report per-case ratios and their minimum/median/maximum across the eight
replicates. With only eight replicates and unique-circuit admission, no general
asymptotic or statistically isolated performance claim is made.

## Resource and stop rules

Use only local CPU Rust builds and tests. No paid cloud. Stop the main experiment
after every panel row and replay has run, or retain explicit censored rows with
their cause. Any arithmetic defect stops interpretation until fixed and rerun
from the frozen fixtures. Negative, inconclusive, and degenerate outcomes remain
in the report.

## Prior-art boundaries checked before freezing

- `crypto:research/prime_field_ic_lab_20261205/RESULTS.md` (SHA-256
  `6162802075df68da5aa33771917602f87e668a00bd7da477f1a4b993bb15e9a2`),
  lines 139--181: the prescribed-element circuit problem and prior BM/Prony and
  shifted-divisor nulls.
- `crypto:research/prime_field_ic_lab_20261205/SUBEXP_STATUS.md` (SHA-256
  `b552013930b6caeb45fff88c747baa74de44f89d8ba4a27b8f1605b77e0356e6`):
  the remaining open piece is a curve-specific sparse-circuit algorithm.
- `crypto:research/prime_field_ic_lab_20261205/GL_OBSTRUCTION.md` (SHA-256
  `4a30d9f7d8e4b02dee829d2460ea2ab67f38cbc106b99f73dff21b7c9c2f3461`):
  low-dimensional associative bilinear laws are obstructed for the cited harness
  curve; genuinely projective/non-associative decoders are not generally closed.
- Eiben--Koana--Wahlström, *Determinantal Sieving*, TheoretiCS 2025
  (`arXiv:2304.02091`): basis/span sieves, not a direct odd-characteristic
  prescribed-element minimum-circuit decoder.
- Prange's information-set idea, as reviewed in *Syndrome decoding meets
  multiple instances* (`arXiv:2209.06656`): generic linear-algebra guessing is
  prior art; this lane tests only its new pinned-quotient instantiation.
- Carrier--Hatey--Tillich, *Projective Space Stern Decoding and Application to
  SDitH* (`arXiv:2312.02607`, Sections 4--5): their augmented-code reduction and
  scalar-projective collision search are prior art. PQND instead contracts the
  prescribed vector in the **column/jet matroid** and examines quotient
  nullspaces; scalar normalization and rejection of zero target coefficients are
  not claimed as new. The affine prescribed-circuit schedule, exact lower-weight
  certificate, and degenerate-nullspace resolution are the distinct construction
  tested here.
- research-kb `source:2d29141bb4e2f53da242afb768f5db85`,
  `crypto-autoresearcher:knowledge/leads/ecdlp/ic-prime/LEAD-ICP-elliptic-code-list-decoding.yaml`,
  and `source:598335d2ee90dcba1b60dbddb0fdde7d`,
  `crypto-autoresearcher:knowledge/leads/ecdlp/exotic/LEAD-EXO-elliptic-code-list-decoding.yaml`:
  earlier desk work predicted enumeration-level cost for elliptic-code ISD but
  had no costed test. PQND is a distinct target-contracted `(k+1)`-set
  construction; a constant-factor gain would refine, not contradict, that
  enumeration-level prediction and is not an asymptotic improvement. `[pcc:unverified]`
- research-kb catalog revision `d47bbc4827ae4884b5df841f6110b2f2` was queried
  with positive and negative forms. It predates the December lab files and gave
  no existing pinned quotient decoder; absence from the index is not evidence of
  novelty. Source IDs and local primary-file reads are retained in the notes.
