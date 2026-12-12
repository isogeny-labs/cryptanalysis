# Post-censored diagnostic amendment — reference follow-up and progress

The original N1 command was terminated after benchrec recorded 7,525.585 seconds (child exit `-15`), exceeding the frozen 7,200-second native-pair envelope. It wrote no `native-cell.json`, certificate, native meter snapshot or same-target rho result. The native total is therefore unknown, not zero. The original log, exit and benchrec command are retained.

Before any follow-up outcome, this amendment authorizes only:

1. A `--rho-only` execution of the same repaired runner, producing `evidence/rho-only.json`. It invokes the identical target, native Curve adapter, `NegationClasses`, `RhoWalk::negation()`, `WalkPolicy::v2()` and rho seed 2026121101. It is explicitly a reference-only follow-up, not a complete native/rho cell.
2. If attempted, a forced-native diagnostic retry may add only deterministic `eprintln!` progress after each successful forced count (`forced_count`, `recursive_calls`, cumulative `meter_steps`, and exact count). No algorithm, parameters, target, seeds or cost weights change. A retry must use an external `timeout 1800s`, is diagnostic/censored unless every original acceptance condition completes, and cannot be called a fallback or a source-admitted run.

The original two-hour attempt remains censored and is not rewritten. The runner's rho-only branch and the patch's logging-only change are pinned in `FREEZE-DIAGNOSTIC.sha256` before execution. No independent performance replicate, native-width run, practical claim or new source regime is introduced.
