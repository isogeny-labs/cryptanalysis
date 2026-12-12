# Native wave-3 ECDLP representation follow-ups

Status: **protocol and source qualification only; no experiment launched and no new result reported**. [pcc:unverified]

[Protocol](PLAN.md) · [seed manifest](seeds.json) · [visual](protocol.svg) · [planning PDF](PLAN.pdf) · historical evidence: [crypto#7792](https://github.com/isogeny-labs/crypto/pull/7792).

This package carries forward three measurements from the historical Python/Z3/CNF study without extending that Python implementation:

1. **B11-CERT:** RCB/Jacobian `exclude_k` UNSAT instances with DRAT proofs checked by `drat-trim`, plus coordinate-only SAT controls.
2. **B11-VHARD:** controlled diagnosis of the single-scalar RCB `vhard` timeout before any specialized `madd` or windowed-table candidate is measured.
3. **B12-MULT:** multiplicative LadderPrime on nonzero-x bases, with additive eq. 6 retained for x=0 and exhaustive correctness censuses before structural or timing comparisons.

Direct B13 CNF is outside the next campaign: the historical direct QF_BV encoding already has 24,106 DAG nodes and 1,314 base-field multiplications versus B12's 2,420 and 181. The roughly 4.0M-clause easy-rung figure is only a historical extrapolation, not a CNF measurement. [pcc:unverified]

## Implementation boundary

The native RCB point arithmetic in `suite/examples/p256_isogeny_native_bench.rs` is a reference for formula parity, not a CNF encoder. No LadderPrime or DRAT-producing Rust encoder was found in `suite/`. The follow-up implementation obligation is therefore a native module plus unit/CLI controls, with CaDiCaL and `drat-trim` as external native backends. No Python experiment logic is introduced.

The frozen fixtures come from the historical p=97/p=101 toys and the D-bench manifest (`easy`, `small`, and `vhard`). Public target coordinates are the only target inputs to solvers; known scalars remain evaluator-side fixture data. [pcc:unverified]

## Current checks and open obligations

- Protocol, fixture, and seed schedules are written before outcomes.
- JSON syntax and repository prose/research gates are the applicable local checks for this planning package; no canonical `experiment.protocol/v1` runner is claimed.
- `PLAN.pdf` exceeds the repository's 64 KiB PDF threshold and is preserved through `.artifacts.json` under `s3://clyde-frog/store`; remote verification reports 1 hydrated entry and 0 problems.
- Native module implementation, unit tests, checkpoint admission, artifact upload, and actual solver runs remain pending.
- No benchmark record, PCC claim, leaderboard/scoreboard update, or performance classification is added.
