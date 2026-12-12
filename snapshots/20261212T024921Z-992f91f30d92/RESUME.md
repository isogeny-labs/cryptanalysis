# Reproducible algebra experiment integration

## Goal
Verify the four completed follow-ups from a clean committed tree and publish them to draft PR #2622.

## Lead / hypothesis
A pinned verifier should regenerate the frozen corpus and reproduce the exact aggregate outputs without any old raw artifacts.

## Spec
Use experiments/walk-free-algebra/verify.sh and REPLAY.sha256. The four reports are linked from FOLLOWUP.md. No new timing controls are part of this verifier.

## State
Commit 992f91f introduces the verifier and passes its source-format check. Individual runs passed fourteen Rust and seven Python tests before integration, and exact digests are recorded.

## Next steps
Extract the two relevant directories with git archive and run the verifier there. Check both SHA-256 pins and the clean diff, then publish the tested source and update the draft PR description.

## Runs in flight
No run in flight. Retain the clean-run files in /workspace/scratch/walk-free-rust-evidence/verification.

## Stop and success conditions
Exact recovery from committed files, both hashes validated, tests and lints passed, and the draft PR shows the verified head.
