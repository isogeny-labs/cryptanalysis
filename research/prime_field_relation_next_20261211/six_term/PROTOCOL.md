# Lane 4 successor frozen protocol: circuit-aware blocked target intersection

Frozen before successor outcomes on 2026-12-11. Study ID
`prime-field-relation-lane-4-six-term-20261211`. Integrated parent commit
`4243f4d4080ea2eba3ee2d27eeb45791501ba3df`. This is a public/toy
coordinate-input experiment. Every result is `[pcc:unverified]`; no PCC claim
is minted.

## Question and non-negotiable admission gates

Can a target-intersection operator consume the compact pair description
`(D2,G,w)` and return every signed six-term witness without materializing the
cubic triple eliminant or the quartic pair grid? The successor must be judged
on all of the following, not on a hit-only filter:

1. **Resident-object gate:** the largest locator object is strictly below
   `Theta(B^3)`. The pair inventory is `O(B^2)` and the blocked intersection
   has `O(B^(5/2))` triple entries under the frozen block rule. Output, rank
   basis and verification storage are separately charged; an output buffer or
   rank object that exceeds the stated bound fails rather than being hidden. `[pcc:unverified]`
2. **Exact-miss work gate:** count every target complement hash probe, triple
   emission, candidate check, group operation and verification. The primary
   probe bound is strictly `< B*C(B,3)` per all-positive exact miss. The signed
   exhaustive control also reports the unscaled `B*C(B,3)` comparison; no sign
   normalization may be used to relabel a failed comparison as a pass.
3. **Fresh completeness gate:** on fresh exhaustive controls, the canonical
   complete witness set equals direct six-index enumeration and the generic
   3+3 control for every nonidentity residual. A mismatch is an implementation
   failure, not a negative algorithmic result.
4. **Information/scalar gates:** use the lane-4 rule unchanged: at least three
   non-collinear descriptor rows `[alpha_j,h_j,-beta_j]`, or a naturally found
   same-residual/different-beta collision with witnesses in both batches; and
   the actual relation matrix must determine a unique scalar `d`, verified
   from coordinates by both the u64 and BigUint curve implementations.
5. **Full accounting:** charge pair/circuit setup, block construction, target
   queries, output canonicalization, witness verification, streaming rank and
   scalar replay. No wall-time or rho claim is made by this operation-count
   study.

The original M61 `O~(B^2)` target-work aspiration is **not** relaxed into a
claim of success. The frozen block rule is expected to give
`Theta(B^(7/2))` target probes and `Theta(B^(5/2))` resident block state;
passing the relaxed lane-4 discriminator would therefore be only a bounded
time/memory tradeoff, not the original near-quadratic locator.

## Candidate: `circuit_blocked`

### Compact circuit input

For an ordered factor base `P_0,...,P_(B-1)`, `D2` is the signed pair-root
inventory `(i,j,s_j,P_i+s_j P_j)` for `i<j`, with `s_j=+1` in all-positive
mode and `s_j in {+1,-1}` in signed mode. `G` is the ordered base-column
circuit. A circuit branch evaluates `G` at a pair root and an allowed column
`k>j`, selecting the point `P_i+s_j P_j+s_k P_k`; the `k>j` rule emits every
distinct-index triple exactly once. The target input is the residual point
`R` and `w=x(R)` (with an explicit infinity marker where applicable). Neither
the target scalar nor factor-base logarithms are inputs.

This is a circuit/stream representation of the pair-sum quotient interface:
no dense `D3`, no triple eliminant coefficients, and no `K_(k,l,w)(U,V)`
pair-pair grid are formed. Direct curve addition is the exact root/sign
selector for a `G` branch; the independent control checks the resulting
witness by group arithmetic.

### Blocked target intersection

Let `N` be the number of circuit triples (`C(B,3)` all-positive or `4*C(B,3)`
signed), and freeze `c=ceil(sqrt(B))` blocks. Partition the circuit stream into
consecutive blocks of at most `ceil(N/c)` entries. For each block:

1. Materialize only that block and its x-keyed hash map, retaining every
   x-collision and infinity key.
2. Stream the complete circuit again. For each streamed triple `T` and each
   allowed outer sign `s_t`, compute `R-s_t*T` and probe the block by its
   x-coordinate. For every retained collision, resolve both point signs,
   require six distinct indices, construct the six-term witness and verify it
   by direct curve arithmetic.
3. Canonically sort and deduplicate the returned witnesses. Each generic 3+3
   pair has its complementary triple in exactly one block, so the construction
   is complete if the implementation is correct.

The full stream is regenerated per block; no cubic triple table is retained.
The per-target probe count is `c*N*(number of outer signs)`, plus one circuit
emission per streamed item per pass. The block map is the largest locator
object; all output and analysis costs are recorded separately.

### Controls and analysis

- `generic_full` is the existing lane-4 complete signed-triple table control.
  It is not the candidate and its cubic table is charged as such.
- Fresh direct enumeration checks every six-index/sign witness. Fresh means
  the F101/B9 exhaustive cell and a newly seeded generated-curve/B8 cell,
  neither of which was in the lane-4 frozen exhaustive workload.
- The old small-x arm and the old S3 cascade are not run in this successor.
- A streaming reduced-row-echelon analyzer inserts each relation row once and
  keeps at most `B+2` rows of width `B+2`, rather than materializing the full
  witness-by-base dense matrix. Descriptor rows use a separate three-column
  streaming basis. This supplies the same rank, consistency, target-nullspace
  and scalar checks as lane 4 while charging rank work and `O(B^2)` basis
  storage.
- Special collisions are detected only in the actual unselected residual
  stream, with different beta and nonempty witness sets in both batches.
  Absence is inconclusive.

## Frozen inputs

Exact values and stream derivations are in `INPUTS.json` and
`SEED_MANIFEST.json`.

1. **Fresh exhaustive A:** public `E/F_101: y^2=x^3+98x+6`, order 109,
   `G=(1,2)`, the first nine small-x base points, signed six-term mode, all
   108 nonidentity residuals. Compare candidate, generic and direct truth.
2. **Fresh exhaustive B:** `generate_instance(12,
   0x4c06000000000011)`, its first eight small-x base points, signed mode,
   every nonidentity residual of its prime-order subgroup. The target scalar
   in `Instance` is evaluator-only and is not passed to a locator.
3. **Affine-rank control:** the lane-4 public F101 curve, `Q=[17]G`, base 35,
   all-positive mode, residual representations `(95,1),(96,2),(5,3)` in that
   order. Analyze prefixes one, two and three. The fixture scalar is held by
   the evaluator and is not a locator input.
4. **Fresh natural panel:** three newly seeded 12-bit prime-order curves,
   base sizes 12, 20 and 28, eight shared unselected residuals per cell,
   all-positive mode. Run generic and candidate on identical coordinates and
   representations; retain all zero-output and rejected cells.
5. **Fresh special-collision panel:** public F101, base 12, 24 unselected
   seeded residual representations, all-positive mode, no reroll.

## Accounting, validation and stopping

Record `B`, `N`, `c`, maximum block entries/bytes, pair entries, circuit
emissions, target probes, candidate checks, group operations, output candidate
and canonical witness counts, output storage, witness verification counts,
rank row insertions/field operations/basis storage, descriptor and matrix rank,
target uniqueness, scalar replay and acceptance. Setup and query group-operation
counters are separate. The raw run header pins the protocol, inputs and seed
manifest hashes and the integrated parent commit.

Run serially on the local host with no paid cloud. This is an operation-count
experiment, not a timing benchmark; no performance tier or speedup is inferred. `[pcc:unverified]`
A deterministic replay is a plumbing check, not an independent replicate.
Stop after all frozen cells and replay, or preserve an affected cell as
`timeout`, `oom`, or `implementation_error` with partial evidence. Do not
reroll seeds, drop failures, fit an exponent to the three natural sizes, or
repeat the unchanged small-x filter.

## Sources checked before freezing

- Lane 4 frozen protocol, report, raw evidence and Rust example in
  `research/prime_field_relation_execution_20261210/lanes/lane4/` and
  `suite/examples/prime_coordinate_locator_lane4.rs`.
- `crypto:research/m61_root_relation_20261126/pair_sum_quotient.md` and
  `target_intersection.md`: `(D2,G)` definition, cubic eliminant state and
  quartic pair-product state.
- `crypto:research/prime_cube_threshold_20261207/AFFINE_RANK_BARRIER.md` and
  the lane-4 rank/collision controls.
- research-kb revision `d47bbc4827ae4884b5df841f6110b2f2` (last refresh
  2026-11-20): queries `prime field six term target intersection circuit
  aware D2 G w`, `cubic triple eliminant quartic pair grid`, and negative form
  `no circuit aware target intersection six term`. The negative query had no
  relevant hit; that is not evidence of absence. December primary files were
  read directly.
- The sibling lead-atlas command was attempted at
  `crypto-autoresearcher:tools/lead_atlas.py`; the checkout's vault-filtered
  file was not executable as UTF-8 Python (`SyntaxError`), so no atlas match
  result is claimed.
