# Pre-outcome amendment: available C compiler

**Date:** 2026-12-11, before target generation, compilation, or measured outcomes.

The frozen protocol named Clang with `-O3 -Wall -Wextra -Werror -pthread`. The replay host has no `clang` executable (`clang: command not found`). The only change is to use the available GCC 15.2.0 (`gcc (Ubuntu 15.2.0-16ubuntu1) 15.2.0`) with the same flags and `-lm`; the C library remains CMake Release with floating-point contraction disabled by its frozen configuration.

No curve, target, seed, schedule, algorithm, timeout, worker, memory, accounting, prediction, or acceptance criterion changes. The compiler and executable hashes are recorded in every run receipt. This is an infrastructure adaptation, not tuning. All results remain `[pcc:unverified]`.

The same pre-outcome amendment corrects the hardware wording: `nvidia-smi` exposes an RTX PRO 4500 and an RTX PRO 6000, so the protocol now requires GPU inventory and explicit CPU-only status rather than GPU absence. Neither device is used; no GPU measurement or claim is added.

Before timing, source inspection also established that the unchanged historical JSONL omits target coordinates and recovered scalars. H1 is therefore stated accurately: the unchanged run checks embedded assertions, while independent coordinate-only scalar replay is an F1 requirement on the fresh harness. No correctness requirement is dropped from the fresh comparison; the historical artifact's missing evidence is exposed instead of being claimed as independent verification.

## Post-outcome CI formatting repair, 2026-12-12

After PR #2592 became ready, its changed-lines clang-format gate requested formatting-only edits to `src/track26_replay.c`. The frozen source SHA-256 remains `a651d1a1941f80cf691613e3f03203e802c7a69f3913f6c503303c0f1cd35211`; the formatted source is `5bc28adb2ffa31437bdef255afd06bb6bae9fef85e9a95195977d1330bf5caaf`. No token, algorithm, input, schedule, seed, counter, or acceptance rule changed intentionally. `clang-format --dry-run --Werror` and GCC `-O3 -Wall -Wextra -Werror -pthread -fsyntax-only` pass. Historical receipts and all measured outcomes remain unchanged and `[pcc:unverified]`.
