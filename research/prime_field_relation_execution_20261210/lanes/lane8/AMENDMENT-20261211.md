# Pre-outcome amendment: Bochum cache disk failure and F2B retry

Date: 2026-12-11, before any Bochum Lean build or axiom outcome.

## Preserved failure

F2 stopped during `lake exe cache get` with exit 1. Git failed to clone Mathlib with `fatal: write error: Disk quota exceeded`; `lake build` was never launched and no `F2-bochum-lake-build` log or exit file exists. The raw cache log and exit status are retained unchanged.

## Focused remedy

The failure was storage-only. The lane's disposable `/tmp/opencode/lane8-crypto` historical source clone occupied 15 GB and is no longer needed: its exact revision, spec hash and source manifest are already committed under `evidence/freeze/`, and the report/notes contain the inspected adapter findings. Delete only that agent-created disposable clone, then retry the same frozen F2 commands as F2B with new raw filenames. Do not alter the Bochum source, toolchain, predictions, acceptance criteria or any native cell.

F2B must preserve the F2 failure and record its own cache/build exits and axiom output. If F2B fails, retain that failure rather than retrying unchanged. No fallback-only native cell, production target, paid cloud, PCC claim, PR or research-branch push is introduced.
