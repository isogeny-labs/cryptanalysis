# Prime-field ECDLP index calculus: what twelve driven leads established (2026-12-13 to 2026-12-15)

Synthesis of one workstream: twelve leads from the atlas and from new design, each run under a frozen protocol with pre-registered predictions and a falsifier, each in its own pull request. Nine are merged at the time of writing, three are finishing (section 4). Every number quoted here is the producing study's assertion, carried with its `[pcc:unverified]` tag; the independent validation study (section 3) re-derived the headline numbers of the first three merged studies from raw data with its own programs and found the decision words entailed in all three.

Scope: public synthetic toy instances only (group orders up to about 2^24). Nothing here is a sub-rho claim, an ECDLP break, or a statement about NIST-size curves.

## 1. The obstruction, named

For an ordinary prime-order curve over `F_p` with `r = #E(F_p)`, an index-calculus pipeline needs (i) a factor base `V` of size `B`, (ii) a decomposition oracle that writes a walk point as a sum of `m` base points, (iii) linear algebra over `F_r`. The generic floor is known: a meet-in-the-middle oracle at arity `m` costs `B^(ceil(m/2))` per query, and the charged pipeline never lands under Pollard rho at any arity. The question this workstream attacked was whether *structure* (algebraic presentation, base structure, target correlation, coordinate statistics, lifts) moves any of the three components below that floor.

**It does not, at every point measured, and the reason is the same each time: the structural gain is a constant factor on the exponent-carrying term, or it moves cost into a term that grows faster.** Concretely:

| component | what structure was tried | measured effect `[pcc:unverified]` | why it does not change the exponent |
|---|---|---|---|
| decomposition oracle (algebraic) | `S_m`-invariant quotient-ring tower with the monic Riemann–Roch norm, plus a one-level characteristic split (QRS-Tower / QRS-Split, PR #2794) | F4 degree `D <=` the point-level tower on 32/32 cells; max columns 3.6x to 267x smaller; solve time 50x to 478x faster; 200/200 agreement with exhaustive enumeration | NNZ per F4 round still grows 4–9x per tower level at `m = 2` and 26–30x at `m = 3`: per-query cost is a power of `B` that meets or exceeds the meet-in-the-middle table |
| decomposition oracle (mixed signs) | pigeonhole reduction of all eight sign branches of `m = 3` to same-sign `m = 2` on shifted targets, univariate pseudo-GCD instead of a bivariate subresultant chain (PR #2795) | 0 mismatches on every target; 21.6x to 257x fewer field ops than PR #2755's chain; end-to-end 37x / 101x matched rho in field ops | a generic pair table on the same base is about 62x cheaper per target at `d = 5`; the win is over the replaced algebraic arm, not over the generic oracle |
| linear algebra | correlated target streams (arithmetic progressions, doubling chains, low-x) (PR isogeny-labs/crypto#8148) | 2-core size and Markowitz elimination cost within noise of iid targets and matched random matrices at 14–20 bits | no block or separator structure is induced; the `m = 2` connectivity channel is the one open item (section 4) |
| relation yield | single- and double-large-prime partial relations with cycle merging (PR #2828) | rank gained per charged op is 0.001x to 0.104x of the full-relation baseline at every rung, both large-prime windows, linear algebra charged | the large-prime graph is too sparse to connect inside the op budget, and weight-4 rows cost more in fill than they return in rank |
| base structure (statistics) | Gowers `U^2`, `U^3`, additive energy, multiplicative energy of `log_G(V)` for x-interval, Kummer, Dickson and split-graph bases (PR #2796), with a power study (PR #2829) | every ordinary base within `|z| < 3` of size-matched random negation-closed nulls at `N <= 8219`; the multiplicative-energy statistic detects CM orbit bases (`z = +52.5` at `j = 0`, `+21.0` at `j = 1728`) and nothing else | constructible bases are indistinguishable from random subsets by every additive and multiplicative statistic with power at these sizes; the `U^3` instrument is itself 58–90 % additive-energy term at these densities |
| lifts and heights | Ward's elliptic-divisibility-sequence periodicity height and the prime-to-`p` formal-group discrepancy, exactly mod `p^7` (PR isogeny-labs/crypto#8147) | quasi-quadratic laws hold on 192,060 / 192,060 and 2,400,000 / 2,400,000 checks; the naive `k^2` scaling holds 0 times; the discrepancy is uniform on the formal group (KS below threshold on 8/8 cells) | the height is masked by `+ log_p W_k`, which needs `k`; the lift discrepancy carries no three-term smoothness information |
| weak classes | coordinate statistics from at most `T` sampled points against anomalous, small-trace, supersingular and prime-order classes, 200 curves per class at 16–18 bits (PR #2883) | the anomalous class separates at AUC 0.80 to 0.91 at `T = 4096` on 8 of 8 primes, but the separation is a subgroup-order artefact: readings track `log2 r` (Spearman −0.86 to −0.97); with an `r`-matched reference, AUC 0.51 to 0.60 | what the instruments see is public information (the subgroup order), not the trace class; the "instrument-blind" verdict stands |

## 2. What this adds to the barrier map

1. **The exponent lives in the per-query oracle cost, and every algebraic presentation changes it by a constant.** The strongest new solver result of the workstream (QRS, 50x–478x over the point-level tower) shifts the degree-vs-levels staircase by two tower levels at `m = 2` and solves `(4,4)`, `(5,3)`, `(6,3)`, `(7,3)` cells the previous engine could not finish — and still leaves a per-level growth law above the generic oracle. This is the measured form of the barrier map's "presentation changes mostly rename the same degree".
2. **Non-decomposition levers were each measured and each came back flat or dominated**: target correlation (no matrix structure), large primes (no rank per op), base statistics (no quadratic-phase or multiplicative structure on ordinary curves), heights and lifts (exact laws, no leak), coordinate instruments (subgroup-order artefact).
3. **The statistics closures are stated with their reach.** The `U^3` closure of `IDEA-20261109-6a9a3d` is valid for quadratic-phase correlation above `Gamma_17 ~ 0.5–1.0` and uninformative below; the detection of the planted control depends on the Legendre class of its frequency, so `rho_min(N)` has no measurable rate at these sizes.
4. **Independent validation happened** (PR #2885): fresh rebuild, byte-identical replay, independent re-derivation (QRS 46 pass / 3 last-digit presentation defects; shifted-m2 155 pass / 0 fail; `U^3` 101 pass / 1 mis-transcribed table cell), Lean files built with standard axioms only, decision words entailed by the frozen falsifiers in all three.

## 3. Study index

| PR (repo) | lead | decision | closes / advances |
|---|---|---|---|
| cryptanalysis#2794 | QRS-Tower and QRS-Split | obstructed | new solver presentation; `IDEA-20261109-b43920` closed negative (slower on 6/6 cells) |
| cryptanalysis#2795 | shifted-m2 QQ-Horner | inconclusive (trial-drift band failed; ops and bijection hold) | PR #2755's mixed-sign chain replaced; same-walk A/B named as the open test |
| cryptanalysis#2796 | `U^2`, `U^3`, `E^+`, `E^x` of `log_G(V)` | negative-for-this-protocol | `IDEA-20261109-6a9a3d`; `E^x` validated as a CM-orbit detector |
| cryptanalysis#2829 | power of the `U^3` instrument | closure stands with its reach measured | power caveat of #2796 made precise |
| cryptanalysis#2828 | large-prime residual relations | negative-for-this-protocol; 2-LP obstructed by fill | L9 of `smoothness_representation_leads_20261210` |
| cryptanalysis#2883 | weak-class instrument calibration | open lead, diagnosed as subgroup-order artefact | `LEAD-EXO-weak-class-instrument-calibration`: `r`-matched follow-up named |
| cryptanalysis#2885 | independent validation of #2794, #2795, #2796 | confirmed-with-exceptions / validated / confirmed-with-exceptions | episode records |
| crypto#8147 | Ward EDS height and formal-group discrepancy | closure | `IDEA-20261109-65e19e`, `L6` |
| crypto#8148 | correlated target streams | inconclusive for the full hypothesis; negative on the falsifier | `SUBEXP-3` closed on 2-core / SGE cost, open on `m = 2` connectivity |

Raw data for every study lives in the `isogeny-labs/artifacts` store with tracked pointers (studies `20261212-isogeny-factor-base-yield` onwards; this workstream's are the `20261214-prime-*` studies, store PRs #1–#5).

## 4. Open after this wave, each with its cheapest discriminating test

| open item | origin | cheapest test | falsifier |
|---|---|---|---|
| is the F4 wall a function of `(size, arity)` only, independent of base structure? | `IDEA-20261109-42f44f`, `LEAD-SYN-S2`/B5 | matched-size presentation sweep with an unstructured random base (PR #2827, in flight) | a structured arm lowers `D` by `>= 1` against random at three consecutive sizes |
| the replicated AP-chain deviation at `m = 2` | PR crypto#8148 | order-class, shuffled-order and restart controls (PR crypto#8170, in flight) | deviation persists under all controls at `>= 3 sd` at two sizes |
| the trial drift of #2795 (`+38.7 %`, `+29.4 %` outside `±25 %`) | PR #2795 | same-walk A/B against PR #2755's hybrid on identical fixtures | drift vanishes under the shared walk |
| a cheap exact numeric membership test for tower bases and its symbolic growth | `LEAD-ICP-shared-coefficient-membership` | Graeffe identity, op counts vs root-finding and quotient-ring tests (PR #2884, in flight) | slower symbolic degree growth than the quotient-ring tower |
| weak-class instruments with the subgroup order matched | PR #2883 | `r`-matched classes, sampling without replacement | any trace-class separation surviving at AUC `>= 0.60` on two primes |
| the fall-degree staircase at `t ~ 45` and `D(8,3)` | `mythos-run-rho` G1, `CH-L1` | the 130–380 GB cells on larger hardware | slope `<= 0.066` |

**The bar for a new lead.** After this wave a prime-field index-calculus lead is only worth a frozen protocol if it exhibits a mechanism whose amortized per-query decomposition cost is `o(B)` or whose cold single-target cost is `o(sqrt(r))` with setup charged, and it arrives with a cheapest discriminating test and a pre-registered falsifier. Presentation-level improvements to Gröbner solving, base statistics, target schedules, partial relations, lifts and coordinate instruments have all been measured and are closed for this protocol.

## 5. Standing

Synthesis only; no new measurement, theorem, claim, curve or benchmark row. All quoted numbers are unverified assertions of their producing studies, tagged `[pcc:unverified]`, and carry no `PCC-*` id. The in-flight leads (section 4) are reported by their own PRs when they land; this report will be amended once, not maintained.
