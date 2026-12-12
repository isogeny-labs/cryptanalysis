# Frozen predictions and falsifiers

Frozen before successor outcomes on 2026-12-11. All predictions and outcomes
are `[pcc:unverified]`.

- **P1 — completeness:** `circuit_blocked` returns exactly the generic and
  direct-enumeration witness sets on both fresh exhaustive controls. Any
  mismatch is an implementation failure and invalidates the affected cell. `[pcc:unverified]`
- **P2 — relaxed exact-miss probe bound:** with `c=ceil(sqrt(B))`, an
  all-positive exact miss uses `c*C(B,3)` target probes, strictly below
  `B*C(B,3)` for every frozen natural/rank B. The signed exhaustive cells use
  `8*c*C(B,3)` probes; at B8/B9 they are predicted to fail the deliberately
  unscaled `B*C(B,3)` comparison. This failure is reported, not normalized
  away.
- **P3 — resident state:** the pair inventory is `Theta(B^2)` and the maximum
  block has `ceil(N/c)=Theta(B^(5/2))` triples. No cubic eliminant or quartic
  pair grid is materialized. Output and streaming-rank storage are separately
  measured; an excess is a gate failure.
- **P4 — not the original near-quadratic route:** blocked regeneration gives
  `Theta(B^(7/2))` all-positive target probes, not `O~(B^2)`. Even a clean
  relaxed-gate result does not establish the M61 target-intersection goal,
  an end-to-end improvement, or a rho comparison.
- **P5 — rank equivalence:** because the witness sets are equal, the
  three-descriptor and actual-matrix scalar decisions should match generic on
  every shared residual stream. One/two rank prefixes remain target-ambiguous;
  the third prefix is accepted only if the actual matrix and both coordinate
  scalar replays pass.
- **P6 — natural/special outcomes are not preselected:** fresh natural cells
  may have zero rows or fail scalar uniqueness. The fresh special stream may
  contain no eligible collision; that is inconclusive and no seed is rerolled.
- **P7 — replay:** a second deterministic run has byte-identical mathematical
  JSONL. This tests repeatability only, not independence or PCC verification.
