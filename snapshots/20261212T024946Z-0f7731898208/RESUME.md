# Resume: cryptanalysis @ research/prime-field-pqnd-next-20261211

## Goal

Run the exact lane-5 successor discriminator on the same frozen 576-target jet/random fixtures: prescribed-target projective Stern (`p=1`, `ell=2`, exact full cross-list) and PQND partial pivot reuse, with exhaustive, original PQND, and same-schedule Gray fresh controls. Charge lower-weight certification, field arithmetic, RREF, collision lists, logical memory, PRNG, failed candidates, and final checks. Run the pre-frozen fresh larger-B holdout only if a correct candidate improves fully exposed W over original PQND on both arms at every main largest-B cell. Deliver local Rust code, notes, REPORT.md, SVG, PDF, raw evidence, benchrec record, and a local commit. No docs/ACTIVE.md edit, PR, research-branch push, PCC claim, paid cloud, or asymptotic/poly(B) claim. All results are `[pcc:unverified]`.

## Lead / hypothesis

Lane 5 established only a finite enumeration-level PQND gain and detected no jet-specific separation. Projective Stern collisions may reduce systematic-set count but list/RREF/PRNG costs can erase it. Pivot reuse should reduce arithmetic against identical-schedule Gray fresh PQND, but the changed schedule and transform storage may prevent a net gain over original affine PQND. Exact falsification gates and holdout rule are frozen in `research/prime_field_relation_next_20261211/pqnd/PREDICTIONS.md`.

## Spec

Protocol: `research/prime_field_relation_next_20261211/pqnd/PROTOCOL.md`, SHA-256 `cd03475d310bd5946fc50cef1983aec12df3c94843df35c1676c2605832fddd0`. Predictions: `PREDICTIONS.md`, SHA-256 `c3897c8e0c7ea85552eb737ff125f461443f4742aa26882b66bc8d3c5a5bb680`. Seed manifest: `SEED_MANIFEST.json`, SHA-256 `9236389d2b19839a0f7303052b39af3fb84d9b2210c268a12801833348c4bfe0`. Protocol-freeze local commit: `0f7731898`. Pre-outcome schedule repair: `research/prime_field_relation_next_20261211/pqnd/AMENDMENT-20261211.md`, SHA-256 `1b866f86f7c067326226b4e51f0c130a0ddece496626f793e29c73e896153fe0`, replacing the invalid recursive Gray sketch with Knuth/Sage R3--R5 and removing the reverse draw before any panel outcome. Base: `4243f4d40`. Restore lane-5 large raw files from producer commit `59f8631b602e532eb79caf5d1dc645e6986c677b` using the commands in lane-5 `REPORT.md` and the successor protocol; expected hashes are pinned in the successor seed manifest. Rust module: `suite/src/cryptanalysis/frobenius_stickelberger_decoder.rs`; successor CLI: `suite/src/bin/lane5_pqnd_next.rs`.

## State

Protocol, predictions, seed manifest, and initial notes are committed locally. All four parent raw files are restored and hash-match. Rust successor algorithms, CLI, environment manifest, and two checked Lean projective-normalization lemmas are implemented but not yet committed. The first module build compiled the withdrawn recursive Gray schedule and failed its n=5,k=2 single-swap control; the pre-outcome amendment and Knuth/Sage switch implementation repair it, with a focused rerun in flight. The unique successor decoder control and ten other module tests passed in that development run. No main panel outcome has been observed and no holdout fixture has been generated. Conductor conflict checks returned `allow`; `coord_start_work(attach_to="T-173")` returned an internal error, so no lease is claimed. Research-kb revision `d47bbc4827ae4884b5df841f6110b2f2` was queried with positive/negative forms; MAGE source `source:c34499af1a0dec9393a9e8c664d7702d` and the projective Stern primary paper were read. Current source implementation and all experimental results remain pending.

## Next steps

1. Restore and hash-check the four lane-5 raw files into the successor evidence workspace; keep large uncompressed data out of Git and retain compressed/digest-pinned outputs.
2. Implement the frozen algorithms and accounting in Rust, including revolving-door one-swap controls, exact Stern zero-key handling/fallback, witness/rank checks, and representative replay. Add feasible Lean collision-normalization lemmas and a proof map; do not claim full decoder formalization.
3. Run `cargo build --release --bin ca-icx`, `cargo test --release --lib frobenius_stickelberger_decoder`, the required clippy gate, and successor CLI controls. Generate successor derived seeds before decoding and freeze source/input hashes.
4. Run the main panel through `python3 tools/benchrec.py run <record> -- ...`; inspect all raw outputs. Apply the frozen holdout gate literally. Generate only the qualifying pre-frozen holdout, if any, and run it through a separate benchrec record.
5. Write final `research_notes/prime_field_relation_next_20261211/pqnd.md` and `research/prime_field_relation_next_20261211/pqnd/REPORT.md`, SVG, and combined PDF with negative/inconclusive rows, Lean proof map, exact commands, raw hashes, and limitations. Close benchrec records, commit locally, push a final checkpoint, and return SHA/outcome/next action to the parent.

## Runs in flight

Local release builds/tests are in flight on wrx90 with `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/home/adamburan/.cache/prime-field-pqnd-next-target`: PID 2083190 builds `ca-icx` and `lane5_pqnd_next` (its initial 120-second background timeout may require a longer retry); PID 2083851 runs the full module tests with a 20-minute allowance after PID 2071085 was SIGTERMED by the shorter harness timeout. Focused revolving-door and CLI checks passed. Logs are retained under the successor `evidence/` directory and harness output directory. No experiment panel, cloud job, or larger-B run is in flight. No larger-B run is authorized unless the main gate passes. The measured command and output paths will be recorded here before launch and in the benchrec record.

## Stop and success conditions

Stop after all 576 main targets and representative replays complete, or preserve explicit failures/censoring without narrowing the panel. Interpret costs only if all decoder witnesses and ranks match and original PQND reproduces frozen field counts. Run and stop after the frozen holdout only when its gate is met. A failed arithmetic guard invalidates interpretation until fixed and rerun on identical fixtures. Negative and inconclusive results remain evidence. No finite outcome establishes poly(B), asymptotic separation, wall-time speedup, natural relation yield, or Pollard-rho improvement. Finish only after required notes/report/SVG/PDF/raw evidence/bench records are committed locally and a final checkpoint is pushed; otherwise report the exact blocker and next action.
