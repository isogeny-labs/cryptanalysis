# Resume: cryptanalysis @ research/prime-field-lane4-six-term-20261211

## Goal

Implement lane 4's exact successor discriminator in the existing Rust example: a circuit-aware `(D2,G,w)` blocked target-intersection operator with no cubic triple eliminant, quartic pair grid, or small-x filter. Require sub-cubic largest resident object, exact-miss work below `B*C(B,3)` under the frozen signed/all-positive accounting, complete fresh witness-set equality, and the existing descriptor/scalar or natural special-collision gates. Charge setup, output, rank and verification. Deliver `research_notes/prime_field_relation_next_20261211/six_term.md` and `research/prime_field_relation_next_20261211/six_term/REPORT.md`, SVG and PDF. Commit locally only; no docs/ACTIVE edit, PR, research push, PCC claim or paid cloud. All results are `[pcc:unverified]`.

## Lead / hypothesis

The compact pair circuit can support an exact blocked hash intersection with `c=ceil(sqrt(B))`, `Theta(B^(5/2))` resident triple state and `Theta(B^(7/2))` all-positive target probes. This may pass the relaxed lane-4 probe/object gates but is not the original `O~(B^2)` target-work route. Signed B8/B9 controls are predicted to fail the deliberately unscaled probe bound. Complete predictions and falsifiers are frozen in `research/prime_field_relation_next_20261211/six_term/PREDICTIONS.md`.

## Spec

Frozen protocol: `research/prime_field_relation_next_20261211/six_term/PROTOCOL.md`. Inputs: `INPUTS.json`; seed law and explicit streams: `SEED_MANIFEST.json` in the same directory. Integrated parent: `4243f4d4080ea2eba3ee2d27eeb45791501ba3df`. Implementation target: `suite/examples/prime_coordinate_locator_lane4.rs`, preserving the old default lane-4 mode and adding a `--six-term` successor mode. Fresh exhaustive controls are F101/B9 and generated 12-bit curve seed `0x4c06000000000011`/B8. Natural seeds are `0x4c06000000000001..03`, B12/20/28, eight residuals per cell; the special stream is fresh and unselected. No outcome has been run at freeze time.

## State

Protocol, predictions, inputs and seed manifest are frozen before outcomes. Conductor `conductor_check_conflicts` returned `allow` for only the successor scopes. `coord_start_work(attach_to=T-173)` was attempted three times with successor-only scopes and returned internal 500 errors; no valid lease is claimed. Research-kb revision `d47bbc4827ae4884b5df841f6110b2f2` was queried with positive and negative forms; December primary sources were read directly. The sibling lead-atlas script is vault-filtered and failed as non-UTF-8 Python, so no atlas result is claimed. No experiment, benchmark or replay has started. No run is in flight.

## Next steps

1. Commit the frozen pre-outcome files locally and push an append-only checkpoint with `scripts/checkpoint.sh push`; do not push the research branch.
2. Implement `circuit_blocked` and streaming RREF analysis in Rust, add unit controls, and run `cargo test --release --manifest-path suite/Cargo.toml --example prime_coordinate_locator_lane4` plus scoped Clippy.
3. Run `cargo run --release --manifest-path suite/Cargo.toml --example prime_coordinate_locator_lane4 -- --six-term --out research/prime_field_relation_next_20261211/six_term/raw.jsonl`, inspect every guard, then replay to `raw_replay.jsonl` and compare bytes. This is an operation-count experiment, not a benchmark; no benchrec record is opened unless a separate timing benchmark is added.
4. Write notes, source-linked REPORT.md, editable SVG and combined PDF, include negative/inconclusive cells and the proof map/no-new-theorem statement, commit locally, checkpoint again, and return SHA/outcome/next action to the parent.

## Runs in flight

None. No cloud instance, paid job, background process or benchmark record exists. The worktree is `/home/adamburan/work/wt-prime-field-lane4-six-term-20261211`; branch is `research/prime-field-lane4-six-term-20261211`.

## Stop and success conditions

Stop after every frozen cell and replay completes with guards checked, all negative/inconclusive findings and full cost accounting reported, required notes/SVG/PDF committed locally, and a final checkpoint pushed. A witness mismatch is an implementation failure, not an algorithmic negative. Signed probe-gate failures remain failures; no sign normalization or small-x substitution is allowed. Passing the relaxed blocked-intersection gates does not establish the original near-quadratic target, an end-to-end improvement, a wall-time speedup or a rho comparison. If a concrete resource/dependency blocker prevents completion, preserve partial evidence and the exact next command rather than narrowing the frozen panel.
