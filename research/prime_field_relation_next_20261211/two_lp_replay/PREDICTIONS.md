# Preregistered predictions and falsification criteria

All predictions and resulting observations are `[pcc:unverified]`. These were frozen with `PROTOCOL.md` before target generation or measured execution.

## Historical unchanged-source replay

- **H1 (correctness):** every completed original row finishes its embedded on-curve assertions. The unchanged historical JSONL omits target coordinates and recovered scalars, so those rows alone cannot supply independent coordinate-only replay; that independent check is required from the fresh harness in F1. Any original assertion failure or fresh incorrect recovered scalar blocks confirmation.
- **H2 (coverage):** the unchanged engine emits the original 88-row applicability pattern through 42 bits: 0-LP only within its original limit, 1-LP only within its original limit, and both 2-LP engines across the applicable registry. A missing or additional row is reported rather than silently normalized.
- **H3 (scaling replay):** asymptotic-20+ cold field-multiplication slopes for two-stage 2-LP and target-embedded 2-LP both fall in `[0.70,0.80]`. The historical point estimates being replayed are approximately `0.7601` and `0.7534`, respectively. This interval is a replay tolerance, not a theorem or universal floor.
- **H4 (parallel repeatability):** scalar results are semantically reproducible, but relation counts and timings may differ because the original parallel early-stop schedule is not bitwise deterministic. Such differences alone do not falsify H3; systematic rank/correctness failures do.

## Fresh matched-target panel

- **F1:** all five fresh public targets on every curve pass evaluator fixture checks, and every completed arm recovers a scalar that passes coordinate-only replay. Failures and timeouts remain outcomes.
- **F2:** the two 2-LP asymptotic-20+ cold-multiplication slopes again fall in `[0.70,0.80]`. An estimate outside the interval, inadequate completed coverage, or a correctness failure makes the fresh replay negative or inconclusive as applicable.
- **F3:** on overlapping applicable cells, two-stage 2-LP uses fewer cold field multiplications than 1-LP on average, but remains far above matched rho in single-target online wall time at the larger rungs. Per-cell signs and confidence limits are reported; no outcome is hidden if this ordering reverses.
- **F4:** strong rho's group-operation slope is consistent with generic birthday growth near `0.5` over this finite toy panel, while IC cold slopes remain higher. Finite-panel wall fits may be distorted by setup and shared-host noise and are exploratory only.
- **F5:** target-embedded 2-LP has no reusable target-dependent graph/LA advantage: rebuilding those stages is charged to every target. If its reported online cost omits any such stage, the accounting is declared defective rather than calling it faster. `[pcc:unverified]`

## A/A and interpretation limits

- The repeated `nist_a3_L30` 2-LP and rho cells recover identical scalars on identical public points. Wall/CPU differences quantify repeatability only; repeated seeds are not independent replicates.
- No prediction asserts that `3/4` is universal, that the model saturates a proven lower bound, or that cube-root ECDLP has been demonstrated.
- A bounded timeout or failed search is not proof of mathematical nonexistence or security. A stage improvement is not an end-to-end improvement, and an unqualified L0 wall ratio is not an admitted speedup. `[pcc:unverified]`

## Decision rule

If H1/H2 and the applicable H3/F1/F2 criteria survive, the next task may freeze a separate paired `B,L1,L` tuning protocol. Otherwise the next task is to diagnose the exact correctness, coverage, accounting, or scaling discrepancy without tuning the schedule. This replay task itself performs no tuning.
