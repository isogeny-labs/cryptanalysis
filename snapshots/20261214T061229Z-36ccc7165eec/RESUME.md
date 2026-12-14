# Resume: cryptanalysis @ research/prime-u3-power-20261214

Worktree: /home/adamburan/work/wt-prime-u3-power-20261214
PR: https://github.com/isogeny-labs/cryptanalysis/pull/2829 (draft, opened by the orchestrator as the task's first step)
Conductor: T-739 (claimed, scope dir:research/prime_log_image_u3_power_20261214, linked to PR #2829)

## Goal
Measure the minimum quadratic-phase correlation that the Gowers-`U^3` instrument of
isogeny-labs/cryptanalysis#2796 can detect, as a function of group order `N` and factor-base density exponent `beta`,
and use that threshold to say whether #2796's negative closure for ordinary x-interval / Kummer / Dickson / split-graph
factor-base log images is informative or merely under-powered. Toy sizes only (`N <= 8219`); statistics, not an attack.

## Lead / hypothesis
This is the named "Next discriminating test" of #2796's own REPORT.md: "plant quadratic-phase structure at graded strength
in |B| ~ p^0.5 and find the smallest planted strength at which U^3 fires at N <= 8200". #2796's `U^3` positive control
partly failed (planted control fired in only 7 of 15 ordinary cells, none at p=1279), so its closure's reach is unknown;
this study measures that reach. Hypotheses P1-P5 are frozen in
`research/prime_log_image_u3_power_20261214/PROTOCOL.md` (sha256 15e359868f73669d4a0d6d96b02102b596022b8c9201d0caf0f68b344b1ca011).

## Spec
* Protocol: `research/prime_log_image_u3_power_20261214/PROTOCOL.md` (frozen 2026-12-14 before any measurement).
* Seeds: `research/prime_log_image_u3_power_20261214/SEEDS.json`, root `104453410d961e4be71ac74531d69753`,
  splitmix64 v1, child streams `null_pool` / `null_subsample` / `plant_fill` / `factor_base`
  (sha256 2c0b6852d3a8aa252642c57f7f019e5437e9f545a60cd719c7f0edfb0eb104b0).
* Instrument: `native/u3-power/src/{stats,ec,families,sha256}.rs` are copied VERBATIM from #2796's crate
  (stats.rs sha256 8259e760618c3716e26aa85d642a54c3b7104ef69a5e734142a68c6a822389dd) so the measured power is #2796's own
  instrument. New code is only `phase.rs` (quadratic-phase correlation Gamma, graded planting) and `main.rs`.
* Frozen panel: the 15 group orders of #2796's ordinary curves; power sweep on one curve per prime (N = 1291, 2027, 3407,
  4027, 8219) x beta in {0.40, 0.50, 0.60}; theta grid {0,2,...,16}/16; n_pool = 200 nulls, R = 24 replicates per theta.

## State
Protocol and seeds frozen and committed. Instrument modules copied and hashed. Crate `native/u3-power` being written
(`phase.rs`, `main.rs` with subcommands `parity`, `power`, `locate`, `replay`, `svg`). No measurement has been run yet, so
there are no numbers; every number produced later is `[pcc:unverified]` and no `PCC-*` id is minted (no coordinate-input
evaluator is built here, so this study is entitled to zero).

## Next steps
1. `cd research/prime_log_image_u3_power_20261214/native/u3-power && cargo test --release && cargo clippy --all-targets -- -D warnings`
2. Parity gate (must pass before interpreting anything):
   `taskset -c 18 ./target/release/u3-power parity --research-dir ../.. --cells-2796 /tmp/cells_2796.csv`
3. Power sweep: `taskset -c 18 ./target/release/u3-power power --research-dir ../.. --out ../..`  (budget 3 h, 1 thread)
4. Real-basis placement: `taskset -c 18 ./target/release/u3-power locate --research-dir ../.. --out ../..`
5. Lean: `cd ../../lean && lake build && lean --run ... AuditAxioms` (0 sorry, axiom receipt)
6. REPORT.md + z/power SVG; artifact-store push of any raw file over the policy threshold; PR body + lint-prose; `gh pr ready 2829`.

## Runs in flight
None. No experiment process has been launched from this worktree yet. When the sweep runs it will be a single
`taskset -c 18 ... u3-power power` under `exp compute`, 1 thread, < 4 GB RSS, logging to
`research/prime_log_image_u3_power_20261214/run.log`, receipts to `power-cells.csv` / `results-summary.json` in the same dir.

## Stop and success conditions
* Success: a measured power surface with the parity gate green, P1 (measured false-positive rate at theta=0) and P3
  (monotonicity within binomial error) satisfied, a stated `Gamma_17` threshold bracket per cell, and the P5 placement of
  every real ordinary family of #2796 relative to that threshold.
* Stop: 3 h single-thread wall clock. A cell not reached is recorded `not_measured` and BLOCKS its threshold row; it is
  never reported as a pass or as zero.
* Invalidating: parity-gate failure on any deterministic row, or P3 failure in a majority of cells. The run is then kept and
  reported as invalid rather than discarded.

## Open questions
* Whether the measured false-positive rate of `z >= +3` against a 25-draw null is materially above the nominal rate (it
  would make #2796's single unreplicated flags even weaker, and is an instrument finding in its own right).
* Whether `Gamma*` of the real bases sits above or below the 50%/80% detection floor; this is what decides whether #2796's
  closure is informative or under-powered, and is not known before the run.
* The Lean gap: the step from the Nat-level histogram dilation identity to the complex sum `S_a` needs Mathlib `Finset`/
  `Complex` reindexing; it is checked numerically by a unit test instead and recorded as an explicit gap.
