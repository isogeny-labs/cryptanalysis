# Resume: cryptanalysis @ research/prime-shifted-m2-qq-20261213

## Goal
Replace PR #2755's (5d-5)x(5d-5) bivariate subresultant PRS for the 6 mixed-sign branches of split-graph m=3
all-8 decomposition with a shifted same-sign m=2 reduction (quadratic-quotient Horner + univariate pseudo-GCD).
Toy sizes only; algebraic-component comparison, not an IC speedup (generic MITM pair-table is the honest ceiling, P4).

## Lead / hypothesis
Pigeonhole on three signs: two coincide, so eps P_i + eps P_j = R + eps P_k is a same-sign m=2 relation on a shifted
target. Loop over 2d points x 2 signs (batch inversion for shifts), solve same-sign m=2 by Horner mod the residual
quadratic L_mu plus pseudo-GCD in mu. Source: orchestrator brief; prototype at
/home/adamburan/work/prime-field-ic-resumption-20261213/track2_splitgraph_m3/src/main.rs (+ track2_final.log).
Confirmed if P1 (bijection, 0 mismatches) and P2 (>=5x below PR #2755 per-target all8) hold; P3 end-to-end >=50x below PR #2755 hybrid.

## Spec
research/prime_field_shifted_m2_qq_20261213/PROTOCOL.md, SEEDS.json (frozen; root 0xa1fc781e4a187d89; pre-outcome
amendment adds `walk` and replicate streams). Module: suite/src/cryptanalysis/prime_shifted_m2_qq.rs; standalone
driver crate research/prime_field_shifted_m2_qq_20261213/native/shifted-m2-qq (includes the module via #[path]).
Lean: research/.../lean/ShiftedM2.lean (built, 0 sorry). Draft PR: https://github.com/isogeny-labs/cryptanalysis/pull/2795

## State
Module + driver written; unit tests compiling under `exp build` (cargo test --release). No measurement run yet.
Prototype numbers (not this run's): 0 mismatches / 554 targets; 2.4k-22k ops/target. Lean receipt in lean/lean-receipt.txt.

## Next steps
1. cd research/prime_field_shifted_m2_qq_20261213/native/shifted-m2-qq && exp build -- cargo test --release && cargo clippy --all-targets -- -D warnings
2. taskset -c 11 target/release/shifted-m2-qq all ../..   (writes results-summary.json, cells/*.jsonl, e2e.jsonl, cost-per-target.svg)
3. Write REPORT.md (every number [pcc:unverified]), session log, update PR body (lint-prose), gh pr ready, gh pr merge --auto --merge, track.

## Runs in flight
none

## Stop and success conditions
Stop: all cells measured once plus replay; keep failures. Success words per PROTOCOL.md (positive / negative / obstructed / inconclusive).

## Open questions
Trial drift +/-25% vs PR #2755 at p=1009 (prototype 14.62 vs 11.31, outside band); report as measured.
