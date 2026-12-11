# Pre-outcome amendment — 2026-12-10

This amendment was made before any lane-6 small-control or full S59 experiment run. It does not alter a curve, class sample, seed, arm definition, or acceptance criterion.

## Cohort-count repair

The copied Rust `load_cases` rejected any full panel whose development count was not 64 and holdout count was not 32. The frozen source manifest and config specify those values **per replicate**, while the frozen derived-seed file contains development replicates 1,2,3 (64 cases each), holdout replicates 101,102 (32 each), and replay replicate 201 (one case). The original full-panel guard would therefore abort after reading 192/64/1 logical cases. The lane-local guard now requires exactly 192 development, 64 holdout, and one replay case. Arm summaries are separated by replicate. Duplicate logical stream identities and duplicate seed values are rejected before evaluation. No case is added, removed, reordered, or rerolled.

The input file `inputs/selected-seeds.json` is a lossless filter of the original derived-seed JSONL to lane 5 and streams 2,3,4, which are the only rows the copied loader consumes. All six fields used by that loader are preserved verbatim in a compact JSON array. The encoding was changed before outcomes because artifact-store credentials are unavailable (`NoCredentials`); the 131,603-byte JSON fixture remains below the repository's 1-MiB non-code threshold. The original file's SHA-256 and the filtered file's SHA-256 are pinned separately.

## Accounting instrumentation

The copied implementation already computed selected/uniform/randomized/A/A sections, signed support, categories, split sums, and targeted sparse rank. Before outcomes, lane 6 added:

- separate evaluation and witness-recovery outer-operation counters and diagnostic wall time;
- explicit rejected-divisor counters (the construction admits every returned effective divisor; errors still abort);
- matrix-build and linear-algebra counters/timing;
- support-incidence rank alongside the target-bearing relation rank, to reveal fresh-target-column tautologies;
- small-control setup/target/rank/cost records and negation-parity guards;
- S59 per-cohort inversion checks, negation-pair/closure records, and cost-conservation guards;
- deterministic full-panel replay requirements.

`RadicalRootCtx` and `residual_walk::sqrt_mod` expose no internal operation counters. This remains an explicit complete-operation-total obstruction; root calls and phase wall time are retained, and no missing cost is set to zero.

## Seed-law receipt

The original manifest pins SHA-256 child-stream derivation. The copied arm code additionally uses standard SplitMix64 directly from each frozen `seed_u64` to produce two `(u,v)` coordinates modulo `p`. `inputs/lane6-seed-manifest.json` records that implementation-level PRNG and its exact constants before outcomes. Target scalar construction remains evaluator-side fixture generation; the selected arm receives coordinates only.

## Build-only feature reduction

The crypto dependency is used with `default-features=false` to avoid unrelated AWS/Redis/native default components. `prime_radical_root` and `residual_walk` are unconditional modules in the pinned checkout. The first release attempt with thin LTO and one codegen unit was killed by SIGKILL after the development check passed; its log is retained in `evidence/build-release-sigkill.txt`. A second optimized attempt using Cargo's default non-LTO codegen and `CARGO_BUILD_JOBS=1` was also SIGKILLed in the same large crypto crate; its log is `evidence/build-release-nonlto-sigkill.txt`. The panel therefore uses the development profile that already passed `cargo check` and strict Clippy, with one build job. A subsequent debug build with debuginfo and incremental compilation was also SIGKILLed; disabling those features then reached a disk-quota error after the lane's temporary target grew to 9.7 GiB. The target was cleaned and moved from tmpfs to `/home/adamburan/.cache/prime-field-lane6-target` on the larger root filesystem, with debuginfo 0, incremental 0, opt-level 0, and one job. Exact resource evidence is in `evidence/resource-limits.txt` and the three SIGKILL logs. These build/storage changes alter neither selected-section arithmetic nor frozen inputs, and every arm uses the same binary. Wall time remains non-scientific; dependency and binary hashes are retained in the run receipt.
