# Accounting amendment after the initial successor run

Date: 2026-12-11. The frozen inputs, seeds, block rule, predictions and
acceptance criteria are unchanged.

The initial run is preserved as `raw_initial.jsonl` with its stdout/stderr. It
established the first observed outcomes, including exact fresh-control set
equality and the signed B8 exact-miss probe failure. Before the final run, the
implementation accounting was tightened without changing the mathematical
operator:

- output sorting comparisons and deduplication scans are counted explicitly;
- `charged_target_work` sums circuit emissions, target probes, candidate
  checks, witness verification and output canonicalization, and is tested
  against the same unscaled exact-miss bound separately from the probe-only
  diagnostic;
- streaming RREF records modular inversions in addition to field operations;
- target, special-collision and final scalar replays are counted for both the
  u64 and BigUint paths;
- natural-cell equality also compares the detected special collision.

The initial run is not silently rewritten. The final run writes `raw.jsonl`
and its replay writes `raw_replay.jsonl`; all remain `[pcc:unverified]`.
