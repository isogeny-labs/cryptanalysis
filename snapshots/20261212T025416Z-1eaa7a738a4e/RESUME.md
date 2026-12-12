# Resume: cryptanalysis @ research/prime-field-two-lp-replay-20261211

## Goal

Independently replay the unchanged Track 26 two-large-prime S3 gain-graph result, then run the frozen 26-curve/five-fresh-public-target comparison of existing 0-LP, 1-LP, two-stage 2-LP, target-embedded 2-LP, and strong same-target rho. Charge every requested phase, preserve failures/timeouts, fit slopes without universal-floor or cube-root claims, produce notes/REPORT.md/SVG/PDF and benchrec/hardware evidence, commit locally, and return the SHA. No docs/ACTIVE.md edit, PR, research-branch push, tuning, paid cloud, or PCC claim is authorized. All results are `[pcc:unverified]`.

## Lead / hypothesis

The baseline inventory prioritizes Track 26 for independent replay before tuning. Preregistered expectation: coordinate-only scalar checks pass and asymptotic-20+ cold field-multiplication slopes for both 2-LP arms remain in the broad replay interval [0.70,0.80], while matched rho retains the generic near-0.5 group-operation slope. Failure, inadequate coverage, or slopes outside that interval block tuning. Exact predictions and falsification rules are in `research/prime_field_relation_next_20261211/two_lp_replay/PREDICTIONS.md`.

## Spec

Frozen protocol: `research/prime_field_relation_next_20261211/two_lp_replay/PROTOCOL.md`, SHA-256 `44beb48760175eda95548da360eba24d7188a07043562e11865b27cee6d8e6eb`; pre-outcome compiler/hardware/historical-evidence amendment `AMENDMENT-20261211.md` substitutes GCC 15.2.0 because Clang is absent. Predictions SHA-256 `6fe23303a0f7148214025f8207db4d73fb08f273989f790bd1c45fe026047c0b`. Seed manifest SHA-256 `cf721d4241757f77eadaa913a511eb3db61374565eb9d0bc5e85a8b01c9497f3`; master seed `0xA1C0512AB7A9BDEF`, 26 curves, five targets each, all derived streams recorded. Source pins are in `FREEZE.json`. Base commit `4243f4d4080ea2eba3ee2d27eeb45791501ba3df`; worktree `/home/adamburan/work/wt-prime-field-two-lp-replay-20261211`. Conflict check returned `allow`; T-173 `coord_start_work` attachment returned internal 500 on three attempts, so no lease is claimed.

## State

Protocol, predictions, seed manifest, derivation script, and FREEZE.json are written. GCC builds of the unchanged original, instrumentation harness, and static rho library succeeded with `-Werror`; executable hashes are in FREEZE.json. All 130 fresh public targets were generated through the C evaluator and passed on-curve/subgroup/fixture checks. Public panel SHA-256 is `e51f16229c0adf596e6b97ab501df9ff495b979bb2e8872037e0693e89cdadb5`; scalar witnesses are evaluator-only at `/tmp/opencode/track26-two-lp-replay-evaluator/scalar_witnesses.jsonl`. The unchanged historical replay completed in 207.481 s with 88/88 rows, exact applicability coverage, 576 embedded target checks, and no failed cells. Asymptotic-20+ cold-multiplication slopes are 0.7626374299 (two-stage 2-LP) and 0.7541783248 (target-embedded 2-LP), both inside the frozen [0.70,0.80] interval; historical rows still lack independent coordinate/scalar evidence. Raw SHA-256 `f7d4f20174c39c8dc0d7b49f566e97a83b5f1c5afa9097e89ded7bef8649d56e`; receipt `raw/historical-r0/original/receipt.json`. Shared host `wrx90`, CPUs 0-11, 12-worker cap, 300-second fresh-cell timeout, 12-GiB address-space limit, L0 exploratory wall evidence only. Two NVIDIA GPUs are inventoried but unused; this is CPU-only. Final fresh outcome: all 132 fresh/A/A cells and five replay cells passed, with expected target coverage and zero evaluator mismatches. Fresh 20+ cold-fmul slopes are 0.7598058884 (2lp) and 0.7528234663 (embed2lp). Two-stage cold/rho geometric mean is 49.3683; no sub-rho result. REPORT.md/SVG/PDF, analysis.json, VALIDATION.json, RAW_MANIFEST.json, and durable notes are complete. PDF has six pages; all freeze/XML/PDF checks pass. Benchrec record `benchmarks/records/20261212T0225Z-track26-two-lp-replay.json` closed measured with 556 raw files; `python3 tools/benchrec.py gate` passes 117 records.

## Next steps

1. Run final `git diff --check`, JSON/Python/artifact validation, PCC prose lint where applicable, and benchrec gate; inspect the staged diff for scope and artifact-size compliance.
2. Commit all successor evidence and required benchrec/resume metadata locally, push the final append-only checkpoint, and return the commit SHA and confirmed-but-unverified outcome to the parent. Do not open a PR or push the research branch.

## Runs in flight

No process, experiment, benchmark, cloud job, or paid resource is in flight. Historical, fresh, A/A, and replay stages are complete. Analysis defects (applicability-skip joins), the replay expected-count correction, and report-only cold-denominator/curve-label corrections are documented in the durable notes; raw evidence was not rewritten. The only failed setup commands were `scripts/checkpoint.sh init` refusing the already tracked old resume file and an initial seed-generation call using unavailable `secrets.getrandbits`; the corrected `secrets.randbits` call froze the seed above. Neither produced an experimental outcome.

## Stop and success conditions

Stop after the unchanged replay and every applicable fresh/A/A/replay cell has a retained outcome, all scalar checks and accounting boundaries are reported, all required artifacts and benchrec/hardware records are committed locally, and a final checkpoint is pushed. Any incorrect scalar blocks confirmation. A timeout/OOM remains a failure/censored row and is never a mathematical nonexistence proof or zero cost. Do not silently reduce the 26-curve/five-target panel. Stop before tuning regardless of outcome. If infrastructure blocks execution, preserve the exact blocker, partial evidence, and next command; do not claim completion.
