# Protocol — Shifted-m2 QQ-Horner split-graph m=3 all-8 decomposition (PR #2755 follow-up)

Frozen: 2026-12-14T00:09Z, before any measurement on held-out targets. Seeds: `SEEDS.json`
(frozen first; root `0xa1fc781e4a187d89`). Study ID: `PRIME-FIELD-SHIFTED-M2-QQ-20261213`.

## Question

Can the 6 mixed-sign branches of split-graph `m=3` all-8 decomposition be solved by reduction to
same-sign `m=2` solvers on **shifted targets** (pigeonhole: among the 3 signs of
`eps1 P1 + eps2 P2 + eps3 P3 = R` at least two coincide, so `eps P_i + eps P_j = R + eps P_k` is a
same-sign `m=2` relation on `Q = R + eps P_k`), eliminating PR #2755's bivariate
`(5d-5) x (5d-5)` Collins subresultant PRS, at equal relation yield (100% bijection vs exhaustive
ground truth) and component field-op cost at least 5x below PR #2755's reported per-target
`all8` cost at matched `(p,d)`?

## Mechanism (exact, per target R)

- Split graph: `V = {(v, ±h(v))}`, `h^2 - f = lc·N(x)`, `N` splits into `2d` distinct roots,
  `|V| = 2d`, built by the nodal-quotient builder (interpolate degree-`d` `h` through `d+1` nodes,
  divide `h^2 - f` by `N`, Frobenius-screen the degree-`d-1` quotient, extract its `d-1` roots).
- **Shifted target loop:** for each `P_k ∈ V` and `s_k ∈ {+1,-1}` (`4d` targets
  `Q = R + s_k·P_k`), call the same-sign `m=2` solver on `Q`. Mixed-sign triples
  `(eps,eps,-eps)` are found at `(P_k, s_k) = (P_minority, -eps)`; same-sign triples
  `(eps,eps,eps)` at `(P_k, s_k) = (P_any, +eps)` (any of the three; canonicalized by index sort).
  All `4d` point-additions share denominators `(x_k - x_R)`: one Montgomery batch inversion.
  `x_k = x_R` doubling cells are handled by the generic curve add (a prototype mismatch source).
- **Same-sign m=2 by quadratic-quotient Horner:** the secant line through `-Q=(xQ,-yQ)` with slope
  `mu` cuts `E` in `-Q, P1, P2`; in `t = x - xQ` the residual quadratic is
  `L_mu = t^2 + (3xQ - mu^2)t + (3xQ^2 + a + 2 mu yQ)`. Reduce `h(x)` mod `L_mu` by Horner
  (remainder `r1(mu)x + r0(mu)`, `deg_mu ≤ 2(d-1)`); branch `eps` requires
  `r1 - eps·mu = 0` and `r0 + eps(mu·xQ + yQ) = 0`; the inversion-free univariate pseudo-GCD
  (PR #2755's `upoly_pseudogcd` convention) of the two gives `mu`; roots by Cantor–Zassenhaus with
  the Frobenius split `gcd(g, x^p - x)`. One Horner pass serves BOTH `eps` (r0, r1 are eps-free).
- **m=2 all-4** (ratchet first stage): `U(x) = r1 x + r0`, `V(x) = mu x - (mu xQ + yQ)`;
  opposite-sign pairs satisfy `Q_mu(x) | U^2 - V^2`, giving two univariate conditions
  `e1 = (r1^2 - mu^2)P + 2(r1 r0 + mu c)`, `e0 = (r1^2 - mu^2)S + (r0^2 - c^2)`;
  one pseudo-GCD catches all 4 sign branches in one Horner pass.
- **End-to-end ratchet (P3):** walk `R_t = a_t G + b_t Q`; try `m=2` all-4 first; on miss (no new
  rank row) call shifted-`m=3`-all-8; insert `±1`-coefficient rows mod `r`; incremental rank;
  solve the `2d+1`-unknown system; verify `[k]G = Q` by scalar replay.

## Instances (public synthetic / toy; ordinary curves j ∉ {0, 1728})

Pinned in `SEEDS.json`: PR #2755's committed track-4 curves for `p=131` (`a=7,b=104,r=139`),
`p=1009` (`a=81,b=926,r=997`), `p=4099` (`a=263,b=3596,r=4129`); deterministic `find_curve`
for `p=149/137/157`. Split graphs are **fresh fixtures, not PR #2755's** (its committed receipts
record per-cell aggregates and e2e curves only — see SEEDS.json note). Component cells:
`fresh-p131-d3` (138 targets, exhaustive), `fresh-p149-d3` (150, exhaustive),
`fresh-p137-d4` (156, exhaustive), `fresh-p157-d5` (32), `probe-p1009-d5` (32),
`probe-p4099-d5` (32), `probe-p4099-d6` (16). End-to-end cells: `e2e-p131-d3`,
`e2e-p1009-d5`, `e2e-p4099-d5`, 16 fresh hold-out targets each.

## Reference arms (same binary, same unit, same interval)

1. **Matched same-target negation-map Pollard rho** (Teske-16 steps, fruitless-cycle restart,
   coordinate-only, exact counted field ops): the matched reference for every end-to-end row.
2. **PR #2755 reported numbers** (charged field ops = adds + muls + invs, same convention):
   per-target `all8` = 51,952 / 52,446 / 590,984 / 3,431,931 at
   `(131,3)/(149,3)/(137,4)/(157,5)` (from its `results-summary.json` track_1 charged ops ÷
   targets); hybrid cold end-to-end 30,993,176.1 ops @ 11.31 trials (`p=1009,d=5`) and
   146,361,044.6 @ 43.19 (`p=4099,d=5`); matched rho mean ops 2,440.4 / 2,993.0.
   No PR #2755 per-target all-8 datum exists at `(1009,5)/(4099,5)/(4099,6)`: those cells are
   scaling rows paired against the nearest same-`d` datum and labelled as such.
3. **Generic MITM pair-table** (built once per split graph, charged; queried per target): the
   honest ceiling (P4).

## Cost accounting boundary (identical interval for candidate and references)

`C_cold = C_base + C_setup + N_attempts·(C_locate + C_miss + C_witness) + C_rank + C_LA +
C_descent + C_recovery + C_check`, all counted in-field in the same binary, reported as
`field_adds + field_muls + field_inversions` (mul-equivalent `muls + 10·invs` also reported):
- `C_base`/`C_setup`: split-graph construction (nodal-quotient builder) + walk-table setup.
- `N_attempts`: walk trials; `C_locate` walk group-add; `C_miss`/`C_witness`: m=2-all4 and
  shifted-m3 solver field ops for every trial (failed and successful, charged to that target);
  `C_rank`: incremental mod-r row reduction ops (counted, not dummy); `C_LA`: final Gauss mod r;
  `C_descent`: none (ratchet inserts rows directly); `C_recovery`: `k` extraction;
  `C_check`: scalar replay `[k]G == Q`.
- Group operations (GAE) and `S = mean_group_steps / sqrt(r)` reported alongside; rho's clock:
  first target-dependent walk computation to verified scalar (launch, fixture construction,
  walk-table setup excluded; the shared Teske table is charged inside the rho arm itself).

Missing counters make a total "unknown", never zero.

## Success / stop / falsifier conditions (pre-registered)

- **P1 (bijection):** shifted-m2 all-8 equals the exhaustive ground-truth relation set
  (all 8 sign branches, distinct indices) on 100% of targets of every component cell.
  Falsifier: ≥ 1 mismatch (any cell).
- **P2 (component cost):** per-target field ops ≥ 5x below PR #2755's reported per-target
  `all8` at the four matched `(p,d)` cells. Falsifier: ratio < 5x at any matched cell.
- **P3 (end-to-end):** coordinate-only cold `[k]G = Q` recovery on 100% of fresh hold-out
  targets with total cold field ops ≥ 50x below PR #2755's reported hybrid cold ops at
  `p=1009/4099` (30.99M / 146.4M), and mean walk trials within ±25% of PR #2755's
  (11.31 / 43.19). Falsifier: any failed recovery, ratio < 50x, or trial drift beyond ±25%.
- **P4 (honest ceiling, MUST be reported):** on the same base the charged MITM pair-table query
  cost per target vs shifted-m2 per target; if MITM is cheaper at `d ≥ 5`, the result is an
  algebraic-component win over PR #2755's arm, NOT an IC speedup — stated in the abstract.
- **Stop condition:** all cells measured once (plus one replay per cell) or irrecoverable
  implementation failure; keep every failure, timeout, and censored cell.

## Decision vocabulary

- **Positive-for-this-protocol:** P1 and P2 hold on all cells and P3 holds on fresh hold-out targets.
- **Negative-for-this-protocol:** P1 fails or the P2 falsifier fires.
- **Obstructed:** P1–P3 hold but P4 shows MITM cheaper on the same base (EXPECTED; an
  algebraic-arm win over PR #2755, not an IC speedup — said in the abstract and the PR title
  stays "replaces the PRS").
- **Inconclusive:** P1/P2 hold but P3 partially fails (e.g. trial drift beyond ±25% with the
  ops condition holding), or cells were censored.

## Independent checks

1. **Replay:** first target of every component cell re-run on identical public inputs
   (repeatability, not an independent replicate).
2. **A/A-style independent replicates:** the three `d=3` cells are independent fresh fixtures;
   two additional fresh split graphs at `p=131,d=3` (factor_base stream offsets) replicate the
   bijection and per-target cost band.
3. **Planted control:** a planted mixed-sign triple `R = eps1 P_i + eps2 P_j + eps3 P_k` and a
   planted m=2 pair must be found (with exact indices/signs) by the respective solvers.
4. **Permutation null:** factor-base relabeling (null_permutations stream) must not change the
   relation set after index mapping, and per-target op counts must be unchanged.

## Implementation language and artifacts

Rust only. The module `suite/src/cryptanalysis/prime_shifted_m2_qq.rs` (registered in
`suite/src/cryptanalysis/mod.rs`) is the single source of truth; the standalone zero-dependency
crate `research/prime_field_shifted_m2_qq_20261213/native/shifted-m2-qq/` includes it by
`#[path]` and drives the experiment (full `suite` build is infeasible in this sparse worktree:
`suite/src/bin` and the suite's path-dependency crates are not checked out; two heavy rustc jobs
run on the shared host). `cargo clippy --all-targets -- -D warnings` and
`cargo test --release` on the standalone crate. Receipts:
`results-summary.json`, `cells/*.jsonl`, `e2e.jsonl` under the research dir. No `PCC-*` claim is
minted (no coordinate-input evaluator across all nonzero scalars is built in this change); every
number is tagged `[pcc:unverified]`.
