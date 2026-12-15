# AMENDMENT 2026-12-14 — the lead's frozen protocol is authoritative

Study `prime_field_large_prime_residual_20261214`. Branch
`research/prime-large-prime-residual-20261214`, PR
isogeny-labs/cryptanalysis#2828, Conductor task `T-737`.

## What happened

The session that wrote [`PROTOCOL.md`](PROTOCOL.md) and froze
[`SEEDS.json`](SEEDS.json) did not have the lead's own frozen protocol. The
task handoff it received carried the common rules in full but its
`===== YOUR LEAD =====` section was empty — the brief had been truncated in
transit — so the only statement of the lead available to it was the title and
question of the draft PR body, "large-prime residual relations at m = 3 and
m = 4 with full cost and linear-algebra accounting (runs L9)". It reconstructed
a protocol from that sentence and from the repository's standing measurement
rules, and froze it before measuring anything.

The resumption handoff of 2026-12-14T16:04Z supplied the real brief,
`prime-field-ic-resumption-20261213/briefs/LEAD_L_LARGEEPRIME.md`, whose
"## Frozen protocol" section fixes the curve family, the base width, the
large-prime window, the target count, the three arms, the reported quantities,
three pre-registered predictions and the numeric close and advance conditions.
That protocol is the authoritative one. This amendment records the divergence
and what is run instead.

**Nothing is weakened by this amendment.** The lead's protocol is both more
specific and more demanding than the reconstruction: it adds the 2-core
survival measurement, the equal-rank Markowitz linear-algebra charge, the
shared target list, the relation-weight distribution and explicit numeric
thresholds. No measured cell from the reconstruction is reported as if it
answered the lead.

## The divergences, item by item

| item | lead's frozen protocol | `PROTOCOL.md` as frozen on 2026-12-14T06:15Z | what is run now |
|---|---|---|---|
| curve family | ordinary non-special prime-order `y^2 = x^3 + 3x + b`, smallest `b` with prime order `r != p` | `(a, b)` from the seeded `curve` stream, `j != 0, 1728`, prime order | the lead's family |
| `p` | `{65537, 262147, 1047297 or the nearest prime near 2^20 giving a prime-order curve}` | first prime at or above `2^bits` for `bits in {16,18,20,22,24}` | the lead's three rungs |
| base width | `B_x = round((r/2)^(1/3))` abscissae, `2 B_x` signed points | `B = ceil(p^(1/m))` | the lead's `B_x` |
| large-prime set | abscissae in `(B_x, L B_x]`, `L in {20, 100}` | `kappa B` window, `kappa in {2,4,8}` | the lead's `L` |
| targets | `T = 2000` iid `[k]G`, frozen seeds, **the same targets for every arm** | per-arm streams, run to full rank | the lead's shared list |
| arms | `FULL-m3`, `1LP-m3`, `2LP-m4` | `full`, `bigbase`, `slp`, `dlp` at `m in {3,4}` | the lead's three, plus `2lp-m3` (below) |
| reported | relations per `10^6` charged ops; rank per `10^6` ops; weight distribution; 2-core survival after peeling; equal-rank Markowitz SGE muls and peak nnz | rank per charged group op; fill; phase costs | the lead's list |
| charged unit | adds + muls + invs, lookups counted separately | group ops; field ops with a declared inversion conversion | the lead's unit, with the group-op and field-op columns retained |
| decision | close `< 1.2x` FULL, advance `>= 1.5x`, both **including LA cost** | positive / negative / obstructed / inconclusive | the lead's thresholds and vocabulary |

Two readings had to be resolved, and both are run rather than one chosen
silently:

- **`2LP-m4`.** The lead names the arm `2LP-m4`, says its rows have weight 4,
  and describes the lookup as "`R - P1` looked up in a large-prime pair table".
  Those are inconsistent: `R - P1 = Q1 + Q2` is a weight-3 row. The arm name and
  the stated weight describe `R - (P1 + P2) = Q1 + Q2`, a base **pair** against
  the large-prime pair table. Both are implemented — `2lp-m4` (base pair, weight
  4) and `2lp-m3` (base point, weight 3) — and both are reported.
- **`p` at the 20-bit rung.** 1047297 is not prime (`3 * 349099`). The rule used
  is the lead's fallback: the smallest prime `p >= 2^20` admitting a
  prime-order curve of the family, which is `p = 1048583`.

Two bounds follow the lead's own instructions:

- the large-prime **pair** table is built only at `L = 20` ("bounded: build
  lazily or cap `L = 20`"), so at `L = 100` only `FULL-m3` and `1LP-m3` run;
  prediction P3 is about exactly that regime;
- every arm of one cell gets the identical charged-operation ceiling. A cell the
  ceiling stops is reported as censored with its reason, never dropped and never
  rerun with a larger ceiling.

## Status of the earlier panel

The `PROTOCOL.md` panel was started twice and completed neither time. Its first
attempt aborted at the `m=3 p20` rung on a Pollard rho reference failure (two
defects, both fixed and recorded in [`REPORT.md`](REPORT.md)); its second
attempt was stopped by hand after the `dlp` cell at that rung spent 2.5 CPU
minutes without finishing, and then the session hit a runtime usage limit. No
`cells.csv` was ever written, so **no cell of that panel is reported as a
result**. It stands as a supplementary sweep whose status is "not completed,
stopped on a resource limit", stated as such in `REPORT.md`. `PROTOCOL.md` and
`SEEDS.json` are left exactly as frozen; this file is the amendment that
redirects the work, and the seed root, the PRNG and every child-stream
derivation rule of `SEEDS.json` are reused unchanged by the L9 run.

## Honesty note

This amendment is **not** outcome-free. Partial per-cell output of the earlier
panel was observed at the 16- and 18-bit rungs before it was stopped, and the
runtime problem that stopped it was itself an observation. It changes no
measured quantity and no threshold: the arms, instances, metrics and decision
rule now in force are the lead's, written before this session measured anything
under them, and the one stop rule it adds (the shared charged-operation
ceiling) is identical for every arm of a cell and can therefore not favour one.
