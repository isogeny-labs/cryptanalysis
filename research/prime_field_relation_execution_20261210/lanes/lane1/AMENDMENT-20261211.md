# Lane 1 pre-rerun amendment — 2026-12-11

## Preserved first attempt

The first scientific attempt used bench record `benchmarks/records/20261211T0706Z-prime-split-graph-lane1.json` and raw file `lane1-results-r1-invalid.json`. It completed all four cell drivers but returned `invalid_or_incomplete`: every cell stopped at `RREF recovery relation consistency failed`, and all 26 saved-basis extraction tests were `extraction_undetermined` because the first extractor had no linear triangular elimination. The record is closed `invalid`; its raw output is retained unchanged. No historical record or acceptance criterion was rewritten.

## Implementation corrections before the next run

- Add exact linear triangular elimination for saved DRL bases, including back-substitution, so a linear polynomial no longer falls through to a forbidden coordinate assignment search.
- Preserve coefficients during polynomial substitution. Monic normalization is valid for a whole ideal generator but not for an individual term or for the back-substitution quotient.
- Add unit controls for the saved F127-style triangle, coefficient preservation, full and per-target rank recovery, and the `(++)`/`(--)` shared-product branch selection.
- Check recovered logarithms only when RREF actually has full rank. A rank-deficient system retains its group-replayed witnesses and matrix-consistency result; it never substitutes unit coefficients as though they were recovered logarithms.
- Add relation context to any remaining RREF consistency error. No correctness gate is relaxed and no failed case is converted into a success.

The original protocol's mathematical model, populations, predictions, operation accounting and decision rules remain unchanged. The first rerun wrote `lane1-results-r2.json` and used a new bench record; the first output remains immutable.

## Preserved second attempt and r3 corrections

The r2 bench record is `benchmarks/records/20261211T1841Z-prime-split-graph-lane1-r2.json`, closed `invalid` and committed at 41813c537ef3809d2389a0afa93a3eef9970f269. All 26 historical cap extractions completed, but the main panel was not accepted: toy dense inputs omitted the oriented interpolant, some dense DRL bases had no univariate generator, and zero-slope dense witnesses were counted twice. The 7,776,081-byte receipt is represented by `lane1-results-r2-summary.json` and 62 deterministic compressed shards under `evidence/`; no failure was discarded.

Before r3, the implementation: (1) supplies the dense arm with the same oriented interpolant carried by its secant branches; (2) adds an exact FGLM-style quotient-staircase multiplication projection with a 256-standard-monomial cap, Faddeev–LeVerrier characteristic polynomial, explicit Cayley–Hamilton annihilation check, and the same deterministic rational root splitter; and (3) tests a zero slope only once. These are completeness/correctness fixes, not a changed acceptance rule. The next output is `lane1-results-r3.json` under a new bench record.

## Credential-free raw retention

`tools/artifacts/artifacts.py push` failed before upload with AWS `NoCredentials`. No remote object was created and no credential was written to the tree. For the rerun, the complete raw JSON will be serialized into deterministic compressed JSON shards, each below 64 KiB, plus a small summary and SHA-256 index. Those shards and the summary will be committed with the new bench record, which is the benchrec-supported in-Git raw-retention route. Each run uses a distinct `<summary-stem>-evidence/` directory, so r3 cannot overwrite the preserved r2 `evidence/` files. The unsharded receipt will also remain in the checkpoint where size permits. No S3 upload or S3-backed availability is claimed.

## Scope

Two summands only. Higher arity and the Boolean-offset successor remain out of scope. No paid cloud, PCC claim, PR, task-branch push, canonical scoreboard change, or historical-cap status rewrite is authorized by this amendment.
