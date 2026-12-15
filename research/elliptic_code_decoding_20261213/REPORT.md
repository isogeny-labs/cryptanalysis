# Elliptic-code list decoding as a relation finder — measured verdict

**Lead:** `LEAD-ICP-elliptic-code-list-decoding`
(`crypto-autoresearcher:knowledge/leads/ecdlp/ic-prime/LEAD-ICP-elliptic-code-list-decoding.yaml`,
reviewed 2026-11-04). **PR:** cryptanalysis #2757. **Date:** 2026-12-13.
**Runtime:** OpenCode. **Status:** measured; verdict below. Every number
`[pcc:unverified]`.

## Question

Can Zhang–Liu elliptic-code list decoding (ePrint 2018/795, ProvSec 2019) find
the minimum-weight codewords of the factor-base evaluation code — the
k-subsets of the factor base decomposing the target — more cheaply than plain
enumeration of k-subsets?

## Verdict

**No. "Enumeration in disguise — and worse."** The exact list-decoding arm
finds *exactly* the same relations as plain enumeration in every paired cell
(set equality, digests below), and never at lower cost per relation:

| cell | p | B | k | relations | E mul-equiv | L muls | ratio L/E |
|------|--:|--:|--:|--:|--:|--:|--:|
| S2.2 | 509 | 64 | 2 | 2 | 47,840 | 65,152 | **1.36×** |
| S2.3 | 509 | 64 | 3 | 74 | 1,006,112 | 49,743,552 | **49.4×** |
| S2.4 | 509 | 64 | 4 | 1,235 | 15,619,760 | 33,759,290,624 | **2,161×** |
| S1.2 | 65537 | 256 | 2 | 2 | 1,217,152 | 33,554,944 | **27.6×** |

At the card size (p = 65537, B = 256) the brute-force arm is feasible only at
k = 2; k ≥ 3 needs `p^(k−1) ≈ 4.3×10⁹` candidates at k = 3 and is censored.
The gap grows because the list-decoding search space is `p^(k−1)` while
enumeration is `C(B, k)` — exponential in k against polynomial — so in the
realistic regime `p ≫ B` the route loses by a wider margin the larger k gets.
Per the lead card's discriminator, the lead closes at a cost-model statement
with the scope of `LEAD-ICP-generic-table-decomposition`.

The mechanism the desk check predicted is visible in the agreement profile:
a random codeword's agreement with the zero word is 0–2, at every cell, while
both Guruswami–Sudan radius forms (`sqrt(B·k)` and `sqrt(B·(k−1))`) sit at
8–39; minimum-weight codewords sit at agreement exactly `k`. Decoding the
zero word alone can never reach minimum weight, so a received-word strategy
must supply ~k agreements itself — the enumeration-level cost.

## The construction (verified, not assumed)

For `A = (k−1)·O + R` on a short Weierstrass curve over `F_p`, with factor
base `D` and target `R ∉ D`, `−R ∉ D`, `y(R) ≠ 0`: `dim L(A) = k` (Riemann–
Roch, genus 1); every nonzero `f ∈ L(A)` has at most `k` zeros on `E`. The
basis used is `L((k−1)O) ∪ {(y+y_R)·h/(x−x_R) : h ∈ L((k−2)O)}`, evaluated
at every base point and rank-reduced over `F_p`; the rank is asserted to be
`k` at construction. The correspondence — `f` has `k` distinct simple zeros
`S` on `D` iff `⊕S = R` — is checked in both directions by the unit tests
(planted decomposition → the vanishing system returns the unique function
whose zero set is exactly the planted subset; every arm-L codeword verifies
through the group law). Full derivation in the module docs of
`suite/src/cryptanalysis/ic_framework/elliptic_code_decoding.rs`.

## Pre-registration (frozen before any run)

Cells, seeds, arms, accounting and the three declared deviations are in the
module docs (commit `aaa7f7d62`, before the first measurement run): card-size
cells S1.2–S1.6 at `p = 65537, B = 256`, paired toy cells S2.2–S2.4 at
`p = 509, B = 64`, probe S3.6 at `p = 509, B = 96, k = 6`. Curve family
`y² = x³ + 3x + 7`; factor-base rule `x = 1, 2, …` keeping `(x, ±√(x³+3x+7))`;
targets planted as seeded k-subset sums with the precondition retry rule
(`seed = 20261213 + 7919·k`, `+1` per retry; final seeds and retry counts are
in the records). Deviations, declared up front: arm L at card size runs only
at k = 2 (brute force is `p^(k−1)`); k = 6 at card size is censored for arm E
by the wall budget with the S3.6 probe and extrapolation as substitute
evidence; the Zhang–Liu full text is unreachable from this session (below),
so arm L is the card-permitted brute force and the GS/KV decoder itself is
not implemented.

## Literature access limit — resolved 2026-12-13 (fidelity check done)

`eprint.iacr.org/2018/795` blocked automated access (abstract page reachable; PDF
behind a Cloudflare challenge — 403 for curl and the fetch tool; `ia.cr` same; ACM
DL and Springer subscription-only). The full text was then obtained from the
CC-BY mirror `https://opencryptology.org/2018/795.pdf` (GitHub mirror of ePrint
2018/795; PDF SHA-256
`c4c68b7232bfb0c8c3596ad684d0988e072282f689722e84f6e6aef9206faa63`,
23 pages, text extracted with pymupdf; the desk-report conclusions and `KN-LIT-643`
had been the interim grounding).

**Fidelity check of the implemented procedure against the full text** (the owed
item, now closed):

- **Construction matches.** The paper's elliptic code `C(D, G)` evaluates
  `L(G)` (their pole basis is exactly `{1, x, y, x², xy, …, xⁱyʲ}`, `j ∈ {0,1}`,
  `2i+3j ≤ deg G` — the same monomial basis this module uses), and its AMDS
  criterion ("`C(D,G)` is AMDS iff some k points of `D` have `P_i1+…+P_ik−G`
  principal") is the correspondence implemented here; the lead card's target
  shift `G = (k−1)O + R` is the variant that decomposes `R` instead of `O`.
- **Radius matches.** GS applies at `t = n − √(nk)` (§2.4) — the lead card's
  `sqrt(B·k)` form, computed by arm T as `gs_radius_card_form`.
- **The paper's actual algorithm is a perturbed-word strategy**, not zero-word
  decoding: `FindCodeword` picks a random codeword `c`, a weight-`u` error `e`,
  list-decodes `c′ = c + e` at radius `d′−u`, and takes the minimal-weight
  difference `cᵢ − c` from the list (§3.1). Arm T profiles the zero-word
  agreement bound the desk check used; the perturbed-word variant's cost is
  governed by the paper's own Theorem 3 (via Lemma 2):
  `Pr[success] ≈ µ·C(d,u) / [C(n,u)·(q−1)^u]`.
- **The paper's own analysis makes the route astronomically expensive at these
  parameters.** Expected `FindCodeword` invocations per minimum-weight codeword,
  evaluated from Theorem 3 at the optimal `u ∈ [d−tm, ⌊d/2⌋]` (cell parameters
  from the pre-registration; µ the measured relation counts):

  | cell | n | k | q | µ | tm | Pr (best u) | invocations/codeword |
  |------|--:|--:|--:|--:|--:|--:|--:|
  | S1.2 | 256 | 2 | 65537 | 2 | 234 | 8.0×10⁻⁹⁷ (u=20) | ~1.3×10⁹⁶ |
  | S2.2 | 64 | 2 | 509 | 2 | 53 | 7.2×10⁻⁵⁵ (u=20) | ~1.4×10⁵⁴ |
  | S2.3 | 64 | 3 | 509 | 74 | 51 | 1.8×10⁻⁵³ (u=20) | ~5.6×10⁵² |
  | S2.4 | 64 | 4 | 509 | 1235 | 48 | 1.8×10⁻³⁰ (u≈20) | ~5.6×10²⁹ |

  Each invocation costs `O(λ⁶n³)` (§3.1; Beelen–Brander improve it to
  `O(λ⁵n² log²(λn) log log(λn))`). Even one relation at S2.4 would cost
  `~10³⁵` field operations against enumeration's measured `12,647`
  mul-equivalents per relation. The `(q−1)^u` denominator is the agreement bound
  in another guise: for `p ≫ B` the perturbed word almost never lands near a
  minimum-weight codeword.
- **The paper agrees with the verdict itself.** §3.2: elliptic codes "seem
  impossible" to list-decode up to the Singleton radius, "otherwise P = NP"
  (minimum distance of elliptic codes is NP-hard under RP-reduction); the
  authors' 2019 talk: "not efficient currently, and it is even not of
  square-root time"; their own instantiation is a Magma example on a `[20, 4]`
  code over `F₁₂₇` — toy scale.

So the measured negative is not an artifact of the brute-force arm: the
polynomial-time GS-based procedure the paper actually proposes is ~10²⁹–10⁹⁶
invocations away from feasible at these parameters, by the paper's own
Theorem 3. The lead closes at cost-model scope, as the card directs.

## Hardware, revisions, commands

- Host: AMD Ryzen Threadripper PRO 9975WX (32 cores reported by the model
  string; the run was confined by the `experiments-compute` slice, CPUs
  4–31,36–63, 56 GB cap) via the `exp compute` wrapper. Kernel
  `Linux 7.0.0-48-generic`. rustc/cargo 1.100.1.
- Revision: module + tests + driver at `aaa7f7d62ce8049058043c56a80f61a028b06cff`
  (worktree `~/work/wt-elliptic-code-decoding-20261213`, branch
  `research/elliptic-code-list-decoding-20261213`).
- Commands:
  - fast cells: `cd suite && cargo run --release --example elliptic_code_decoding_measure`
  - heavy cell: `… -- --cells S1.5`
  - summary: `python3 research/elliptic_code_decoding_20261213/summarize.py`
- Raw record: `research/elliptic_code_decoding_20261213/measurements.json`
  (129 MB; embeds every verified relation; SHA-256
  `9a40036f96ac896f27699595ff17bc38e32adff15133b80e8c729dfdab49a800`).
  It exceeds the 1 MiB Git policy and S3 push is deferred: this host's AWS
  credentials are invalid (`InvalidClientTokenId` on the `isogeny` profile,
  `NoCredentials` without a profile), the same blocker the December wall-time
  tasks recorded. The committed `measurements-summary.json` carries per-cell
  relation counts and SHA-256 digests of both arms' sorted relation lists,
  the full record's SHA-256, and every seed; the relation lists are
  reproducible from seeds + code (determinism is a unit test).

## Measurements

Full per-cell detail (work counts, walls, agreement histograms, digests):
`measurements-summary.json`. Wall times of the enumerate arm: S1.3 0.3 s,
S1.4 18.1 s, S3.6 70.4 s; arm-L walls: S2.4 135 s (the rest sub-second).
Yield cross-check against the `C(B,k)/#E` heuristic: S1.3 predicted 42.0 vs
40 measured; S1.4 2654 vs 2871; S1.5 133,754 vs 133,927; S2.3 83.2 vs 74;
S2.4 1268 vs 1235; S3.6 1,850,396 vs 1,847,631 (0.15 % off). Planted targets
add ≥ 1 relation by construction; yields above are natural-supply evidence
with that caveat. The enumeration arm's per-relation cost is
`≈ #E · (5 + 2·bitlen(p−2))` mul-equivalents and nearly k-independent
(2.29×10⁶ at S1.4, 2.48×10⁶ at S1.5), because relations scale with
`C(B,k)` — the cost-model statement the card routes negatives to.

Agreement profiles (4096 seeded random codewords per cell): card-size cells
max agreement 1 (B/#E = 256/65864 ≈ 0.004, so agreement 2 is expected ≈0.06
times — not seen); toy cells max agreement 2–3 with the `p = 509, B = 64`
cells seeing agreement `k` codewords 16–26 times, consistent with
`(B/#E)^k · 4096`. `bound_violations = 0` everywhere (the theorem-level
`agreement ≤ k` held); GS radii 8–39, always above `k`.

S1.5 (k = 5, card size): 133,927 relations from 8,987,138,112 group
additions in 904.9 s (measured throughput 9.93×10⁶ adds/s); 3.33×10¹¹
mul-equivalents, 2.48×10⁶ per relation. Yield cross-check: the
`C(B,k)/#E` heuristic predicts 133,754 — 0.13 % off. Arm L infeasible
(`p⁴ ≈ 1.8×10¹⁰` candidates).

S1.6 (k = 6, card size): arm E censored by the wall budget as pre-registered.
Extrapolation from the measured S1.5 (leaf counts grow by 251/6 ≈ 41.8× from
k = 5 to 6): ≈ 3.75×10¹¹ additions ≈ 10.5 h at the measured throughput. The
S3.6 probe substitutes the feasible k = 6 evidence: 1,847,631 relations from
9.92×10⁸ additions in 70.4 s at p = 509, B = 96, with the same 0.15 %
yield-heuristic agreement.

## Controls

- 7/7 module tests pass (release): dimension `k`; planted correspondence both
  directions; arm L == arm E set equality on three toy cells with non-empty
  output and non-zero rejections; agreement bound `≤ k` with the GS radius
  above `k`; a mechanism check that can fail (perturbed target flips the
  relation set); named refusals for every degenerate input; reproducibility
  (same seed → same record, wall time excepted).
- Set equality held in every paired cell (direct comparison in the driver;
  digests equal in the committed summary).
- Arm L's `unverified` counter is 0 in every cell: every minimum-weight
  codeword it found verified through the group law.
- Clippy: the module is clean under `-D warnings` (clippy 1.100); pre-existing
  errors on `origin/main` in untouched files (`characteristic_search.rs`,
  `cli/tools/ic/mod.rs`, `bsgs_fast.rs`, `ecc2k130_campaign.rs`) are reported
  here, not fixed in this branch.

## Interpretation and limits

- The verdict is about the *brute-force exact* route and the *radius
  mechanism*, not a refutation of every conceivable GS/KV implementation:
  the polynomial-time decoder was not implemented (full text unreachable).
  What is measured is that (a) the exact search space is `p^(k−1)` and loses
  to `C(B, k)` badly and increasingly with k, and (b) no received word can
  reach minimum weight without ~k supplied agreements, which is the
  enumeration-level cost the desk check predicted. A GS-based implementation
  would still have to pay (b) plus its poly(B) decode per guess set.
- Toy sizes only: the card's `p ≈ 2^16` is covered at k = 2 (arm L) and
  k = 2..5 (arm E); no size ladder to rho was run because the verdict is
  negative at the first feasible comparison (the card routes negatives to
  cost-model closure, not to a rho comparison).
- The planted target biases yields upward by construction; the yield
  cross-check above uses the measured counts with that caveat.
- Costs are counted-op and wall-time on one host under the compute slice;
  no isolation tier is claimed (this is an algorithmic cost comparison, not
  a benchmark timing claim).

## Next action

Per the card: close the lead at cost-model scope with
`LEAD-ICP-generic-table-decomposition`. The full-text fidelity check is done
(above); the one remaining owed follow-up is the atlas-row disposition update
in `crypto-autoresearcher`, blocked on the vault key (unavailable on this
host). Then move to the next lead.
