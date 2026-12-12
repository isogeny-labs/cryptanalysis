# Resume: cryptanalysis @ research/prime-field-two-lp-replay-20261211

## Goal

Independently replay the unchanged Track 26 two-large-prime S3 gain-graph result, then run the frozen 26-curve/five-fresh-public-target comparison of existing 0-LP, 1-LP, two-stage 2-LP, target-embedded 2-LP, and strong same-target rho. Charge every requested phase, preserve failures/timeouts, fit slopes without universal-floor or cube-root claims, produce notes/REPORT.md/SVG/PDF and benchrec/hardware evidence, commit locally, and return the SHA. No docs/ACTIVE.md edit, PR, research-branch push, tuning, paid cloud, or PCC claim is authorized. All results are `[pcc:unverified]`.

## Lead / hypothesis

The baseline inventory prioritizes Track 26 for independent replay before tuning. Preregistered expectation: coordinate-only scalar checks pass and asymptotic-20+ cold field-multiplication slopes for both 2-LP arms remain in the broad replay interval [0.70,0.80], while matched rho retains the generic near-0.5 group-operation slope. Failure, inadequate coverage, or slopes outside that interval block tuning. Exact predictions and falsification rules are in `research/prime_field_relation_next_20261211/two_lp_replay/PREDICTIONS.md`.

## Spec

Frozen protocol: `research/prime_field_relation_next_20261211/two_lp_replay/PROTOCOL.md`, SHA-256 `616f77e14dcfdcff76140d3d136dbe0554eb7fd32a7b68ebaf30ff0a0e6e743e`; pre-outcome compiler amendment `AMENDMENT-20261211.md` substitutes GCC 15.2.0 because Clang is absent. Predictions SHA-256 `ace174f20f0c886ec87eb9e5b034e619671fb597bf5bd280c5608588505f575f`. Seed manifest SHA-256 `cf721d4241757f77eadaa913a511eb3db61374565eb9d0bc5e85a8b01c9497f3`; master seed `0xA1C0512AB7A9BDEF`, 26 curves, five targets each, all derived streams recorded. Source pins are in `FREEZE.json`. Base commit `4243f4d4080ea2eba3ee2d27eeb45791501ba3df`; worktree `/home/adamburan/work/wt-prime-field-two-lp-replay-20261211`. Conflict check returned `allow`; T-173 `coord_start_work` attachment returned internal 500 on three attempts, so no lease is claimed.

## State

Protocol, predictions, seed manifest, derivation script, and FREEZE.json are written. No target has been generated and no timed experiment has run. Existing source inspection found that historical arms used different target streams and no same-target rho; the fresh harness must leave the original algorithmic functions unchanged and add only coordinate input, instrumentation, external timeout/failure capture, and receipts. Shared host `wrx90`, CPUs 0-11, 12-worker cap, 300-second fresh-cell timeout, 12-GiB address-space limit, L0 exploratory wall evidence only.

## Next steps

1. Push this pre-outcome checkpoint. Implement the C include-based instrumentation harness and strong-rho coordinate runner, plus the frozen Python scheduler that performs no mathematical prototype arithmetic.
2. Build and run non-timing unit/fixture controls; generate `public_targets.jsonl` from the frozen seed manifest with evaluator-only scalar custody; validate all 130 points and push a second checkpoint before timing.
3. Initialize a benchrec record, run the unchanged original 42-bit replay, then the counterbalanced fresh panel and A/A/replay controls under the frozen affinity/timeout/memory envelope. Preserve every cell and failure.
4. Analyze all rows and fits, create hardware/benchmark evidence, notes, REPORT.md/SVG/PDF, validate artifacts, commit locally, push final checkpoint, and return SHA/outcome to the parent.

## Runs in flight

No experiment, benchmark, cloud job, or build is in flight. No pod or paid resource exists. The only failed setup commands were `scripts/checkpoint.sh init` refusing the already tracked old resume file and an initial seed-generation call using unavailable `secrets.getrandbits`; the corrected `secrets.randbits` call froze the seed above. Neither produced an experimental outcome.

## Stop and success conditions

Stop after the unchanged replay and every applicable fresh/A/A/replay cell has a retained outcome, all scalar checks and accounting boundaries are reported, all required artifacts and benchrec/hardware records are committed locally, and a final checkpoint is pushed. Any incorrect scalar blocks confirmation. A timeout/OOM remains a failure/censored row and is never a mathematical nonexistence proof or zero cost. Do not silently reduce the 26-curve/five-target panel. Stop before tuning regardless of outcome. If infrastructure blocks execution, preserve the exact blocker, partial evidence, and next command; do not claim completion.
