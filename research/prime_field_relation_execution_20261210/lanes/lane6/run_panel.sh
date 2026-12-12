#!/usr/bin/env bash
# Frozen lane-6 runner. Run after the protocol commit and checkpoint gate.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
LANE="$ROOT/research/prime_field_relation_execution_20261210/lanes/lane6"
cd "$LANE"
"$ROOT/scripts/checkpoint.sh" gate
export CARGO_TARGET_DIR=/home/adamburan/.cache/prime-field-lane6-target
export CARGO_BUILD_JOBS=1
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_DEV_OPT_LEVEL=0
BIN="$CARGO_TARGET_DIR/debug/prime-field-relation-lane6"
mkdir -p evidence
python3 hardware_manifest.py
cargo test --no-default-features 2>&1 | tee evidence/cargo-test.txt
/usr/bin/time -v -o evidence/small.time.txt "$BIN" evidence/small.json 2>&1 | tee evidence/small.stdout.txt
set +e
timeout 1700 bash -c '
  set -euo pipefail
  BIN="$1"
  /usr/bin/time -v -o evidence/s59-run1.time.txt "$BIN" --s59 inputs/selected-seeds.json evidence/s59.json 2>&1 | tee evidence/s59-run1.stdout.txt
  /usr/bin/time -v -o evidence/s59-replay.time.txt "$BIN" --s59 inputs/selected-seeds.json evidence/s59-replay.json 2>&1 | tee evidence/s59-replay.stdout.txt
' _ "$BIN"
STATUS=$?
set -e
printf 'full_panel_and_replay_exit=%s\n' "$STATUS" | tee evidence/run-status.txt
if [ "$STATUS" -ne 0 ]; then
  exit "$STATUS"
fi
python3 analyze.py --small evidence/small.json --s59 evidence/s59.json --replay evidence/s59-replay.json --outdir .
python3 validate_structure.py
sha256sum Cargo.toml Cargo.lock src/main.rs inputs/* evidence/hardware.json evidence/input-validation.json evidence/cargo-test.txt evidence/small.json evidence/small.time.txt evidence/small.stdout.txt evidence/s59.json evidence/s59-replay.json evidence/s59-run1.time.txt evidence/s59-run1.stdout.txt evidence/s59-replay.time.txt evidence/s59-replay.stdout.txt evidence/run-status.txt evidence/validation.json evidence/analysis-correction.txt validate_structure.py summary.json analysis.md lane6.svg > evidence/SHA256SUMS.txt
