# Withholding an index-calculus symmetry fold: robust for one logarithm, fragile for all of them

Study `symmetry-fragility/v1`, 2026-12-14. Branch
`claude/vibrant-wozniak-2z8nfx`, PR #2791. Every number here is
`[pcc:unverified]`: no validator has replayed it. No speed-up is claimed
and no `benchmarks/` or leaderboard row is proposed — the measured
quantity is a relation count, not a time.

## Question

`HMarcusWH/Riemann-Encabulator-2`, assessed in `isogeny-labs/workspace`
PR #795 (`docs/notes/riemann-encabulator-2-20261214/ASSESSMENT.md`),
reports an exact linear reduction — ambient dimension 268,435,456
collapsing to rank four on a signed cycle — together with the control
that **one sign flip destroys it**. If an index-calculus symmetry fold
were brittle in the same way, a factor base only approximately closed
under its symmetry would be worth far less than its closed fraction
suggests, and designing for approximate symmetry would be a trap.

Hypotheses, fixed in the module docs before the run:

- **H0 (expected)** — the fold's value is exactly proportional.
  Withholding the orbit relation on `b` of `n` orbits costs its share:
  `columns = n + 2b`, and the relations needed track `columns`.
- **H1 (the transfer)** — the fold is brittle: a small broken fraction
  costs disproportionately more than its share.
- **Kill criterion** — a flat relations-per-column curve kills the lead. `[pcc:unverified]`

## Result: both hypotheses are refuted, in opposite directions

Ratio of the measured relation count to the linear interpolation between
the folded (`b = 0`) and unfolded (`b = n`) endpoints, medians over three
replicate streams, 19 interior arms:

| cost | n | median | min | max | below 1 |
|:--|--:|--:|--:|--:|--:|
| **one logarithm** (relations to pin the target) | 19 | **0.756** | 0.554 | 0.998 | **19/19** |
| **all factor-base logarithms** (relations to full rank) | 19 | **1.340** | 0.938 | 1.849 | 1/19 |

![fragility](out/fragility.svg)

So, on the same runs, the same stream and the same arms:

- **To solve one discrete logarithm the fold is robust.** Breaking a
  minority of orbits costs *less* than its proportional share; in several
  cells the relation count does not move at all until a large fraction is
  broken. H1 (brittleness) is refuted, and so is H0 — the truth is better
  than proportional.
- **To determine every factor-base logarithm the fold is fragile.**
  Breaking the same minority costs *more* than its share, up to 1.85x the
  proportional cost at 11 % broken. `[pcc:unverified]`

### The mechanism, stated as a hypothesis and not a conclusion

Withholding an orbit's relation replaces one unknown by three. Pinning
the target needs only that one functional to lie in the rows' span, and
the extra unknowns appear in few rows, so they are eliminated cheaply or
never touched: the pinning sub-system frequently never meets a broken
orbit at all. Determining *all* logarithms, by contrast, must resolve
every orphaned unknown individually, and each must wait for a relation
that happens to touch it — a coupon-collector tail over broken orbits.
The nested arm design shows this directly: arms sharing the
rarest-touched broken orbit reach full rank on the same relation index. `[pcc:unverified]`

This predicts that the extra cost tracks the broken orbits the pinning
sub-system actually touches, not the number broken. That is the next
test; it is not established here. `[pcc:unverified]`

### What this means for lead design

Approximate symmetry is close to free when the target is a single
logarithm, and disproportionately expensive when the factor-base
logarithms are the product — precomputation and reuse. A lead that
proposes a nearly-closed factor base should therefore say which of the
two it is buying. The lead does not die, but it does not open an attack
either: no arm beat the folded arm, which remains the cheapest in every
cell. `[pcc:unverified]`

## Why the comparison is matched, and why it has power

The lab's earlier broken-symmetry attempt
(`crypto/research/ic_mega_pass_20261031/experiments/MP-symmetry-1`) was
audited down on two counts, and this design answers both. `[pcc:unverified]`

1. *"Null arm is not a matched control. It changes the polynomial
   system, not just the group action."* Here every arm holds the same
   points in the same order and consumes the same ordered relations from
   one shared stream; only `col_of`/`coef_of` differ. `broken = 0` is
   byte-identical to the production `cm-orbit` base (asserted by test).
2. *"Control arm has no power."* A sweep that could only confirm a linear
   law would prove nothing, so the panel carries a **positive control**:
   `overfolded_factor_base` merges two genuinely independent orbits,
   asserting a false logarithm identity. It was caught in **15/15** runs
   (0 recovered the planted logarithm), via a contradiction or a wrong
   pin. The metric can therefore see a damaged fold. `[pcc:unverified]`

Correctness of the arms themselves: **87/87** sound-arm runs pinned the
target and **all** recovered the planted logarithm, with 0 inconsistent
rows. The unknown count is `n + 2b` exactly, asserted per arm, and every
point satisfies `point = coef_of x representative` on the curve in every
arm (module tests).

## Panel, seeds and reproduction

Policy `isogeny-labs/experiment-seeds/v1`. Study
`symmetry-fragility/v1`; broken-order stream
`broken_orbit_order(orbits, 1)`, splitmix64 Fisher-Yates, **shared by
every arm of a cell so the broken sets are nested**; relation stream
`(a, b)` derived from `stream_seed` alone and never from the arm, so all
arms consume identical ordered relations; three independent replicate
streams `{7, 8, 9}` per cell. `[pcc:unverified]`

Cells `(bits, instance_seed, orbits, m)`, instances
`find_j0_instance(bits, seed)`: `(20, 11, 12, 6)`, `(20, 11, 24, 6)`,
`(24, 5, 24, 6)`, `(24, 7, 36, 6)`, `(28, 3, 36, 6)`. Arms: `b = 0`,
`n/16`, `n/8`, `n/4`, `n/2`, `n`, plus the `n/4`-pair positive control.

```sh
cd suite
cargo test --release --lib symmetry_fragility
cargo test --release --lib cm_orbit::
cargo run --release --example symmetry_fragility -- --json
```

Instrument: `suite/src/cryptanalysis/ic_framework/cm_orbit.rs` (the
fragility-arm block) and
`suite/src/cryptanalysis/ic_framework/symmetry_fragility.rs`. The base is
also reachable from the audited CLI as
`ca-ic bench --factor-base cm-orbit-broken:size=N,broken=B`. `[pcc:unverified]`

Evidence: `out/sweep_raw.txt` (console + JSON as emitted),
`out/sweep.json`, `out/fragility.svg`, `out/fragility.png`,
`out/report.pdf`.

## Limits, deviations and what was not done

- **The resume checkpoint was written after the first two sweep runs,
  not before** (AGENTS.md, "Resume checkpoints in S3 before every run").
  Recorded rather than hidden; the runs replay from the frozen seeds.
- **research-kb and ecdb were unreachable this session.** The prior-art
  review is a read of `/home/user/cryptanalysis` and `/home/user/crypto`
  only, so no novelty claim is qualified. The closest existing work is
  `crypto/src/cryptanalysis/glv_invariant_experiments.rs`
  (`rank_at_columns`, `column_ratio`, one stream feeding two arms), whose
  recorded finding — "the column count is the orbit count; after
  `columns` relations both arms reach the same rank fraction" — concerns
  a *fully valid* fold against a weaker one, not a damaged one.
- Prime-field, `j = 0`, toy sizes (12–36 orbits, 20–28 bits) with a
  2-summand Eisenstein oracle. **A genuine threshold, if one exists, is
  most plausible in the sparse small-field regime** (binary-field IC,
  `F_2` linear algebra, 2-core and peeling); this panel cannot see one.
- `relations_to_full_rank` has a heavy coupon-collector tail and only
  three replicates, so its 1.340 median is a direction, not a constant.
- No `bench.record/v1` and no `benchmarks/` row: no timing or speed claim
  is made.
