# PROTOCOL — QRS-Tower & QRS-Split (frozen before any measurement)

Frozen: 2026-12-13 (session UTC date; the session log carries the clock time). This file and
`SEEDS.json` are committed and pushed **before** any cell is run. Later changes are dated
amendments in the section "Amendments" at the end, never silent edits. Every number produced under
this protocol is an unverified assertion tagged `[pcc:unverified]`. No `PCC-*` id is minted (no
coordinate-input evaluator is built; AGENTS.md "Coordinate-Input Gate").

## 1. Hypothesis (what is being tested)

H: for a point decomposition `R = P_1 + ... + P_m`, `P_i in V`, on an ordinary prime-order curve
`E: y^2 = x^3 + a x + b / F_p`, a factor base `V = {x : M_t(x) = c_top}` (Kummer `M_t = x^(2^t)`, needs
`2^t | p-1`; Dickson `M_t = D_(2^t)`, `D_1 = x`, `D_(2k) = D_k^2 - 2`, needs `2^t | p+1`) is
membership-tested **inside the quotient ring** `F_p[x]/(C(x))`, where `C` is the monic degree-`m`
Riemann–Roch norm quotient, and that this presentation lowers F4 solving degree and matrix size
relative to the point-level PKM balanced tower, with 100 % SAT/UNSAT agreement with exhaustive
enumeration. Goal reading per the success criterion: report each cell's gap, no pass/fail on rho.

## 2. Exact mechanisms (all built exactly in Rust, `native/qrs-tower`)

M1. Monic RR norm. Section `g = u(x) + v(x) y in L((m+1)O - (-R))`, `R = (xR, yR)`, vanishing at
`-R = (xR, -yR)`; norm `N = u^2 - v^2 f` (odd `m`) or `v^2 f - u^2` (even `m`); `N = (x - xR) C(x)`,
`C` monic of degree `m`, coefficients quadratic in only `m-1` section variables.
- even `m = 2k`: `v = (x-xR)^(k-1) + sum_{j<=k-2} v_j (x-xR)^j`, `u = v_0 yR + sum_{j=1..k} u_j (x-xR)^j`
  (for `k = 1`, `v = 1`, `u = yR + u_1 (x-xR)`);
- odd `m = 2k+1`: `u = (x-xR)^(k+1) + sum_{j=1..k} u_j (x-xR)^j + v_0 yR`, `v = sum_{j<=k-1} v_j (x-xR)^j`.
All roots of `C` lie in `V` iff `C | M_t - c_top` iff the tower `R^(0) = x`, `R^(k+1) = (R^(k))^2 (-2)
mod C` ends at the constant `c_top`. `M_t - c_top` is squarefree, so repeated-abscissa components
are excluded and one solution per decomposition survives instead of `m!`.

M2. QRS-Tower arms (same system, three presentations): `expE` (explicit `e_0..e_{m-1} = C` coefficients,
level variables `r_{k,j}` only where `2^k >= m`), `sharedF` (shared power-reduction table
`x^(m+s) mod C`), `quad` (all equations of degree <= 2).

M3. QRS-Split, `L` levels (`L = 1` the brief's split, `L = 2` recursive). Factor
`C = prod_{i=1..2^L} C_i`, `C_i | M_(t-L) - tau_i`, `tau_i` the `2^L` preimages of `c_top` under the
last `L` squarings (`tau = +-gamma`, `gamma^2 = c_top` (Kummer) or `c_top + 2` (Dickson); next level
`+-sqrt(tau)` / `+-sqrt(tau + 2)`). A branch is a composition `(k_1..k_{2^L})` of `m` with
`k_i <= 2^(t-L)` (pigeonhole; branches violating it are pruned and the pruned list is recorded).
**All valid branches are summed**: status SAT iff any branch SAT; `Sum` cost = sum of branch msolve
CPU seconds, `Par` cost = max over branches; both reported.

## 3. Instances (ordinary, `j != 0, 1728`, `a = 3`, prime order; public synthetic toy fixtures)

| id | kind | p | curve | order n |
|:--|:--|:--|:--|:--|
| K1 | Kummer | 12289 | `y^2 = x^3 + 3x + 9` | 12143 |
| D1 | Dickson | 8191 | `y^2 = x^3 + 3x + 2` | 8219 |
| K3 (hold-out) | Kummer | 40961 (`= 5*2^13 + 1`, `< 2^16`) | smallest `b >= 1`, `a = 3`, with `j != 0,1728` and prime order (rule fixed here, `b` derived by the binary after this commit) | derived |
| P256 (hold-out) | Dickson | NIST P-256 prime | published curve, `(3,3)` and `(4,3)` only if applicable | published |

Curve rule for K1/D1/K3: smallest `b` in `1..=499` with `j != 0, 1728`, group order prime and `!= p`.
(K1 gives `b=9`, D1 gives `b=2`; the binary must reproduce both, as a test.)
P256 applicability gate: msolve 0.9.4 is run on the P-256 prime once; if it refuses a characteristic
`>= 2^31`, the cell is recorded **inapplicable (solver limit)** with the receipt, not substituted.
Factor bases: Kummer coset `zeta^k * s`, `zeta = g^((p-1)/2^t)`, `g` least primitive root, shift `s`
scanned `1..499` (deterministic order), cosets deduplicated by `c_top`, ranked by (on-curve points desc,
shift asc); Dickson: bucket `x -> D_(2^t)(x)` over `F_p`, `c_top` with exactly `2^t` preimages ranked by
(on-curve points desc, `c_top` asc). Development cells use rank 0.

## 4. Reference arms (same instance, same target `R`, same V, same msolve call)

- `PKM_BAL`: point-level tower `x_{i,k+1} = x_{i,k}^2 (-2)`, top `= c_top`, balanced `S_3` chain
  (`m=2`: `S3(x_1,x_2,xR)`; `m=3`: `S3(x1,x2,z), S3(z,x3,xR)`; `m=4`: two `z`s). Defined for `m <= 4` only.
- `BIL` (`IDEA-20261109-b43920` bilinear section presentation): section incidence `g(x_i,y_i) = 0`, `y_i^2 = f(x_i)`,
  tower on `x_i`, Vieta tie `prod(x - x_i) = C(x)`.
- Matched same-target negation-map Pollard rho (Rust, same crate, same process): group operations and
  wall time per DLP on the same curve, 40 seeded targets (independent seeds from the `null_permutations`-disjoint
  `targets` stream, `rho` sub-stream).
Solver: `msolve -g 2 -v 2 -t 1` (msolve 0.9.4, `/usr/bin/msolve`), one thread, `taskset -c 10`, `ulimit -v` 4 GiB.
Timeout per msolve call: 60 s (censored cell, kept, never dropped).

## 5. Measured quantities

Per msolve call: status (`sat`/`unsat`/`timeout`/`error`), `#vars`, `#eqs`, max input degree, F4 rounds
(deg, sel, pairs, rows x cols, density, new, zero), max degree `D`, `max. matrix data` rows x cols,
`#pairs reduced`, `#rows reduced`, per-round `NNZ ~ rows*cols*density` summed (`NNZ_round_sum`), msolve
cpu seconds (self-reported), wall seconds. Timing cells are repeated 3 times when the first run is
under 5 s (median reported, all kept); one run otherwise. Host load is shared (load average > 40 at
freeze); structural metrics (D, cols, NNZ) are deterministic, times are noisy and are read as such.

## 6. Pre-registered predictions and falsifiers

P1 (bijection). QRS arms (`expE` mono, and QRS-Split `L = 1` at `(3,3)`) agree with exhaustive
distinct-abscissa ground truth on 100 % of SAT and UNSAT targets at `(m,t) in {(2,3),(3,2),(3,3),(4,2)}`,
both kinds, `>= 10` SAT + `>= 10` UNSAT per `(kind,m,t)` where that many exist (small `t` has few
sums on one coset; further ranked cosets are added until 10 SAT targets are reached or the cosets are
exhausted, the shortfall is reported). Falsifier: any miss or false positive.

P2 (solver cost, development sizes, generic UNSAT query). Best QRS arm (min over QRS arms and Split) max
degree `D <=` PKM_BAL `D` and max columns `<=` PKM_BAL's on every cell. Prototype numbers to be
reproduced (Python/msolve 0.9.4, one thread): `(2,7)` PKM `D=5`, 4333 cols, 1.74 s vs QRS `D=4`, 1193
cols, 0.58–0.72 s; `(2,8)` PKM > 30 s vs QRS 4.15–18 s; `(3,4)` PKM > 45 s vs Split 0.37–0.42 s;
`(4,3)` PKM 15.8–27.1 s, 16.5k–17k cols vs Split 0.033–0.18 s; `(4,4)` Split 4.48 s, PKM and mono time
out; `(5,3),(6,3),(7,3)` Split 0.12–0.32 s. Falsifier: QRS `D >= PKM D` AND slower on matched `(m,t)`
at 3 consecutive sizes. Cells where every `R` is a sum (`|image| = n`, no UNSAT target exists) are
measured on a SAT target and flagged `saturated`; they never count as UNSAT evidence.

P3 (scaling, decisive). `NNZ_round_sum` of the best QRS arm grows about 4–9x per level at `m=2` and about
26–30x per level at `m=3`. No sub-rho exponent is claimed. The measured growth law is reported even if it
differs. Fit: geometric mean of consecutive-level ratios over uncensored levels.

P4 (`IDEA-20261109-b43920`). BIL is slower than PKM_BAL on every cell (prototype `(3,3)`: 5438 cols, 1.95 s vs
2997 cols, 0.35 s; `(3,4)` timeout). Run on `>= 3` cells to close the lead.

## 7. Hold-out cells (derived only after this commit)

Recursive 2-level Split (`L = 2`) on `(3,5)`, `(4,4)`, `(5,4)` Kummer K1 and Dickson D1; `(2,9)`, `(2,10)`
Kummer K1; third ordinary prime K3 at `(2,7)`, `(3,4)`, `(4,3)`; P256 as in section 3. Targets for
hold-out cells come from the `targets` stream (`SEEDS.json`) after this commit; development cells use
target index `0..` of the same stream with a different tag. Positive-for-this-protocol requires P1, P2
on all development sizes **and** P2 on the hold-out cells.

## 8. Stop condition, decision vocabulary, cost boundary

Stop: every listed cell run or censored (timeout 60 s), or a wall budget of 4 h of compute exhausted
(remaining cells recorded `not-run`). Decision words: positive-for-this-protocol (P1 and P2 on development
and hold-out), negative-for-this-protocol (P1 fails or the P2 falsifier fires), obstructed (P1 and P2
hold, P3 growth keeps every arm above rho: the expected outcome), inconclusive. Never a sub-rho or
ECDLP-break claim; toy sizes only.

Cost boundary: this study measures **one solver call (one relation query)**: `C_locate + C_miss +
C_witness` in the brief's cold formula, via msolve CPU seconds, F4 matrix size and NNZ. `C_base`,
`C_setup`, `C_rank`, `C_LA`, `C_descent`, `C_recovery`, `C_check` are **not measured** (msolve exposes no
field-op counters; group/field operation counts of the solver are `unknown`, never zero). A lower
bound on relation-collection cost = (|FB points| + 1) / P(SAT) queries x per-query cost is reported next to
the matched rho (group ops, wall time) and labelled lower bound; the end-to-end total is `unknown`.

## 9. Independent checks

Exhaustive ground truth (all `C(|V ∩ E|, m)` subsets x `2^m` signs); A/A repeatability (same inputs
twice, identical structural metrics); branch-order permutation null (`null_permutations` stream: Split
branches summed in a shuffled order give the same status); planted controls (SAT target = sum of the
`m` smallest-abscissa points); sign-flip control (`-R` has the same status as `R`). Replay: `qrs-tower
replay results.jsonl` rebuilds each system from the recorded cell key and checks the SHA-256 of the
msolve input file against the recorded hash.

## 10. Related work (cited, not re-implemented)

- `isogeny-labs/crypto#8125` (`research/prime-ic-novel-leads-20261213`): rational-graph RR bases, Miller trees,
  same-sign `m=3` parabola quotient-Horner. Adjacent, not duplicate.
- research-kb: `source:13c233fff93bab742d135ed6c12bb7b6` (`crypto:research/notes/index-calculus/RESEARCH_PKM_TOWER_ORACLE.md`),
  `source:601058f8defc3b0c82b523447ce8819c` (`crypto:docs/ic/factor-base-encyclopedia/README.md`, PKM D staircase, naive
  presentation `D = 2^t + 2`), `source:0ac2e5271a2e8868d253203f0f6976ab`
  (`crypto-autoresearcher:knowledge/leads/ecdlp/ic-prime/LEAD-ICP-pkm-tower-algebraic-oracle.yaml`),
  `source:9d11937fc9f940f5b180507682f48006` (`crypto-lean:CryptoLean/SplitPrime/Obstruction.lean`, a quotient-ring
  tower faithfulness lemma `tower ends at c iff U | M_t - c` for monic `U` — prior art for the equivalence in M1;
  this lead's addition is its coupling to the RR norm, so no novelty claim beyond that is made).

## Amendments

(none)
