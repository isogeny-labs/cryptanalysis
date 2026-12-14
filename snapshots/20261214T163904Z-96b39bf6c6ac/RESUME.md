# Resume: cryptanalysis @ research/prime-weak-class-instruments-20261214

## Goal
Answer the frozen question of PR #2883: can any coordinate statistic computed from at most
`T` sampled points separate anomalous, small-trace or supersingular prime-field curves from
ordinary ones with useful power at 16-18 bits, and how does the detectable effect scale with
`T` and `p`? It matters because the lab's structure instruments ("no signal" rows) have
never been calibrated against curves whose ECDLP is actually easy, so their null results have
had no measured dynamic range.

## Lead / hypothesis
`crypto-autoresearcher:knowledge/leads/ecdlp/exotic/LEAD-EXO-weak-class-instrument-calibration.yaml`
(research-kb `source:cd7d59f24a01b474392467035036f2a1`). Its `next_action` closes the
2026-11-04 round (36 curves per class, `p <= 2^14`, no detection, minimum detectable shift
about 0.13 in `u` at 50% power) and leaves open exactly one step: "a larger-p calibration with
a non-saturated QTT size, and natural weak classes ... at more curves per class". This run is
that step at 16-18 bits with 200 curves per class.
H1 (opens the lead): some instrument separates class `A`/`K1`/`S` from `O` at Holm p < 0.01.
H0 (expected): blind, with the deliverable being the measured sensitivity `delta_min(T, p)`.
Kill criterion for the run itself: the planted positive control fails, which makes any
blindness verdict meaningless.

## Spec
- Protocol: `research/prime_field_weak_class_instruments_20261214/PROTOCOL.md` (frozen
  2026-12-14 before any measurement; amendments only as a dated `AMENDMENT-*.md`).
- Predictions: `research/prime_field_weak_class_instruments_20261214/PREDICTIONS.md` (P1-P7).
- Seeds: `research/prime_field_weak_class_instruments_20261214/SEEDS.json`, schema
  `experiment-seeds/v1`, PRNG splitmix64 v1, root
  `037fdf140894c0a88710f3d3d30d19542cd74fc8420080cfe4c271613c6b904a` = SHA-256 of the
  committed pre-image string in that file. Streams: curve, factor_base, targets, plant,
  instrument, rho, null_permutations.
- Frozen primes: `PRIMES.json` (24 primes, 8 per bit size at 16, 17, 18 bits), also copied
  into `SEEDS.json.instances`.
- Frozen curves: `INSTANCES.json` (3600 target: 6 classes x 200 per bit size), written by
  `weakclass freeze-curves`; its `panel_digest_sha256` is the guard that `measure` checks.
- Reference arms: matched same-target negation-map Pollard rho in the same binary
  (`weakclass rho-reference`), and the 2026-11-04 crypto-autoresearcher reports named above.
- Implementation: `research/prime_field_weak_class_instruments_20261214/native/weakclass`,
  Rust, zero dependencies, single threaded.

## State
- Protocol, predictions and seeds frozen and committed; `PRIMES.json` frozen (sha256 prefix
  `d8b5f2077313af88`).
- Rust crate complete: 26 unit tests pass under `--release`, `cargo clippy --release
  --all-targets -- -D warnings` is clean. `weakclass selftest` passes (it re-derives
  `#E(F_p) = p + 1 + sum_x chi(x^3 + a x + b)` and checks it against the BSGS order at
  p = 1009, 65537, 262139).
- No instrument reading has been taken yet. No outcome statistic exists.

## Next steps
All commands run from `/home/adamburan/work/wt-prime-weak-class-instruments-20261214`,
pinned with `taskset -c 12` (never CPUs 0-3 or 32-35), one thread, < 4 GB RSS.
1. `taskset -c 12 ./research/prime_field_weak_class_instruments_20261214/native/weakclass/target/release/weakclass freeze-curves --out research/prime_field_weak_class_instruments_20261214`
   then commit `INSTANCES.json` and record its `panel_digest_sha256`.
2. `taskset -c 12 .../weakclass measure --out research/prime_field_weak_class_instruments_20261214 --expect-digest <panel_digest_sha256>`
   -> `cells.csv`, `power.csv`, `per-curve-readings.jsonl`, `results-summary.json`, `REPORT.svg`.
3. `taskset -c 12 .../weakclass rho-reference --out research/prime_field_weak_class_instruments_20261214`
   -> `rho-reference.json`.
4. Lean: `cd research/prime_field_weak_class_instruments_20261214/lean && lake build` plus a
   `#print axioms` receipt into `lean/lean-receipt.json`.
5. `REPORT.md` + `REPORT.pdf`; push `per-curve-readings.jsonl` to the `isogeny-labs/artifacts`
   store (S3 is not to be relied on, owner 2026-12-14) with
   `ARTIFACTS_REMOTE=file://$HOME/work/artifacts/store python3 tools/artifacts/artifacts.py push ...`.
6. Session log entry, push, `gh pr ready 2883`, `gh pr merge 2883 --auto --merge`, then track.

## Runs in flight
none.

## Stop and success conditions
- Positive: Holm-corrected p < 0.01 for class `A`, `K1` or `S` versus `O`, with that cell's
  A/A control non-significant and the positive control detected at that `T`.
- Negative-for-this-protocol: no natural-class detection, A/A clean, positive control
  detected; publish `delta_min(T, b)`.
- Obstructed: the positive control is not detected at the largest swept `delta` and `T`.
- Stop: the grid completes, or 6 h wall clock, or peak RSS above 3.5 GB.
- Budget: single thread on CPU 12, no cloud, no GPU.

## Open questions
- Whether 25 supersingular (`t = 0`) and 25 anomalous (`t = 1`) curves exist per prime with
  `j != 0, 1728` and largest prime factor of `N` at least `2^ceil(b/2)`; a short class is a
  censored cell and is reported, never topped up from another prime.
- Whether the MNT embedding-degree-3/4/6 cell of the original lead can be added later; it
  needs a Pell-family prime, so it is outside this frozen question (`A`, `K1` give `k = 1`,
  `S` gives `k = 2`, so MOV-weak classes are represented).
- No `PCC-*` id is minted: there is no coordinate-input scalar evaluator over all nonzero
  scalars on a 10-bit control curve, so under the Coordinate-Input Gate every number is
  `[pcc:unverified]`.
