# Lane 9a frozen protocol: rank-three plane-cubic lift relation replay

Study id: `LANE9A-XEDNI-RANK3-20261210`. Frozen before building or executing the
lane-local replay driver. Toy/public mathematics only. No PCC claim, natural-yield
claim, arbitrary-target selector, performance comparison, or paid compute is
permitted by this protocol. All results are producer-side `[pcc:unverified]`.

## Question and scope

Does a supplied global plane cubic of Mordell--Weil rank at least three yield
exact source-group relations that are not already in the span of line and conic
aliases? Does that availability say anything about selected-point dependence or
arbitrary-target relation generation?

The construction is deliberately a **supplied-lift construction**, not a lift
sampler. It uses LMFDB `5077.a1`, whose published rank is three and whose
simplified short Weierstrass model is

```
Y^2 = X^3 - 112 X + 400.
```

The transformation from the minimal model `y^2+y=x^3-7x+6` is
`X=4x`, `Y=8y+4`. The 14 selected points are the images of the 14 published
integral points on the minimal model with `|x|,|y| <= 3`; the three published
Mordell--Weil generators are included as indices 0, 1 and 2. Their coordinates
and the exact coefficient order are frozen in `input.json`.

## Frozen construction and selection rule

1. Construct the chord origin from selected indices `[0,1]`. Run the existing
   Rust `find_relations_modular_kernel_lll` extractor with 8 auxiliary primes,
   coefficient bound 256 and at most 128 exact rational checks.
2. Independently replay every returned origin-local relation with the existing
   exact rational `PlaneCubicGroup`. Convert it to fixed-flex coordinates using
   the existing transport and replay that relation again with the infinity flex
   as origin. Any mismatch invalidates the run.
3. Scan prime fields in increasing order from 1000 through 5000. Select the
   first prime `p` for which all of the following hold, using the existing Rust
   point counter and primality test:
   - the reduced short Weierstrass curve is nonsingular;
   - `#E(F_p)` is prime;
   - every selected global point reduces to an on-curve point; and
   - the 14 reduced points are pairwise distinct.
   Every scanned candidate and rejection reason is retained. There is no reroll.
4. Let `G` be reduced point 0 and let the coordinate-only replay target `Q` be
   reduced point 1. Since the source group has prime order and `G` is
   nonidentity, compute each point's discrete log to `G` by exhaustive scalar
   replay solely as a **post-extraction certificate**. These logs are not inputs
   to relation extraction and are not an arbitrary-target algorithm.
5. Replay every fixed-flex relation in the source group with the existing Rust
   `Ec` addition/scalar-multiplication implementation and check the
   corresponding scalar identity modulo `#E(F_p)`. Discard no failure.

## Exact line/conic classification

Work over the prime source-group order `q=#E(F_p)`. The factor-base columns are
the 14 affine reduced points; the point at infinity is allowed in a geometric
divisor but has no factor-base column.

- A **line alias** is a row obtained from a three-multiset of the 15 geometric
  points (14 affine points plus infinity) whose source-group sum is infinity.
  Multiplicities are allowed, so tangents, vertical-line negations and repeated
  points are included. Exhaust all such multisets and insert their affine rows
  into the existing prime-modulus `RelationSystem`.
- A **conic alias** is a row obtained from a six-multiset of the same 15 points
  whose source-group sum is infinity. On a smooth plane cubic this is the exact
  divisor-linear-equivalence criterion for a conic, with multiplicities and
  reducible conics allowed. Exhaust all such multisets. The combined conic
  reference system contains both line and conic rows.
- For each emitted fixed-flex relation, test membership in the line system and
  in the combined line/conic system by checking whether insertion increases
  rank. A relation is **non-line/non-conic** exactly when it increases the
  combined system. Report the rank contributed beyond that system, not merely a
  count of nonzero rows.

This classifies aliases modulo `q`; it does not claim that a relation which is
not in the alias span was manufactured rather than decoded from the source
cyclic group. The construction's known global points and post-hoc scalar
certificates remain explicit limitations.

## Controls

- **Rank/source control:** LMFDB `5077.a1` supplies rank three, the equation,
  generators and integral points; the driver checks the frozen coordinates on
  the global cubic.
- **Global replay:** every relation is checked with both chord and infinity
  origins before source reduction.
- **Source replay:** every relation and every scalar certificate must verify;
  `G` and `Q` enter replay only by coordinates.
- **Negative mutation:** changing one nonzero coefficient of the first source
  relation by `+1` must make its source-group sum nonidentity, and changing one
  source ordinate by `+1` must fail the on-curve check.
- **Repeatability:** execute the same frozen input twice. The complete JSON
  outputs must be byte-identical. This is a replay check, not an independent
  replicate or a natural-frequency estimate.

## Predictions and decision rule

Predictions, fixed before outcomes:

1. The rank-three supplied lift will produce at least one exact non-collinear
   global relation.
2. At source size near 1000, at least one emitted relation will remain outside
   the exhaustive line/conic span and will therefore add source-relation rank.
3. Any such row will still be a relation decoded from a supplied dependent
   point set; the experiment will not establish a coordinate-only selector for
   arbitrary targets or a yield that survives fresh lift sampling.

The construction is **positive for geometric novelty** if at least one fully
replayed relation adds rank beyond line/conic aliases. It is **negative for
this construction** if no such row occurs, and **inconclusive** if extraction or
resource limits prevent a complete certified panel. In all cases the separate
arbitrary-target question remains unanswered unless a future selector consumes
only public coordinates and is evaluated on fresh targets.

## Resources and artifacts

Single local CPU process, no GPU and no cloud. Build and two executions are
capped at 10 minutes each; no timing ratio is reported. The driver is Rust and
calls the repository's existing Xedni, point-counting, finite-field and modular
relation-rank implementations. Outputs are `results.json`,
`results-replay.json`, `REPORT.md`, `diagram.svg` and `lane9a.pdf` in this lane,
plus the research note at `research_notes/Prime field relation search/lane9a.md`.
