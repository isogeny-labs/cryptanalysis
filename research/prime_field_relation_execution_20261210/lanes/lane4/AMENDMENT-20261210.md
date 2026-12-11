# Pre-outcome amendment, 2026-12-10

Before any unit-test or experiment outcome was inspected, two reproducibility
issues were corrected:

1. `SEED_MANIFEST.json` now states the exact padded low u64
   `0x0000202612100004` and that `derived_seed` is the first
   `SplitMix64_next` output (including the gamma addition), matching the Rust
   implementation. The earlier prose omitted the gamma addition and misstated
   the nonzero suffix length. No seed value or workload changed.
2. Raw output will retain one SHA-256 digest over each arm's ordered
   per-residual witness-set digests rather than printing every digest. This is
   output aggregation only, intended to keep the raw JSONL below the
   repository's 64 KiB data-file threshold; witness sets and all comparisons
   are unchanged.

No experiment had run when this amendment was written. The frozen curves,
base sizes, residuals, arms, controls, predictions and acceptance gates are
unchanged.
