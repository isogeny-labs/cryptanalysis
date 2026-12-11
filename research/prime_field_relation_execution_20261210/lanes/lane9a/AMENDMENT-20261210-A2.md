# Amendment A2: retain candidate diagnostics after a completed negative selection

Date: 2026-12-10, after run 1 and before any relation outcome rows existed.

Run 1 built successfully and exited with the exact error `no prime source field
met the frozen rule` (`run1.log`). The driver had already scanned the frozen
range but discarded its candidate table on this error path, so the failure could
not be diagnosed from retained evidence. A2 changes only that error path: write
`results-selection-failure.json` containing the candidate table and error status
before returning the same error. It does not change the curve, points, range, selection rule,
primality/order routines, or any prediction. The run-1 failure remains a valid
negative selection outcome and is not overwritten; the A2 diagnostic rerun is a
new record.

**Status:** superseded before execution by A3's wider required panel. No A2
diagnostic run was made and no A2 output is claimed.
