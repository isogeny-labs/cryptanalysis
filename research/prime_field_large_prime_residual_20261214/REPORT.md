# REPORT — large-prime residual relations for prime-field index calculus (lead L9)

Study `prime_field_large_prime_residual_20261214`. Branch
`research/prime-large-prime-residual-20261214`, PR
isogeny-labs/cryptanalysis#2828, Conductor task `T-737`. Measured
2026-12-14 on one thread of an AMD Ryzen Threadripper PRO 9975WX
(`host.json`), CPU 16, Linux 7.0.0-48-generic, under 4 GB resident.

**Standing.** Every number below is an unverified assertion and carries the
literal tag `[pcc:unverified]`. **No `PCC-*` id is minted by this work**: the
commit carries no coordinate-input evaluator `f(E, G, x(Q), y(Q))`, so under
the repository's Coordinate-Input Gate it earns zero claims. Public synthetic
toy instances only. No sub-rho, end-to-end, ECDLP-breakthrough or NIST-size
claim is made or implied.

## Decision

**negative-for-this-protocol**, with the two-large-prime arms additionally
**obstructed (linear-algebra fill eats the gain)**.

The lead's close condition is "every LP arm `< 1.2x` FULL in rank gained per
charged op INCLUDING its LA cost". Measured ratios are **0.001x to 0.104x**
across every arm, every rung and both large-prime windows — the close condition
is met by a wide margin, and the advance condition (`>= 1.5x`) is nowhere near
[pcc:unverified].

The lead's premise is nonetheless confirmed: treating a residual as a large
prime really does convert refusals into rows. `1lp-m3` harvested **21x, 19x and
21x** as many verified rows as `full-m3` at the 16-, 18- and 20-bit rungs, and
**107x** as many at `L = 100` on the 16-bit rung [pcc:unverified]. What those
rows do not do is convert into independent rank per charged operation. The
dissociation between *yield* and *rank* is the result.

## Question

A failed decomposition test leaves a residual `R - P_1 - ... - P_{m-1}`.
Treating that residual as one large prime converts a refusal into a partial
relation. Does the residual buy independent rank per charged operation once
cycle finding and the final linear algebra are charged?

## Protocol and its provenance

The governing document is [`AMENDMENT-20261214.md`](AMENDMENT-20261214.md). In
short: the session that froze [`PROTOCOL.md`](PROTOCOL.md) never received the
lead's own frozen protocol — the brief was truncated in the handoff — and
reconstructed one from the draft PR's title. The resumption handoff of
2026-12-14T16:04Z supplied the real brief, whose protocol is authoritative and
is both more specific and more demanding than the reconstruction. The amendment
tabulates every divergence, resolves two ambiguities in the lead text by
running **both** readings rather than choosing one silently, and states openly
that it is not outcome-free. The earlier panel is retained as a supplementary
sweep, status "not completed, stopped on a resource limit"; **no cell of it is
reported as a result**.

## Instances

Ordinary non-special prime-order `y^2 = x^3 + 3x + b` over `F_p`, the smallest
`b >= 1` with prime `#E(F_p) = r != p`. `j != 0, 1728` holds automatically for
every `b >= 1` in this family. The order is counted **exactly**, by summing the
quadratic character of `x^3 + 3x + b` over the whole field against a
precomputed residue bitset; no order-counting heuristic enters an instance. The
generator is the point at the smallest lifting abscissa. The target scalar `d`
comes from the frozen `targets` stream of `SEEDS.json` and stays in evaluator
custody: the solver path reads only `(E, G, Q)`.

| instance | p | a | b | r | G | Q | j | B_x = round((r/2)^(1/3)) |
|---|---|---|---|---|---|---|---|---|
| `p16` | 65537 | 3 | 73 | 65983 | (1, 8894) | (41140, 57308) | 23252 | 32 |
| `p18` | 262147 | 3 | 16 | 262027 | (0, 4) | (230488, 36253) | 185546 | 51 |
| `p20` | 1048583 | 3 | 6 | 1047667 | (0, 405977) | (220834, 419255) | 419606 | 81 |

`p = 1048583` at the 20-bit rung: the lead names "1047297 or the nearest prime
giving a prime-order curve near `2^20`", and 1047297 is not prime
(`3 * 349099`), so the rule used is the lead's fallback — the smallest prime
`p >= 2^20` admitting a prime-order curve of the family.

Factor base: the abscissae below `B_x` that lift, one unknown each (the sign is
folded, `log(-P) = -log P`). Large-prime set: the abscissae in
`[B_x, L * B_x)` that lift, `L in {20, 100}`.

| instance | `B_x` | base columns | signed base points (`fb`) | lp columns at `L=20` | at `L=100` | base pair entries | lp pair entries at `L=20` |
|---|---|---|---|---|---|---|---|
| `p16` | 32 | 16 | 32 | 311 | 1590 | 256 | 96721 |
| `p18` | 51 | 26 | 52 | 465 | 2546 | 676 | 216225 |
| `p20` | 81 | 40 | 80 | 776 | 3950 | 1600 | 602176 |

The large-prime **pair** table is built only at `L = 20`, as the lead's own
bound directs ("bounded: build lazily or cap `L = 20`"), so the two-large-prime
arms run only there.

## Arms

| arm | row | how it is found | probes per target |
|---|---|---|---|
| `full-m3` | weight 3, all base | for every signed base point, probe `R -+ P3` against the base pair table | `2 * base_cols` |
| `1lp-m3` | weight 3, one large prime | for every signed base **pair**, test whether `x(R -+ S)` is in the large-prime set | `2 * base_pair_entries` |
| `2lp-m4` | weight 4, two large primes | for every signed base pair, probe `R -+ S` against the large-prime pair table | `2 * base_pair_entries` |
| `2lp-m3` | weight 3, two large primes | a single signed base point against the large-prime pair table | `2 * base_cols` |

`2lp-m4` and `2lp-m3` are the two readings of the lead's text: it names the arm
`2LP-m4` and states its row weight is 4 (which is a base **pair** against the
large-prime pair table), but describes the lookup as "`R - P1` looked up in a
large-prime pair table" (a base **point**, giving weight 3). Both are run.

Every arm performs its complete scan for every target and keeps every hit; no
arm stops at its first acceptable decomposition. The 2000 targets are the same
list for every arm of a cell, and the charged-operation ceiling
(`4 * 10^8`) is the same for every arm of a cell, so a censored cell stays a
comparable cell.

## Charged cost

The lead's unit: **adds + muls + invs**, each counted once, with table lookups
counted separately and never folded in. Every multiplication, inversion,
addition, group operation and lookup in the crate goes through one counted
module, and the counters are read around each phase, so the phases are
exclusive and their sum is the charged total:

`C = C_factor_base_and_tables + C_harvest + C_incremental_rank + C_equal_rank_LA`

- `C_factor_base_and_tables` — enumerating the points (every square root
  charged) and building the pair tables. Each arm is charged **only the tables
  it uses**: charging `full-m3` for a large-prime pair table it never touches
  would inflate the baseline and flatter every large-prime arm.
- `C_harvest` — every probe of every target, hits and misses alike, plus the
  per-row on-curve witness check.
- `C_incremental_rank` — structured elimination with the auxiliary
  (large-prime) columns pivoted out first. Pivoting an auxiliary column *is*
  the subtraction that merges two partials; a cycle in the large-prime graph is
  the case where the reduction annihilates every auxiliary column at once.
- `C_equal_rank_LA` — exact Markowitz-pivoted sparse Gaussian elimination over
  `F_r` of each arm's matrix truncated to the **same** base rank. Pairing the
  arms at equal rank is what makes that comparison a statement about fill.

Affine Weierstrass arithmetic, one inversion per group operation, identically
in every arm and in the rho reference.

## Panel: yield, rank and the equal-rank linear algebra

| instance | L | arm | base cols | targets | hits | kept | base rank | common rank | hits / 1e6 ops | rank / 1e6 ops | ratio to full | stop |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| p16 | 20 | `full-m3` | 16 | 2000 | 460 | 460 | 16 | 8 | 382.183 | 13.2933 | 1.000x | targets-exhausted |
| p16 | 20 | `1lp-m3` | 16 | 2000 | 9640 | 9640 | 16 | 8 | 832.860 | 1.3823 | 0.104x | targets-exhausted |
| p16 | 20 | `2lp-m4` | 16 | 744 | 1116658 | 47616 | 8 | 8 | 2782.761 | 0.0199 | 0.001x | op-ceiling |
| p16 | 20 | `2lp-m3` | 16 | 2000 | 187589 | 128000 | 16 | 8 | 582.739 | 0.0497 | 0.004x | targets-exhausted |
| p16 | 100 | `full-m3` | 16 | 2000 | 460 | 460 | 16 | 16 | 381.949 | 13.2852 | 1.000x | targets-exhausted |
| p16 | 100 | `1lp-m3` | 16 | 2000 | 49348 | 49348 | 16 | 16 | 3895.436 | 1.2630 | 0.095x | targets-exhausted |
| p18 | 20 | `full-m3` | 26 | 2000 | 498 | 498 | 26 | 13 | 292.795 | 15.2865 | 1.000x | targets-exhausted |
| p18 | 20 | `1lp-m3` | 26 | 2000 | 9564 | 9564 | 26 | 13 | 318.322 | 0.8654 | 0.057x | targets-exhausted |
| p18 | 20 | `2lp-m4` | 26 | 45 | 100169 | 2880 | 13 | 13 | 244.444 | 0.0317 | 0.002x | op-ceiling |
| p18 | 20 | `2lp-m3` | 26 | 6 | 497 | 380 | 24 | 13 | 1.144 | 0.0552 | 0.004x | op-ceiling |
| p18 | 100 | `full-m3` | 26 | 2000 | 498 | 498 | 26 | 26 | 292.618 | 15.2772 | 1.000x | targets-exhausted |
| p18 | 100 | `1lp-m3` | 26 | 2000 | 52277 | 52277 | 26 | 26 | 1605.546 | 0.7985 | 0.052x | targets-exhausted |
| p20 | 20 | `full-m3` | 40 | 2000 | 441 | 441 | 40 | 17 | 184.367 | 16.7226 | 1.000x | targets-exhausted |
| p20 | 20 | `1lp-m3` | 40 | 2000 | 9325 | 9325 | 40 | 17 | 118.678 | 0.5091 | 0.030x | targets-exhausted |
| p20 | 20 | `2lp-m4` | 40 | 11 | 40343 | 704 | 17 | 17 | 65.171 | 0.0275 | 0.002x | op-ceiling |
| p20 | 20 | `2lp-m3` | 40 | 9 | 781 | 576 | 29 | 17 | 1.216 | 0.0452 | 0.003x | op-ceiling |
| p20 | 100 | `full-m3` | 40 | 2000 | 441 | 441 | 40 | 40 | 184.265 | 16.7134 | 1.000x | targets-exhausted |
| p20 | 100 | `1lp-m3` | 40 | 2000 | 48336 | 48336 | 40 | 40 | 461.286 | 0.3817 | 0.023x | targets-exhausted |

## Charged cost by phase, and lookups

| instance | L | arm | setup | harvest | incremental rank | equal-rank SGE | total with LA | lookups | gops | fmul | finv | fadd |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| p16 | 20 | `full-m3` | 5666 | 1187071 | 10746 | 130 | 1203613 | 64000 | 111730 | 358224 | 107286 | 737973 |
| p16 | 20 | `1lp-m3` | 63739 | 11466201 | 44129 | 504 | 11574573 | 1023983 | 1099270 | 3368170 | 1085753 | 7120146 |
| p16 | 20 | `2lp-m4` | 1080087 | 6064016 | 394114014 | 18836 | 401276953 | 380922 | 727864 | 199140880 | 668479 | 201448758 |
| p16 | 20 | `2lp-m3` | 1080087 | 3940563 | 316886386 | 2094 | 321909130 | 64000 | 592784 | 159917427 | 460540 | 161529069 |
| p16 | 100 | `full-m3` | 5666 | 1187071 | 10746 | 865 | 1204348 | 64000 | 111730 | 358224 | 107286 | 737973 |
| p16 | 100 | `1lp-m3` | 304857 | 12327190 | 34162 | 1948 | 12668157 | 1023983 | 1218394 | 3840283 | 1165293 | 7660633 |
| p18 | 20 | `full-m3` | 8438 | 1680090 | 12050 | 271 | 1700849 | 104000 | 158287 | 500783 | 153815 | 1045980 |
| p18 | 20 | `1lp-m3` | 32663 | 29176043 | 835508 | 795 | 30045009 | 2703988 | 2785485 | 8790705 | 2772100 | 18481409 |
| p18 | 20 | `2lp-m4` | 2304188 | 775519 | 406637578 | 65063 | 409782348 | 60840 | 294300 | 204224343 | 290847 | 205202095 |
| p18 | 20 | `2lp-m3` | 2304188 | 13064 | 432247892 | 3226 | 434568370 | 312 | 218499 | 216806356 | 218483 | 217540305 |
| p18 | 100 | `full-m3` | 8438 | 1680090 | 12050 | 1302 | 1701880 | 104000 | 158287 | 500783 | 153815 | 1045980 |
| p18 | 100 | `1lp-m3` | 134663 | 30099160 | 2323267 | 3176 | 32560266 | 2703988 | 2913624 | 9888339 | 2857772 | 19810979 |
| p20 | 20 | `full-m3` | 19087 | 2337841 | 34712 | 326 | 2391966 | 160000 | 220938 | 705210 | 216537 | 1469893 |
| p20 | 20 | `1lp-m3` | 60640 | 68049436 | 10462935 | 1019 | 78574030 | 6399990 | 6487590 | 24734063 | 6474552 | 47364396 |
| p20 | 20 | `2lp-m4` | 6385428 | 408312 | 612230504 | 7110 | 619031354 | 35199 | 643681 | 308095546 | 643203 | 310285495 |
| p20 | 20 | `2lp-m3` | 6385428 | 22840 | 635690262 | 4757 | 642103287 | 720 | 606485 | 319712099 | 606466 | 321779965 |
| p20 | 100 | `full-m3` | 19087 | 2337841 | 34712 | 1656 | 2393296 | 160000 | 220938 | 705210 | 216537 | 1469893 |
| p20 | 100 | `1lp-m3` | 235600 | 68891159 | 35654529 | 4093 | 104785381 | 6399990 | 6604623 | 37729091 | 6552844 | 60499353 |

## Large-prime graph, peeling and fill

| instance | L | arm | lp cols | tree edges | cycle edges | components | core rows | core vertices | peeled rows | survival | SGE rows | elim muls | peak nnz | input nnz | fill factor |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| p16 | 20 | `full-m3` | 311 | 0 | 460 | 312 | 0 | 0 | 0 | 0.000 | 20 | 76 | 56 | 56 | 1.000x |
| p16 | 20 | `1lp-m3` | 311 | 311 | 9329 | 1 | 9640 | 311 | 0 | 1.000 | 88 | 384 | 264 | 258 | 1.023x |
| p16 | 20 | `2lp-m4` | 311 | 310 | 47306 | 2 | 47616 | 311 | 0 | 1.000 | 640 | 9958 | 2621 | 2500 | 1.048x |
| p16 | 20 | `2lp-m3` | 311 | 310 | 127690 | 2 | 128000 | 311 | 0 | 1.000 | 230 | 1409 | 742 | 690 | 1.075x |
| p16 | 100 | `full-m3` | 1590 | 0 | 460 | 1591 | 0 | 0 | 0 | 0.000 | 63 | 448 | 181 | 181 | 1.000x |
| p16 | 100 | `1lp-m3` | 1590 | 1590 | 47758 | 1 | 49348 | 1590 | 0 | 1.000 | 275 | 1359 | 827 | 802 | 1.031x |
| p18 | 20 | `full-m3` | 465 | 0 | 498 | 466 | 0 | 0 | 0 | 0.000 | 35 | 154 | 101 | 101 | 1.000x |
| p18 | 20 | `1lp-m3` | 465 | 465 | 9099 | 1 | 9564 | 465 | 0 | 1.000 | 138 | 606 | 417 | 405 | 1.030x |
| p18 | 20 | `2lp-m4` | 465 | 464 | 2416 | 2 | 2880 | 465 | 0 | 1.000 | 1342 | 33384 | 6712 | 5295 | 1.268x |
| p18 | 20 | `2lp-m3` | 465 | 350 | 30 | 116 | 156 | 128 | 224 | 0.411 | 349 | 2177 | 1143 | 1045 | 1.094x |
| p18 | 100 | `full-m3` | 2546 | 0 | 498 | 2547 | 0 | 0 | 0 | 0.000 | 80 | 685 | 230 | 230 | 1.000x |
| p18 | 100 | `1lp-m3` | 2546 | 2546 | 49731 | 1 | 52277 | 2546 | 0 | 1.000 | 445 | 2232 | 1349 | 1313 | 1.027x |
| p20 | 20 | `full-m3` | 776 | 0 | 441 | 777 | 0 | 0 | 0 | 0.000 | 46 | 187 | 132 | 132 | 1.000x |
| p20 | 20 | `1lp-m3` | 776 | 776 | 8549 | 1 | 9325 | 776 | 0 | 1.000 | 175 | 777 | 535 | 521 | 1.027x |
| p20 | 20 | `2lp-m4` | 776 | 623 | 81 | 154 | 370 | 291 | 334 | 0.526 | 574 | 4707 | 2388 | 2272 | 1.051x |
| p20 | 20 | `2lp-m3` | 776 | 546 | 30 | 231 | 196 | 167 | 380 | 0.340 | 533 | 3273 | 1791 | 1598 | 1.121x |
| p20 | 100 | `full-m3` | 3950 | 0 | 441 | 3951 | 0 | 0 | 0 | 0.000 | 119 | 877 | 347 | 347 | 1.000x |
| p20 | 100 | `1lp-m3` | 3950 | 3950 | 44386 | 1 | 48336 | 3950 | 0 | 1.000 | 569 | 2908 | 1764 | 1696 | 1.040x |

## Relation weight distribution

| instance | L | arm | weights (weight: count) |
|---|---|---|---|
| p16 | 20 | `full-m3` | 1: 1, 2: 54, 3: 405 |
| p16 | 20 | `1lp-m3` | 1: 31, 2: 641, 3: 8968 |
| p16 | 20 | `2lp-m4` | 1: 1, 2: 297, 3: 4635, 4: 42683 |
| p16 | 20 | `2lp-m3` | 1: 403, 2: 800, 3: 126797 |
| p16 | 100 | `full-m3` | 1: 1, 2: 54, 3: 405 |
| p16 | 100 | `1lp-m3` | 1: 31, 2: 3107, 3: 46210 |
| p18 | 20 | `full-m3` | 1: 1, 2: 44, 3: 453 |
| p18 | 20 | `1lp-m3` | 1: 17, 2: 402, 3: 9145 |
| p18 | 20 | `2lp-m4` | 2: 10, 3: 159, 4: 2711 |
| p18 | 20 | `2lp-m3` | 1: 1, 2: 2, 3: 377 |
| p18 | 100 | `full-m3` | 1: 1, 2: 44, 3: 453 |
| p18 | 100 | `1lp-m3` | 1: 17, 2: 1975, 3: 50285 |
| p20 | 20 | `full-m3` | 2: 24, 3: 417 |
| p20 | 20 | `1lp-m3` | 1: 8, 2: 273, 3: 9044 |
| p20 | 20 | `2lp-m4` | 3: 27, 4: 677 |
| p20 | 20 | `2lp-m3` | 1: 1, 2: 2, 3: 573 |
| p20 | 100 | `full-m3` | 2: 24, 3: 417 |
| p20 | 100 | `1lp-m3` | 1: 8, 2: 1272, 3: 47056 |

## Matched single-target negation-map Pollard rho

| instance | replicate | steps | group ops | charged ops | stored DPs | escapes | restarts | verified |
|---|---|---|---|---|---|---|---|---|
| p16 | 0 | 535 | 557 | 5869 | 8 | 5 | 0 | true |
| p16 | 1 | 8504 | 8609 | 90130 | 3 | 7 | 2 | true |
| p16 | 2 | 101 | 123 | 1304 | 1 | 1 | 0 | true |
| p18 | 0 | 636 | 659 | 6958 | 8 | 6 | 0 | true |
| p18 | 1 | 490 | 513 | 5435 | 13 | 6 | 0 | true |
| p18 | 2 | 4488 | 4567 | 48590 | 5 | 130 | 1 | true |
| p20 | 0 | 8487 | 8575 | 90725 | 5 | 110 | 1 | true |
| p20 | 1 | 1421 | 1452 | 15371 | 9 | 22 | 0 | true |
| p20 | 2 | 889 | 920 | 9768 | 5 | 17 | 0 | true |

![base rank per charged operation](rank-per-op.svg)

## Reading the panel

**1. The mechanism works: refusals do become rows.** `1lp-m3` found 9640 /
9564 / 9325 verified rows against `full-m3`'s 460 / 498 / 441 at the three
rungs, and 49348 / 52277 / 48336 at `L = 100` [pcc:unverified]. The residual
really is a usable representation.

**2. The rows are not independent where it counts.** The base block has only
`base_cols` unknowns (16, 26, 40), and the *cheap* arm already saturates it:
`full-m3` reached full base rank at every rung, from 441-498 rows. Every extra
row the large-prime arms buy lands in a block that is already spanned. The rank
metric the lead asks for therefore reduces to "which arm reaches full rank most
cheaply", and the answer is the baseline, by 10x to 1000x [pcc:unverified].

**3. The loss is located, and it is the probe count.** A one-large-prime row
needs the residual `R - P_1 - P_2`, so the scan runs over base **pairs**, not
base points: `2 * base_pair_entries` probes per target against the baseline's
`2 * base_cols`. That is one whole power of the base size. Measured harvest
cost at `p20`, `L = 20`: 68,049,436 charged ops against 2,337,841, a factor of
29.1 [pcc:unverified]. Per *relation found* the large-prime arm starts ahead
and ends behind — 1201 against 2617 charged ops per row at `p16`, but 8426
against 5424 at `p20` [pcc:unverified] — so the crossover is already inside the
three-rung ladder.

**4. For two large primes the auxiliary elimination swallows everything.** The
`2lp-m4` and `2lp-m3` arms spend 98-99% of their charged total inside the
incremental elimination of the auxiliary block: 394,114,014 of 401,276,953 at
`p16`, 406,637,578 of 409,782,348 at `p18`, 612,230,504 of 619,031,354 at `p20`
[pcc:unverified]. Both arms hit the charged-operation ceiling after 744, 45 and
11 targets of 2000 at `L = 20`, and are reported censored. That is the lead's
"obstructed (LA fill eats the gain)" outcome, with the phase named.

**5. The equal-rank matrices tell the same story more mildly.** At the common
rank the fill factor (peak nonzeros over input nonzeros) is 1.000x for
`full-m3`, 1.023x-1.040x for `1lp-m3`, 1.048x-1.268x for `2lp-m4` and
1.075x-1.121x for `2lp-m3`, and the elimination multiplications rise from 76-877
for the baseline to 2177-33384 for the two-large-prime arms
[pcc:unverified]. The equal-rank matrices are small, so this is the *mild*
measure of the fill; the severe one is item 4, where the elimination runs on
the whole harvest.

**6. Peeling separates the two graphs sharply.** A one-large-prime row is an
edge `ROOT -- Q` of the large-prime graph, so the 1LP graph is a star: every
large prime is adjacent to the virtual root, nothing ever has degree one for
long, and 2-core survival is **1.000** in every `1lp-m3` cell, with the graph
ending in a single component. The two-large-prime graph joins two large primes,
and there sparsity bites: at `p18`/`p20`, `L = 20`, it ended in 116 and 154-231
components and peeling removed 34%-53% of the rows [pcc:unverified].

## Pre-registered predictions, scored

| prediction | stated | measured | verdict |
|---|---|---|---|
| **P1** | 1LP yield per charged op in `[1.0, 1.3]x` FULL at `L = 20` | 2.18x (`p16`), 1.09x (`p18`), 0.64x (`p20`) in hits per charged op; 0.104x / 0.057x / 0.030x in **rank** per charged op [pcc:unverified] | in the band only at `p18`; above it at `p16`, below it at `p20`. Decisively refuted in rank. |
| **P2** | 2LP at `L = 20` `>= 1.2x` FULL in rank per op, with `>= 1.3x` the SGE fill | rank 0.001x-0.002x; equal-rank fill 1.048x-1.268x against the baseline's 1.000x [pcc:unverified] | both halves refuted. The fill direction is right, its magnitude at equal rank is below the predicted `1.3x`, and the real fill cost appears instead in the incremental elimination (item 4). |
| **P3** | at `L = 100` the LP graph is too sparse to connect within the op budget | the 1LP graph connected completely at every rung (1 component, 1590 / 2546 / 3950 forest edges, 44386-47758 cycle-closing edges) and `1lp-m3` reached full base rank [pcc:unverified] | **refuted, with a mechanism**: a 1LP row is an edge to the virtual root, so the 1LP graph is a star and sparsity cannot disconnect it. The prediction is right about the *two*-large-prime graph, which did fail to connect at `p18`/`p20` even at `L = 20`. |

P3's refutation is the most informative outcome here: the sparsity worry that
motivates capping `L` applies to the double-large-prime graph only, and the
single-large-prime graph is immune to it by construction.

## Independent checks

| check | result |
|---|---|
| per-row on-curve witness check (every kept row) | **0 failures** across every arm and cell |
| witness check of a deterministic 1-in-101 sample of *discarded* hits | **12520 / 12520 verified** — the uncapped hit counts are not taken on trust |
| inconsistent rows in the incremental elimination | **0** |
| inconsistent rows in the equal-rank Markowitz elimination | **0** |
| matched Pollard rho recovered the custody scalar | **9 / 9 runs verified**, every one equal to the frozen `d` |
| A/A: `full-m3` rerun in the `L = 100` cell of each rung | identical harvest: 460 / 498 / 441 hits, identical charged harvest cost, in both cells of every rung |
| planted decompositions (unit test) | every planted 3-sum and 4-sum of window points is harvested and verifies |
| Markowitz rank against dense Gaussian elimination (unit test) | equal on 24 random sparse matrices |
| forest/edge-count identity on the executable union-find (unit test) | `treeEdges = n - components` held through merges, cycles and re-joins |
| permutation null of the superseded panel's harness | solved **0 / 34** factor-base logarithms and recovered no target, against 34/34 sound |
| release unit tests | **53 passed, 0 failed**; `cargo clippy --release --all-targets -- -D warnings` clean |

## Distance to matched Pollard rho

Reported on every row as the distance remaining, never as a pass/fail gate. The
reference is a single-target negation-map walk on the **same** point, in the
same binary, the same counters and the same affine arithmetic; its charged
interval starts at the first target-dependent walk step and ends when the
scalar is recovered and independently checked against the curve
[pcc:unverified].

| instance | rho charged ops (mean of 3) | `full-m3` charged ops with LA | gap |
|---|---|---|---|
| `p16` | 32,434 | 1,203,613 | 37.1x above rho |
| `p18` | 20,328 | 1,700,849 | 83.7x above rho |
| `p20` | 38,621 | 2,391,966 | 61.9x above rho |

[pcc:unverified]. At these toy sizes index calculus is one to two orders of
magnitude above matched rho before any large-prime machinery is added; the
large-prime arms are a further 10x to 1000x above that.

## Lean proofs

`lean/` builds with `lake build` on `leanprover/lean4:v4.35.0`, Lean core only,
no Mathlib, no `lake require`. **0 sorry, 0 admit, 0 native_decide, 0
warnings**; axioms audited into `lean/lean-receipt.json` and limited to
`propext`, `Classical.choice` and `Quot.sound`.

`LpResidual.lean` carries the lead's two named Lean deliverables:

- `spanning_forest_edge_count` and `spanning_forest_edge_count_add` — the
  forest/edge-count identity, `treeEdges + components = vertices`, hence
  `treeEdges = n - c`; `cycle_edges_are_the_surplus` — every edge beyond the
  forest closes a cycle; `connected_uses_n_minus_one` — a graph that ends
  connected used `n - 1` forest edges.
- `oneLp_row_weight_eq_three` and `twoLp_row_weight_eq_four` — the row weights
  of the arms, with `oneLp_lighter_than_twoLp` stating the one-nonzero
  difference, and `lp_degenerate_legs_cancel` exhibiting why the distinctness
  hypothesis is necessary.

`LargePrimeResidual.lean` carries the elimination identities the pipeline rests
on: `dot_wrows` (`(w^T M) . l = w . (M l)`, which is what turns "the weights
kill every auxiliary *column*" into "the unknown large-prime logarithms drop
out"), `single_large_prime_elimination`, `large_prime_cycle_elimination`,
`elimination_independent_of_aux_logs` and `merged_row_support_subset`.

**Recorded gaps** (also in the receipt):

1. The row-weight theorems assume the legs land on pairwise distinct columns
   with nonzero coefficients. They do not prove that a harvested row's legs
   *are* distinct — and the measured weight histogram shows they often are not:
   `1lp-m3` at `p16` produced 31 rows of weight 1 and 641 of weight 2 beside
   8968 of weight 3 [pcc:unverified]. `lp_degenerate_legs_cancel` is exactly
   that case, and the harvester adds up repeated columns before any weight is
   measured.
2. The forest identity is proved as an invariant of the incremental union-find
   process the harvester runs, not over an abstract finite simple graph: Lean
   core carries no `SimpleGraph` and a Mathlib dependency is outside this
   crate's zero-dependency constraint. The invariant is the form the
   implementation relies on, and it is cross-checked against the executable
   structure by `unionfind::tests::forest_edge_count_identity_holds`.
3. No execution-proof backend exists in this repository, so nothing here is
   execution verified.

## Limits on the claim

- Toy sizes only: 16, 18 and 20 bits. Nothing here extrapolates to any
  cryptographic size, and no such extrapolation is offered.
- The decomposition oracle is an exact meet-in-the-middle index, not a Gröbner
  solve. `msolve` is deliberately not used, because no polynomial system is
  set up anywhere in this pipeline. The probe-count scaling that drives the result
  (`base_pairs` against `base_cols`) is a property of this oracle, and the
  `lookups` column is reported separately so a reader can substitute another
  oracle's scaling without rerunning anything.
- The incremental-rank solver is structured Gaussian elimination with the
  auxiliary columns first, not the block Wiedemann a production pipeline would
  run on a filtered core, so the **absolute** linear-algebra share in item 4 is
  an upper bound against a sparse iterative solver. Every arm pays the identical
  solver, so the arm-to-arm ratios are unaffected by that choice.
- Hits per target are counted uncapped but only the first 64 per target are
  kept, witness-checked and fed to the rank; 64 exceeds `base_cols` at every
  rung, so the cap cannot lower any arm's reachable rank. A deterministic 1-in-101
  sample of the discarded hits is witness-checked (12520/12520).
- The charged-operation ceiling is tested between targets, so one target's
  insertion can overshoot it; the `2lp` cells at `p20` show totals of 619M and
  642M against a 400M ceiling. The overshoot is reported, not trimmed.
- The base-point enumeration, the pair tables and the rho reference all live in
  one binary and one thread; this is an operation-count study, not a wall-time
  study, and no wall time is reported as a result.

## Sources checked

Queried through the shared `research-kb` MCP server before the mechanism was
designed; `source_id` and `repo:path` recorded as the contract requires. No
result is not evidence of absence.

| source_id | repo:path | what it gave |
|---|---|---|
| `source:928a7968d9568f3db68f9b272c48add7` | `crypto-autoresearcher:ledger/proposals/IDEA-20260926-1db0e8.yaml` | prices every `j`-large-prime composition on a **binary subspace** base and closes the column there, naming as the one reopening condition an oracle whose cost is flat in the large block. The present measurement is the prime-field analogue with the linear algebra charged, which that record does not charge; its mechanism ("a large leg must be *found*; there is no smoothness test") is exactly item 3 above. |
| `source:0eea7626656a5e1690bced8f3122ea24` | `crypto-autoresearcher:ledger/proposals/IDEA-20260922-c2bbe6.yaml` | the single-large-prime free-leg accumulator, and its overlap review recording that large-prime variations and structured Gaussian elimination are "standard in factoring index calculus and nearly absent from this corpus's elliptic lane". |
| `source:7c4d1eb142fa77b4461c35fb27cab63a` | `crypto-autoresearcher:ledger/proposals/IDEA-20260906-f9f8c8.yaml` | fill-budgeted elimination of large-prime relation components: the bounded-fill elimination forest on auxiliary columns, the object this study charges. |
| `source:0142b6dd41186ed08b4866bcba22be74` | `crypto:research/notes/ecc2k130/ic_next_leads_20261012/REPORT.md` | lead 4, "one- or two-large-prime partial-relation graph", and the gate it proposes. |
| `source:4548c0e85d47f9299ddc900c047c266d` | `crypto:docs/ic/ECDLP_RESEARCH_TECHNIQUES.md` | `crypto:src/cryptanalysis/large_prime_filter.rs`, the sibling implementation of single/double/multi-large-prime filtering with fill-bounded Markowitz pivots on the hypergraph two-core. |
| `source:08f3e36526264f46e4eca5d5381c7e31` | `crypto:docs/ic/FRAMEWORK.md` | the `structured-gauss` stage contract and its "one `row_op` per nonzero multiply-subtract" charge, which this crate's `markowitz.rs` follows. |
| `source:0ca30be41f2ed138eaf69f79bcd89c36` | `crypto-autoresearcher:knowledge/techniques/KN-TECH-008.md` | block Wiedemann never densifies and is the baseline any cheaper-LA proposal must beat — the basis of the third limit above. |
| `source:15af241a74ebb465f8cedacbcba3c025` | `crypto-autoresearcher:ledger/proposals/IDEA-20260807-291968.yaml` | that the prime-field relation matrix has never been measured as an object, although the corpus's own finding says the linear algebra dominates. |
| `source:a93605e632ebb52178a94e8a9fa173cc` | `crypto:docs/ecdlp-hardness-corpus/ATTACK_GRAPH.md` | frontier row 25, `HEUR-SP-DOUBLE-LARGE-PRIME`. |
| `source:8ff05bcd23839f359eab3eb61042d37a` | `crypto-autoresearcher:knowledge/SOURCES.md` | `KN-LIT-164` / `KN-LIT-92caf4`, Gaudry-Thomé-Thériault-Diem, the double-large-prime variation for small-genus hyperelliptic index calculus. |

Named native baseline, cited not re-run:
`suite/src/cryptanalysis/prime_orbit_index_calculus.rs` implements a
single-large-prime variation on prime-field curves at `m = 2` over
automorphism orbits. It is a different arity and a different base
construction, so a number from it would not be a paired comparison.

Adjacent, not duplicate: `isogeny-labs/crypto#8125`
(`research/prime-ic-novel-leads-20261213`, Conductor `T-13997`) covers
Riemann-Roch rational-graph bases via Miller-divisor trees, the `m = 2` all-4
bijection, the same-sign `m = 3` parabola quotient-Horner, the `S_7` 3|3 bond
rank and the Miller-cocycle closure. None of its leads is re-implemented here.

## Inputs and hashes

Seed root `08a9308ec2f9d94efec90f2f19023546a6925907323418a2f6a8e448dc31d620`,
splitmix64 v1, every child stream `SHA256("<stream>" || root || "|" || cell ||
"|" || replicate)`. Instances are a deterministic function of the bit size
alone and take no seed; the target list and the rho walk seeds come from the
frozen streams.

| `SEEDS.json` | `74f2f5ed1bf56cac...` |
| `PROTOCOL.md` | `45fe333d561b52da...` |
| `AMENDMENT-20261214.md` | `2f3eef7e8eff8c7c...` |
| `native/lp-residual/Cargo.toml` | `28cb1737fd44955a...` |
| `native/lp-residual/src/curve.rs` | `6d28880c285bf7e7...` |
| `native/lp-residual/src/field.rs` | `f0c5ec65086b84b0...` |
| `native/lp-residual/src/fixtures.rs` | `f56c354828e4e49f...` |
| `native/lp-residual/src/ic.rs` | `11652a5fa9a7a81e...` |
| `native/lp-residual/src/l9.rs` | `bf1b6286e4e96951...` |
| `native/lp-residual/src/l9run.rs` | `cbbd6e4192839fd1...` |
| `native/lp-residual/src/la.rs` | `0c6cd56f8cf7c3a6...` |
| `native/lp-residual/src/main.rs` | `08f335e0b48f5a61...` |
| `native/lp-residual/src/markowitz.rs` | `c017e2500241dadc...` |
| `native/lp-residual/src/prng.rs` | `6734f7a7639b1b70...` |
| `native/lp-residual/src/rho.rs` | `6516bb4f97283e04...` |
| `native/lp-residual/src/sha256.rs` | `71576aaf9921be7f...` |
| `native/lp-residual/src/svg.rs` | `7c51aef090682450...` |
| `native/lp-residual/src/unionfind.rs` | `263611ae2b028d81...` |
| `lean/LargePrimeResidual.lean` | `c2897f379d716364...` |
| `lean/LpResidual.lean` | `2f1b27e65c010dad...` |
| `cells.csv` | `caef82b18be35603...` |
| `weights.csv` | `eae75b531a4639bd...` |
| `results-summary.json` | `652cfb12287213a6...` |
| `rank-per-op.svg` | `e0c5ed5b108ba8e6...` |

**Raw bytes.** `isogeny-labs/artifacts`, study
`20261214-prime-field-large-prime-residual` (PR #3, merged
`812c6032f56d3f75cbd06638cb3560da7a418769`), holds the per-cell run log — the
only artifact not committed here — beside a content-addressed copy of every
receipt. S3 is not relied on (owner, 2026-12-14). Hydrate one object by its
manifest sha256 with `cp store/sha256/<aa>/<hex> <destination>`, or verify the
whole store with `python3 tools/check.py` in that clone. No
`tools/artifacts/artifacts.py push` pointer is written in this repository
because no receipt here exceeds the size policy: the largest is
`results-summary.json` at 16 KiB, against a 1 MiB limit for non-code files and
64 KiB for data-suffixed ones, and the report reads each of them directly.

Reproduce (deterministic; `cells.csv` comes back byte for byte):

```sh
cd native/lp-residual && cargo test --release \
  && cargo clippy --release --all-targets -- -D warnings
taskset -c 16 ./target/release/lp-residual selftest
cd ../.. && taskset -c 16 ./native/lp-residual/target/release/lp-residual l9 \
  --root 08a9308ec2f9d94efec90f2f19023546a6925907323418a2f6a8e448dc31d620 \
  --seeds SEEDS.json --out .
cd lean && lake build
```

## Status of the superseded panel

[`PROTOCOL.md`](PROTOCOL.md)'s own panel (`lp-residual run ...`) was started
twice and completed neither time. The first attempt aborted at its `m=3 p20`
rung on a Pollard rho reference failure; the second was stopped by hand after
one cell spent 2.5 CPU minutes without finishing, and the session then hit a
runtime usage limit. **No `cells.csv` was ever written and no cell of it is
reported.** Its status is "not completed, stopped on a resource limit".

Three harness defects were found and fixed while it ran, and all three are
worth recording because each produced a *silently* wrong or useless result
rather than an error [pcc:unverified]:

1. **The fruitless-cycle escape was not canonical in the cycle.** The
   negation-map walk folds `P` with `-P`, which creates short cycles. Escaping
   by doubling wherever the repeat happened to be noticed means two walks
   entering the same cycle leave it at different points, which destroys the
   collision the whole method depends on. The escape now rewinds to the cycle
   member of smallest abscissa before doubling.
2. **A canonical escape is still not enough.** The escaped walk is again a
   deterministic map and closes into short orbits of its own that may contain
   no distinguished point, after which it runs forever storing nothing — 5
   million steps, 365 distinct classes, 2 stored points. The reference now
   keeps the distinguished-point table across walk *segments* and restarts a
   segment that has stalled, which is the standard van Oorschot-Wiener
   structure; a collision between any two segments still recovers the scalar.
3. **The provenance replay was a tautology.** Every source relation is already
   witness-checked against the curve, so *any* integer combination of them is a
   group identity whatever the columns say — the check could not fail, and a run with every
   large-prime column relabelled still passed it 11/11. It is kept as a
   bookkeeping check on the provenance arithmetic, and the permutation null was
   moved onto a check with real power: every solved factor-base logarithm
   against the curve, `[x_j] G == P_j`. Under that check the null pins 0 of 34
   base logarithms correctly and recovers no target, against 34 of 34 for the
   sound arm [pcc:unverified].

## What is still open, and the next experiment

The base block at these rungs is small enough that the full-relation arm
saturates it from a few hundred rows, which is why the surplus the large-prime
arms buy has nowhere to go. The discriminating follow-up is the regime where
the baseline **starves**: shrink the base width below the lead's
`B_x = round((r/2)^(1/3))`, so that full relations become rare, and ask whether
partial relations then buy rank the baseline cannot reach at any budget. Under
this protocol `B_x` is chosen so that `B_x^3 ~ r/2` and full relations are
plentiful by construction, so the question cannot be asked here. That is the
next protocol to write; it is not run here.

Two smaller threads: the two-large-prime graph's failure to connect at `p18`
and `p20` even at `L = 20` is a measurement about the graph, not about the
budget, and deserves its own sweep over `L` with the elimination switched off;
and the incremental elimination that consumes 98-99% of the two-large-prime
arms' budget should be rerun against block Wiedemann on the peeled 2-core
before the "obstructed" verdict is taken as final for the mechanism rather
than for this solver.
