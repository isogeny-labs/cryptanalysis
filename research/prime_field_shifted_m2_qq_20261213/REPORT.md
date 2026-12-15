# REPORT — shifted-m2 quadratic-quotient Horner for split-graph m=3 all-8 (PR #2755 follow-up)

Study `PRIME-FIELD-SHIFTED-M2-QQ-20261213`. Toy sizes only (`p <= 4099`, `d <= 6`). Every number below is an
unverified assertion, tagged `[pcc:unverified]`; no `PCC-*` claim is minted (no coordinate-input evaluator over all
nonzero scalars was built). Related work, not re-implemented: `isogeny-labs/crypto#8125` (rational-graph Riemann–Roch
bases, same-sign `m=3` `same2`).

## Abstract

Pigeonhole on the three signs turns each of the six mixed-sign `m=3` branches into a same-sign `m=2` relation on a
target shifted by one factor-base point; a Horner reduction of `h(x)` modulo the residual quadratic of the secant
through `-Q` plus a univariate pseudo-GCD solves it with no bivariate resultant. Measured, the method reproduces the
exhaustive ground-truth relation set with 0 mismatches on every target of every cell [pcc:unverified] and costs
2,406 / 2,361 / 6,208 / 13,329 charged field ops per target at the four cells matched to PR #2755, i.e. 21.6x / 22.2x /
95.2x / 257.5x below PR #2755's reported PRS cost [pcc:unverified]. **This is an algebraic-component win over PR #2755's
arm, not an index-calculus speedup:** a generic MITM pair-table query on the same base costs ~200 ops per target at
`d=5` against ~12,300 for shifted-m2 (about 62x cheaper, table charged separately) [pcc:unverified], and the end-to-end
hybrid is still 37x / 101x the matched rho in field ops [pcc:unverified]. Pre-registered P3 trial-drift condition
FAILED (+38.7% and +29.4% vs PR #2755's mean trials, band +/-25%) [pcc:unverified]. **Decision: inconclusive**
(P1, P2, ops half of P3 hold; trial-drift falsifier fired; P4 shows MITM cheaper, as expected).

## Inputs and hashes

SHA-256: `SEEDS.json` `8eb96bb0…ec8`, `PROTOCOL.md` `b021a0ea…948`, module `prime_shifted_m2_qq.rs` `dad77d27…ec`
(`dad77d274c0314219060408e9dd16aff8798fcbb0b7a4083eb4aa095fe31874a`), driver `main.rs`
`5fe036bc296343e5fc837754893f1c350f84ed99a0ae39e58b72b59a9831263d`, `results-summary.json` `09b11658…422`,
`e2e.jsonl` `99a29194…2c`. Curves are pinned in `SEEDS.json` (PR #2755 track-4 curves for `p=131/1009/4099`,
deterministic `find_curve` for `149/137/157`); checked by unit test (brute-force group order, `r*G = O`, prime `r`).
Split graphs are **fresh fixtures, not PR #2755's** (its committed receipts do not contain `h(x)`/abscissae).
Two pre-outcome SEEDS amendments (walk stream, p=131 replicate seeds) were committed before the run.
Run: `taskset -c 11 native/shifted-m2-qq/target/release/shifted-m2-qq all .` (0.08 s wall, 1 thread).

## Component results (P1, P2) — per-target charged ops = adds + muls + invs, one binary

| cell | targets | relations | mismatches | shifted-m2 ops/tgt | mul-eq/tgt | PR #2755 ops/tgt | ratio |
|---|---|---|---|---|---|---|---|
| fresh-p131-d3 (exhaustive) | 138 | 160 | 0 | 2,406.2 | 1,331.0 | 51,952 | 21.59x |
| fresh-p149-d3 (exhaustive) | 150 | 158 | 0 | 2,360.5 | 1,308.4 | 52,446 | 22.22x |
| fresh-p137-d4 (exhaustive) | 156 | 444 | 0 | 6,207.9 | 3,607.5 | 590,984 | 95.20x |
| fresh-p157-d5 | 32 | 198 | 0 | 13,329.3 | 7,882.5 | 3,431,931 | 257.47x |
| probe-p1009-d5 (scaling row) | 32 | 31 | 0 | 12,388.7 | 7,004.9 | 3,431,931 (p=157 datum) | 277.0x |
| probe-p4099-d5 (scaling row) | 32 | 5 | 0 | 12,249.7 | 6,858.8 | 3,431,931 (p=157 datum) | 280.2x |
| probe-p4099-d6 | 16 | 9 | 0 | 22,428.2 | 12,789.9 | no datum | n/a |
| replicate p131 d3 rep1 / rep2 | 138 / 138 | 158 / 158 | 0 / 0 | 2,368.3 / 2,374.3 | 1,320.5 / 1,325.0 | 51,952 | 21.9x / 21.9x |

All figures [pcc:unverified]. P1 holds (0 mismatches on 832 targets incl. replicates, the three small cells exhaustive
over all nonzero scalars). P2 holds at all four matched cells (minimum 21.59x >= 5x). The `(1009,5)/(4099,5)` rows are
scaling rows against the nearest same-`d` PR #2755 datum; `(4099,6)` has no PR #2755 datum (the prototype's invented
15M figure was dropped). Setup (split-graph build) is reported per cell in `results-summary.json` and is not in the
per-target numbers.

Independent checks (all pass in every cell): replay of the first target (identical relations and ops); planted control
(all 8 sign patterns of triple `(0, d, 2d-1)` found with exact indices/signs and equal to ground truth); factor-base
permutation null (relations map through the permutation, ops unchanged); two independent fresh p=131 d=3 graphs.
Sqrt charge: a flat 20 muls per square root (uncounted root itself) — an accounting convention shared by all arms.

## P4 — honest ceiling (MITM pair-table on the same base)

| cell | shifted-m2 ops/tgt | MITM query ops/tgt | MITM incl. amortized table |
|---|---|---|---|
| d=3 (p=131) | 2,406 | 119.6 | 123.9 |
| d=4 (p=137) | 6,208 | 159.5 | 166.7 |
| d=5 (p=157/1009/4099) | 13,329 / 12,389 / 12,250 | 199.4 / 199.8 / 200.0 | 255.6 / 256.1 / 256.2 |
| d=6 (p=4099) | 22,428 | 240.0 | 405.0 |

MITM is cheaper at every `d >= 3` [pcc:unverified]; MITM matched ground truth on all targets (0 mismatches).
So shifted-m2 beats PR #2755's algebraic arm but not the generic table lookup: **no IC speedup is claimed.**

## End-to-end (P3), 16 fresh hold-out targets per cell, cold, coordinate-only, same unit

| cell | arm | exact | mean trials | S = trials/sqrt(r) | mean ops | ops / rho |
|---|---|---|---|---|---|---|
| p131 d3 | m2-only | 16/16 | 31.25 | 2.65 | 22,941 | 5.59 |
| | hybrid shifted-m3 | 16/16 | 7.00 | 0.59 | 20,338 | 4.96 |
| | matched rho | 16/16 | 14.50 | 1.23 | 4,101 | 1.00 |
| p1009 d5 | m2-only | 16/16 | 95.69 | 3.03 | 206,441 | 34.1 |
| | hybrid | 16/16 | 15.69 | 0.50 | 226,102 | 37.4 |
| | rho | 16/16 | 28.00 | 0.89 | 6,050 | 1.00 |
| p4099 d5 | m2-only | 16/16 | 343.56 | 5.35 | 695,073 | 86.6 |
| | hybrid | 16/16 | 55.88 | 0.87 | 814,861 | 101.5 |
| | rho | 16/16 | 69.44 | 1.08 | 8,031 | 1.00 |

All [pcc:unverified]. Hybrid cost includes split-graph setup, walk adds, every m2 and m3 call (hits and misses),
incremental rank mod `r`, final Gauss, and the scalar replay `[k]G = Q` (also charged to rho). Breakdown at p=1009
(mean ops): setup 24,265; m2 29,491; m3 170,764 (13.8 calls); rank 531; LA 703; check 171.

- Ops condition (>= 50x below PR #2755 hybrid 30.99M / 146.4M): **holds**, 137.1x and 179.6x [pcc:unverified].
- Recovery 100%: **holds** (16/16 each; each k is checked by `[k]G = Q`) [pcc:unverified].
- Trial drift (+/-25% of PR #2755's 11.31 / 43.19): **FAILS**: 15.69 (+38.7%) and 55.88 (+29.4%) [pcc:unverified].
  The walks differ from PR #2755's (a 4-entry table with SplitMix64 choice) and fixtures are fresh, so this is a
  different-walk comparison; per protocol the falsifier fires regardless.
- Against matched rho the hybrid is a loss in field ops (37x / 101x) though S/rho < 1 in group steps (0.56 / 0.80)
  [pcc:unverified]. Distance remaining to rho is reported, not hidden.

## Lean

`lean/ShiftedM2.lean` (`leanprover/lean4:v4.35.0`, core only, `grind`): `residual_quadratic` (over any commutative
ring; the identity `f(xQ+t) - (mu t - yQ)^2 = t(t^2 + (3xQ - mu^2)t + 3xQ^2 + a + 2 mu yQ)` given `f(xQ) = yQ^2`),
`pigeonhole3`, `minority_unique`; 0 `sorry`; axioms `propext, Classical.choice, Quot.sound` / `propext` / none
(`lean/lean-receipt.txt`). Gap: the group law, Horner remainder and pseudo-GCD correctness are not formalized; the
bijection is established empirically by the exhaustive checks above.

## Visual

![cost per target](cost-per-target.svg)

## Claim limits and process notes

Toy sizes; no NIST-size or sub-rho statement. Unit tests: 10 pass (`cargo test --release`), `cargo clippy --all-targets
-- -D warnings` clean on the standalone crate. The full `suite` build was not done (sparse worktree: `suite/src/bin` and
the suite's path dependencies are absent; the module is std-only and registered in `mod.rs`); therefore no `ca-icx
shifted-m2-qq` CLI subcommand exists — the `cell`/`end-to-end`/`bijection` subcommands live in the standalone driver.
`tools/benchrec.py` is absent from this sparse checkout, so no `bench.record/v1` record could be written: recorded as a
blocker, raw receipts are in this directory only (not S3). The `exp build` queue was memory-throttled by other sessions
(build slice above `memory.high`); the 3-second crate build/tests/run were executed directly pinned to CPU 11 instead.

## Decision

**Inconclusive** under the frozen vocabulary: P1 and P2 hold, P3 ops/recovery hold, P3 trial-drift falsifier fired;
P4: MITM is cheaper (the expected "obstructed" reading for the algebraic arm). Open: a same-walk A/B against PR #2755's
hybrid to separate walk effects from the relation yield; a CLI registration once the full suite builds.
