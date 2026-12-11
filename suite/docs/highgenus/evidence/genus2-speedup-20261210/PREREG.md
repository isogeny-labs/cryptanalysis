# Pre-registration: genus-2 fast-place and restart-comb walk

Study ID: `genus2-walk-fast-comb-20261210`. All results are
`[pcc:unverified]`. No fresh study cell has been run.

## Question and pilot disclosure

Measure the combined existing `--fast-places` and `--restart-comb 8` levers
against the current genus-2 hyperelliptic relation-walk baseline. The
historical seed-1 pilot in `PILOT.md` screened walk, comb, fast-place and
decomposition arms at 16/20/24/28 requested bits. It motivated this pairing;
its 28-bit cells were refused because q=32831 exceeded the 30,000-place cap.
No pilot timing is validation evidence. `[pcc:unverified]`

Only public synthetic genus-2 Jacobi-sum instances are used. This is not a
production target or a claim about prime-field ECDLP transfer. `[pcc:unverified]`

## Frozen arms and identity prediction

- Baseline B: `hec run --model hyperelliptic --genus 2 --source jacobi
  --relations walk`.
- Candidate C: the same command plus `--fast-places --restart-comb 8`.
- Both use `--fb-cap 50000`, the same curve seed, run seed and planted
  instance, and a 300-second external timeout. `[pcc:unverified]`

Fast places must preserve the ordered factor base and random draws. The comb
must preserve every walked group element. Thus C and B must recover the same
logarithm and have identical relation coefficients, LA matrices and LA work;
only field setup, restart group operations and timings may differ.
`[pcc:unverified]`

## Fresh seeds and schedule

Requested subgroup lower bounds: 16, 20, 24 and 28 bits, CLI upper bound 56.
Three independent cells per size (`r0`, `r1`, `r2`) and five timing repetitions
per arm give 120 runs. Repetitions reuse frozen inputs and measure timing
noise, not independent mathematical samples. `[pcc:unverified]`

The 32-byte master seed is
`SHA256("isogeny-labs/genus2-walk-fast-comb-20261210/master/v1")`.
For `stream in {curve, run}`, the unsigned 64-bit seed is the first eight
big-endian bytes of

```
SHA256(master_seed_bytes || "genus2-walk-fast-comb-20261210/v1\0" ||
       stream || "\0" || requested_nbits || "/" || replicate_id)
```

reduced modulo 2^63. Curve/instance uses `--seed`; relation generation uses
`--run-seed`. B and C share both. The complete panel and duplicate check are
in `seeds.json`. Rust `StdRng`, the dependency lock and toolchain are pinned
in the environment record. `[pcc:unverified]`

Cells run in size/replicate order. B then C when
`(replicate_index + repetition_index) mod 2 = 0`, else C then B. External wall
surrounds the complete process; engine `seconds_total` is separate. Failures
and timeouts are retained without replacement or seed rerolls. `[pcc:unverified]`

## Metrics, fits and correctness

Require exit 0, `index_calculus.verified == true`, `matches_planted == true`,
and the expected arm flags. Retain actual N, relation rows, factor-base size,
LA columns and mulmods, IC group operations, engine seconds and external
seconds. A/A noise is the even/odd repetition ratio within each baseline cell.
`[pcc:unverified]`

For each cell and arm, timing uses the median of five repetitions. Relation
coefficients, LA stats and the recovered logarithm must be identical across
arms. Report every seed's B/C ratio and each size's ratio of geometric means.
Fit OLS to log(metric) against log(N) over four size-level geometric means for
external wall, engine total, relation rows, IC group operations and LA
mulmods. Report C minus B slopes and leave-one-seed-out ranges as sensitivity,
not confidence intervals or an asymptotic proof. `[pcc:unverified]`

## Frozen predictions and gates

- G1: all 120 logs verify, with identical mathematical relations and LA stats
  in each B/C cell. `[pcc:unverified]`
- G2: C reduces IC group operations at every size and in every seed.
  `[pcc:unverified]`
- G3: B/C external-wall and engine-total ratios exceed 1 at 20/24/28 bits,
  including every seed at 24 and 28 bits. `[pcc:unverified]`
- G4: the fits describe whether the gain persists or grows. No directional
  exponent prediction is made; equal slopes with B/C above 1 are only a
  constant-factor effect. `[pcc:unverified]`

The primary result requires all 120 runs present and verified. Replay the
24-bit and 28-bit r0 B/C pairs. Mathematical reports must match after removing
pre-declared timing, arm-flag, field-operation and group-operation fields.
The campaign runs under a new benchrec record from its first process.
`[pcc:unverified]`
