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
1. DONE - clippy 0, tests 14/14.
2. DONE - parity gate: 88 match, 0 mismatch.
3. RUNNING - the power sweep (see "Runs in flight").
4. Real-basis placement: `exp compute -- taskset -c 21 ./target/release/u3-power locate --research-dir ../..`
5. Replay (amendment 2): `exp compute -- taskset -c 21 ./target/release/u3-power power --research-dir ../.. --out /tmp/u3p_replay --primes 1279,2017,3329,4099`, then `diff` the four CSVs against the committed ones for those 12 cells.
6. Figure: `./target/release/u3-power svg --research-dir ../..`
7. Lean: `cd ../../lean && lake build`, then an `#print axioms` receipt (0 sorry). Blocked earlier by host memory
   pressure in `experiments-build.slice`; run it under `exp compute` as the Rust build now is.
8. REPORT.md; artifact-store push of `power-replicates.csv` / `power-nulls.csv` (both over the 64 KiB CSV threshold) to
   `isogeny-labs/artifacts` per the owner's 2026-12-14 direction; PR body + `lint-prose`; `gh pr ready 2829`;
   `gh pr merge 2829 --auto --merge`; then track the PR.

## Runs in flight
The power sweep, launched from this worktree as a single-threaded job:

    cd research/prime_log_image_u3_power_20261214/native/u3-power
    exp compute -- taskset -c 21 ./target/release/u3-power power --research-dir ../.. --out ../..

Host: this machine, `experiments-compute.slice`, CPU 21, 1 thread, a few MB RSS. Log:
`/tmp/u3p_power.log` (copied into the research dir as `run.log` when it finishes). Receipts written at the end:
`power-summary.csv`, `power-replicates.csv`, `power-nulls.csv`, `thresholds.csv`, `power-run.log` in
`research/prime_log_image_u3_power_20261214/`. Expected about 73 min on an idle thread (from the calibration above);
longer under host contention. To collect: read those five files; nothing else is needed.

If this session dies mid-run, the run is restartable from scratch with the command above - it is fully determined by
`SEEDS.json`, so a restart reproduces the same receipts.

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
# Resume: cryptanalysis @ research/prime-m4-all16-shifted-ratchet-20261214

## Goal
Advance prime-field ECDLP index-calculus relation solving and end-to-end coordinate-only DLP cost (`ic:prime-split-graph-secant-lane1`) in Stage-3 beyond PR #2755 and resolve PR #2795's inconclusive follow-up across four coupled tracks: (1) same-graph/same-walk A/B resolution of PR #2795 via Montgomery batch-inverted minority-sign shifted `qq-horner-pseudogcd` (`cq-shifted-batch-m3-all8`), (2) first algebraic arity-`m=4` (`S_5`) split-graph relation solver combining $\mathcal{L}(5\mathcal{O})$ Quartic-Quotient Horner (`qq4-horner-m4-same2`) and complete 16-sign decomposition (`m4-all16-pigeonhole-horner`), (3) `32`-step window-reseeded Gray-barycentric Frobenius split-graph setup scaling up to 14-bit `p = 16381` with zero full-field curve scans, and (4) coordinate-only `eval_point(E, G, Q)` cold `S` and `charged_field_ops` ratchet under `bench.record/v1`, backed by kernel-checked Lean 4 theorems. Draft PR #2822. Public toy curves only (`p <= 16381`). Every empirical figure `[pcc:unverified]`.

## Lead / hypothesis
1. **Same-walk resolution of PR #2795 + Montgomery batch-inverted shifted `qq-horner-pseudogcd` (`LEAD-ICP-split-graph-secant-presentation`, `source:abae5c25dda31ef721a7d9e56490c7c3`):** PR #2795 tripped its P3 trial-drift falsifier because its walk and split-graphs differed from PR #2755. Running Montgomery-batch-inverted minority-sign shifted `qq-horner-pseudogcd` on PR #2755's exact split-graphs and walk stream yields `0.00%` trial drift while cutting hybrid end-to-end `charged_field_ops` by `> 140x-240x` `[pcc:unverified]`.
2. **Arity `m = 4` (`S_5`, all 16 signs; `LEAD-ICP-generic-table-decomposition`, `source:f79857b34aaea8b63405d16c7cb8b427`):** In $\mathcal{L}(5\mathcal{O})$, `(x + u) y = (x - r)(v x + w) - s(r + u)` yields a monic degree-4 curve-intersection quotient $Q^{(4)}_{u,v,w}(T)$ with quadratic coefficients (`c_3 = 2u + r - v^2`, giving analytic `u`-elimination at `d=3`), while partitioning $\{\pm 1\}^4$ into `(4,0)/(0,4)/(3,1)/(1,3)` (10 branches -> 1-point batch shift + `cq-horner-m3-same2`) and `(2,2)` (6 branches -> precomputed same-sign pair batch shift + 1-branch `qq-horner-pseudogcd`) solves all 16 sign branches with zero F4 matrices `[pcc:unverified]`.
3. **Window-reseeded (`W = 32`) Gray-barycentric Frobenius setup & Stage-3 `S` ratchet:** Reseeding the `d+1` non-2-torsion nodes every `32` Gray flips eliminates fixed-node stalls (`fresh-p173-d6`) and scales zero-scan setup to `p = 16381`, while tiered `m=2 -> m=3-all8 -> m=4-all16` probing lowers cold `S` on `probe-p4099-d5` and `probe-p16381-d6` `[pcc:unverified]`.

## Spec
- Frozen protocol, predictions, and seed manifest:
  - `research/prime_field_m4_ratchet_20261214/PROTOCOL.json`
  - `research/prime_field_m4_ratchet_20261214/PREDICTIONS.md`
  - `research/prime_field_m4_ratchet_20261214/SEEDS.json`
- Native Rust module: `suite/src/cryptanalysis/prime_m4_ratchet.rs`, wired into `suite/src/cryptanalysis/mod.rs` and `ca-icx m4-ratchet` (`suite/src/cli/tools/icx.rs`), plus coordinate-only `research/prime_field_m4_ratchet_20261214/validation/eval_point.py`.
- Formal Lean 4 proof: `research/prime_field_m4_ratchet_20261214/lean/PrimeM4Ratchet.lean` (`12/12` kernel-checked theorems under `leanprover/lean4:v4.35.0-rc4`, registered in `tools/lean/registered-mathlib-sources-20261117.json`).

## State
- Opened clean worktree `/home/adamburan/work/wt-prime-m4-ratchet-20261214` off `origin/main` (`8912237f9`), committed `docs/ACTIVE.md`, pushed branch, and opened draft PR #2822.
- Frozen `PROTOCOL.json`, `SEEDS.json`, and `PREDICTIONS.md` (`61048f58b`) and pushed remote checkpoint (`snapshots/20261214T051015Z-61048f58b869/`).
- Kernel-verified and registered `PrimeM4Ratchet.lean` (`12/12` theorems, `111/111` corpus unit tests passing).
- Implemented `prime_m4_ratchet.rs`, `ca-icx m4-ratchet`, `eval_point.py`, and `render_report.py`; passed `4/4` `--release` unit tests and `eval_point.py --self-test` (`6/6`) / `--exhaust` (`138/138`, `mean_s = 3.4579`, `29,833.48` field ops `[pcc:unverified]`).
- Executed canonical single-threaded benchmark suite under `tools/benchrec.py`, closed `benchmarks/records/20261214T1640Z-prime-m4-all16-shifted-ratchet-r1.json`, rendered `REPORT.md`, `REPORT.svg`, and `REPORT.pdf` (`50,909` bytes `< 64 KiB`, `lint-prose: 0 finding(s)`), and updated `docs/ACTIVE.md` (`- [x]`).

## Next steps
1. Merge latest `origin/main` if moved, pass all 8 pre-push gates, push checkpoint and branch, update PR #2822 body via REST API, mark PR #2822 ready for review, enable auto-merge, and verify CI completion.

## Runs in flight
None (benchmark completed and `bench.record/v1` closed).

## Stop and success conditions
- 100% bijection against exhaustive ground-truth signed triples (`m=3` all-8) and 4-tuples (`m=4` same-2 and all-16) with 0 witness discrepancies `[pcc:unverified]`.
- `0.00%` walk-trial drift vs PR #2755 on `ic-stage3-hybrid-m2-m3shifted-samewalk` with `>= 140x` field-op reduction `[pcc:unverified]`.
- Coordinate-only `eval_point(E, G, Q)` recovers `138/138` (`p=131`) and `16/16` (`p=1009, 4099, 16381`) scalars with lower cold `S` on `probe-p4099-d5` than PR #2755 (`1.5815`) `[pcc:unverified]`.
- All Lean 4 proofs pass with 0 `sorry` and 0 custom axioms, and all pre-push and CI checks pass on PR #2822.
