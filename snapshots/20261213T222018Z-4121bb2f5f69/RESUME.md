# Resume: research/s4-threshold-20261213, PR #2779
## Goal
Determine the first and optimal multiplier degrees on all six coefficient grids.
## Lead / hypothesis
Grid remainders from #2778 should predict exact regularity without the full affine expansion.
## Spec
suite/research/s4_threshold_20261213/protocol.txt pins all inputs and checks.
## State
All 42 profiles and thresholds in results.csv and thresholds.csv. Redundant rebuild stopped after severe IO pressure. Replay with the original /tmp/T692test binary after source and input checks.
## Next steps
From suite/research/s4_threshold_20261213 compile with exp build -- rustc --edition=2021 -O -C overflow-checks=yes --test main.rs -o /tmp/T692test and run exp compute -- /tmp/T692test --exact threshold_profiles --nocapture after checkpoint gate.
## Runs in flight
No detached jobs. Synchronous test in this session uses /tmp/T692out.
## Stop and success conditions
All 42 degree cases match baseline and independent span ranks. Stop and diagnose mismatches. Report all rows and storage.
