# PROTOCOL — large-prime residual relations at m = 3 and m = 4 (runs L9)

Frozen 2026-12-14, before any measured cell. Study id
`prime_field_large_prime_residual_20261214`. Branch
`research/prime-large-prime-residual-20261214`, PR
isogeny-labs/cryptanalysis#2828, Conductor task `T-737`.

Every number produced under this protocol is an unverified assertion carrying
the literal tag `[pcc:unverified]` until CI signs a verdict. **No `PCC-*` id is
minted by this work**: the commit carries no coordinate-input evaluator
`f(E, G, x(Q), y(Q))` evaluated across all nonzero scalars on a control curve,
so under the repository's Coordinate-Input Gate it earns zero claims, and every
sentence reporting a number is tagged instead. No sub-rho, end-to-end or
NIST-size claim is made or implied.

## 1. Question and hypotheses

**Question.** Do single- and double-large-prime *partial* relations raise the
base rank gained per charged operation of prime-field elliptic-curve index
calculus above the full-relation baseline, once locating the large legs, the
merging of partials, and the linear-algebra fill those merges create are all
charged?

- **H1 (the lead).** There is a window multiplier `kappa > 1` and an arity
  `m in {3, 4}` at which an arm accepting partial relations with one or two
  legs outside the base reaches strictly more base rank per charged group
  operation than the full-relation arm at `kappa = 1`, on the same instance,
  from the same frozen relation stream, with every phase charged.
- **H0 (the prior-art prediction).** It does not: the decomposition oracle
  must *locate* the large legs — an elliptic curve carries no smoothness
  test — so the per-attempt oracle cost grows with the large window, and the
  merged rows densify the elimination, and the two together cancel the yield
  the wider window buys.

H0 is the prime-field analogue of the closure in
`crypto-autoresearcher:ledger/proposals/IDEA-20260926-1db0e8.yaml`, which
prices every `j`-large-prime composition on a **binary subspace** factor base,
derives that the Gaudry–Thomé–Thériault–Diem double-large-prime gain does not
transplant to elliptic bases, and names as the single reopening condition an
oracle whose cost is **flat in the large block**. That record does not charge
the linear algebra; this protocol does, and it reports the oracle's window
scaling separately so the reopening condition can be read off directly.

**Falsifier.** If, at every `kappa in {2, 4, 8}`, every rung and both arities,
the `slp` and `dlp` arms are at or below the `full` arm on base rank per
charged group operation (and per charged field operation), reproduced across
all three replicate streams, the lead is **negative for this protocol**.

**Stop condition.** Each arm stops when the base block reaches full rank, or
when the shared charged group-operation budget for that instance is spent, or
at the attempt cap. Censored cells are retained and reported as censored;
they are never dropped and never rerun with a different budget.

## 2. Mechanism, exactly

Let `E/F_p: y^2 = x^3 + a x + b`, `r = #E(F_p)` prime, generator `G`.

- **Base block.** `F = {P in E(F_p) : x(P) < B}`, one canonical representative
  per abscissa (the one with the smaller ordinate; `-P` shares the abscissa and
  is recovered by sign at lookup). `B = ceil(p^(1/m))`.
- **Large block.** `L = {P : B <= x(P) < kappa * B}`. A "large prime" is a point
  of `L`. The *search window* of an arm is `B` or `kappa * B`.
- **Relation.** A decomposition `R = sum_t eps_t P_t` of `R = [a] G` with
  `eps_t in {+1, -1}` and every `P_t` in the window gives the row
  `sum_t eps_t log P_t = a (mod r)` over the columns of the window.
- **Partial relation.** A row with a nonzero in an `L` column. It is stored as
  the pivot of that column. A later row touching that column is reduced
  against it; that reduction *is* the subtraction that merges two partials. A
  cycle in the large-prime graph is the case where the reduction annihilates
  every `L` column at once and the row drops into the base block. The whole
  mechanism is the column ordering "auxiliary before base"; nothing is special
  cased, and the fill the merges create is charged where it falls.

**Oracle (point decomposition).** Exact meet in the middle over the window,
not a Gröbner solve. A signed pair table holds `s_i P_i + s_j P_j` for every
unordered pair of window points, indexed by abscissa.

- `m = 3` (`PDP3direct`): for each window point `P_k` and each sign `s_k`,
  compute `R - s_k P_k` (one group operation) and look its abscissa up in the
  pair table. The scan starts at a frozen per-attempt offset and wraps, and
  returns the **first** decomposition the arm accepts. A miss is an exhausted
  scan: there is then no acceptable decomposition of `R` in that window.
- `m = 4`: the same table, used as a 2 + 2 split. For each table entry `A` and
  each sign, compute `R -+ A` and look it up. A miss is again exhaustive.

Choosing a lookup oracle makes the comparison a statement about the large-prime
accounting rather than about `F4` behaviour, and it is the cheapest correct
oracle at toy scale. Its cost grows with the window, which is precisely the
property H0 turns on, so the receipts carry `gops_oracle_scan` separately from
the rest of collection: a reader can substitute another oracle's window scaling
without rerunning anything. `msolve` (the repository's allowed external Gröbner
baseline) is deliberately **not** used, because no polynomial system is solved
anywhere in this pipeline.

## 3. Arms

Paired on the same instance, the same frozen relation stream, the same binary,
the same counters and the same charged budget.

| arm | window | base columns | auxiliary columns | accepts |
|---|---|---|---|---|
| `full` | `B` | all | none | every leg in `F` |
| `bigbase` | `kappa B` | all | none | every leg in the window |
| `slp` | `kappa B` | `x < B` | `x >= B` | at most **one** leg in `L` |
| `dlp` | `kappa B` | `x < B` | `x >= B` | at most **two** legs in `L` |

`full` is the baseline the lead must beat. `bigbase` is the control that
separates "large primes help" from "a bigger base helps": it has `kappa` times
as many unknowns to pin and no large-prime trick. `slp` and `dlp` are supersets
of `full` in what they accept, which is the honest formulation — an
implementation that admits partials also keeps the full relations it finds.

`full` runs at `kappa = 1` only (at `kappa = 1` it coincides with `bigbase`).
`bigbase`, `slp`, `dlp` run at `kappa in {2, 4, 8}`.

## 4. Instances and panel

`p` is the first prime at or above `2^bits`, so the modulus is a function of
`bits` alone. `(a, b)` is the first pair in the `curve` stream's order that is
nonsingular, has `j != 0, 1728` (ordinary, non-special: no CM control is
intended) and has **prime** `#E(F_p)`; then `r = #E(F_p)` and the whole group is
the DLP subgroup. `G` is the point at the first abscissa in the `factor_base`
stream's order that lifts. The single target is `Q = [d] G` with `d` from the
`targets` stream.

The curve order is **counted exactly** — the quadratic character of
`x^3 + a x + b` summed over the whole field against a precomputed residue
bitset — so no order-counting heuristic enters an instance. Deriving `p`,
`(a, b)`, `G`, `d` and `Q` is fixture construction: it runs outside every
measured interval and outside the charged counters. `d` stays in evaluator
custody: the solver path reads only `(E, G, Q)`, and `d` is used only to build
`Q` and to check a recovered answer.

- `m = 3`: `bits in {16, 18, 20, 22, 24}`, `B = ceil(p^(1/3))`.
- `m = 4`: `bits in {16, 20, 24}`, `B = ceil(p^(1/4))`.
- `kappa in {1, 2, 4, 8}`.
- **3 independent replicate streams** per cell. A replicate is an independent
  sample; a repeated seed is a repeatability check and is reported as the A/A
  control, never as a fourth sample.

## 5. Budget, identical for every arm on an instance

- Charged group-operation budget: `256 * B^2`, covering factor base + pair
  table setup + relation collection + linear algebra. Identical across arms on
  one instance, so the denominator of "rank per charged operation" is bounded
  the same way everywhere and a censored cell stays comparable.
- Attempt cap: `2000 * B + 20000`.
- Host: one thread, pinned with `taskset -c 11` (never CPUs 0-3 or 32-35),
  under 4 GB resident.

## 6. Cost accounting boundary

Every multiplication, inversion, addition and group operation in the crate goes
through one counted module; the counters are read around each phase, so the
phases are exclusive and their sum is the charged total. Group operations and
field operations are both reported, with multiplications and inversions in
separate columns. The field-operation total uses the **declared** conversion
"one inversion = 30 multiplications"; the raw `fmul` and `finv` columns sit
next to it, so the conversion never hides a cost.

Cold single-target accounting, in this protocol's phase names:

`C_cold = C_factor_base + C_setup + C_collect + C_LA + C_descent + C_check`

- `C_factor_base` — enumerating the window's points.
- `C_setup` — building the signed pair table (the oracle's precomputation).
  It is charged to **every** arm that uses that window: cold accounting assumes
  empty caches per arm. The table is physically built once per window and the
  recorded build cost is attributed to each arm using it; the receipts record
  this.
- `C_collect` — every attempt, including misses and timed-out scans, plus the
  per-relation witness check (recompute `sum eps_t P_t` and compare to `R`).
- `C_LA` — structured elimination and back substitution.
- `C_descent` — the target descent, identical in every arm.
- `C_check` — the final `[d] G == Q` check.

A missing phase makes a total **unknown**, never zero. Arithmetic is affine
Weierstrass, one inversion per group operation, identically in every arm and in
the rho reference; a projective pipeline would move work from `finv` to `fmul`
and would not change any arm-to-arm ratio.

**Linear algebra, stated as a limit.** The solver is exact structured Gaussian
elimination with the auxiliary columns pivoted out first. It is **not** the
block Wiedemann a production pipeline runs on the filtered core, so the
*absolute* linear-algebra share reported here is an upper bound relative to a
sparse iterative solver. Every arm pays the identical solver, so arm-to-arm
ratios are unaffected by that choice.

## 7. Reference arms

1. **The full-relation arm** at `kappa = 1` — the index-calculus baseline this
   lead must improve on, frozen with this protocol and its receipts.
2. **The bigger-base control** — `bigbase` above.
3. **Matched single-target negation-map Pollard rho**, on the same `Q`, in the
   same binary, same process, same counters, same affine arithmetic. Its
   charged interval starts at the first target-dependent walk step and stops
   when the scalar is recovered and independently verified; fixture
   construction is outside it. Additive walk with 32 partitions, the negation
   map folding `P` with `-P`, distinguished points at a mask sized near
   `sqrt(r)`, and a deterministic doubling escape from fruitless cycles with
   every escape counted. 3 replicate seeds per instance. The gap to rho is
   reported on every row as the distance remaining, never as a pass/fail gate.
4. **The strongest existing native prime-field large-prime baseline**,
   `suite/src/cryptanalysis/prime_orbit_index_calculus.rs`, which implements a
   single-large-prime variation at `m = 2` over automorphism orbits. It is
   cited as prior art, not re-run: it is a different arity and a different base
   construction, so a number from it would not be a paired comparison.

## 8. Independent checks

- **Per-relation witness check.** Every accepted decomposition is verified by
  recomputing the signed sum on the curve. A failure is counted, never
  silently dropped. Expected: zero.
- **Replay of merged rows.** For a sample of final base pivot rows, the row is
  rebuilt from its recorded sparse combination of source relation ids and the
  combination is checked to be a group identity:
  `sum_i w_i (sum_t eps_t P_t) == [sum_i w_i a_i] G`. Charged separately and
  never inside an online interval. Expected: all verify.
- **Permutation null.** The same arm with every large-leg *occurrence*
  relabelled to a uniformly random auxiliary column. Shared large primes, and
  therefore the cycles, become spurious, so the combinations the elimination
  produces must stop being group identities. Expected: the null's replay rate
  collapses. (A single *global* permutation of the auxiliary block would be no
  null at all: it is a column permutation, so exactly the same combinations
  annihilate the block and every replay still verifies. The null must break the
  correspondence per occurrence. Recorded here because it is the mistake this
  control is easy to get wrong in.)
- **Positive control.** Planted decompositions — targets built as signed sums
  of window points — must be found and verified by both oracles (unit tests).
- **A/A control.** One cell per instance rerun with the identical seed; the
  charged counters and the rank must be identical. Any difference means the
  harness is not deterministic and invalidates the panel.
- **End-to-end correctness.** Where the base block reaches full rank, the
  target descent recovers `d` and the run checks `[d] G == Q`.

A panel whose controls fail is not reported as cells: the harness is fixed and
the panel rerun.

## 9. Pre-registered outcome map

- **Positive.** `slp` or `dlp` strictly above `full` on base rank per charged
  group operation at some `(m, rung, kappa)`, holding across all three
  replicates, with controls passing. Reported as a **stage** improvement in
  relation collection plus linear algebra, never as an end-to-end or sub-rho
  claim.
- **Negative for this protocol.** The large-prime arms at or below `full`
  everywhere. Reported as a negative result with the measured constants and the
  phase that eats the gain.
- **Obstructed.** Controls fail, or the budget censors so many cells that no
  arm reaches comparable rank.
- **Inconclusive.** Replicate spread covers the baseline.

## 10. Artifacts

`SEEDS.json` (frozen first), `cells.csv` (one row per arm-run, failures,
censored and null rows included), `results-summary.json`
(`lpresidual.results/v1`), `rank-per-op-m3.svg` and `rank-per-op-m4.svg`,
`REPORT.md`, and `lean/` with the Lean 4 proof of the elimination identities
the pipeline relies on. Source hashes of every crate file and of `SEEDS.json`
are recorded in the report.
