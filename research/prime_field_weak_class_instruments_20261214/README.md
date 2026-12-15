# weak-class instrument calibration at 16–18 bits with 200 curves per class (runs LEAD-EXO-weak-class-instrument-calibration)

Status: finished 2026-12-14 (PR #2883). Decision word: **open lead — diagnosed post hoc as a
subgroup-order artefact, not a trace-class instrument**; see `REPORT.md` [pcc:unverified]. The frozen
protocol's tables are in `cells.csv`, `power.csv`, `results-summary.json` and `REPORT.svg`; the lead
brief's reading (AUC with bootstrap intervals, the `1/sqrt(T)` fit, the full-count control) is in
`auc*.csv`, `single-shift-power.csv`, `fullcount-control.csv`, `analysis-summary.json` and `AUC.svg`;
sources are quoted in `SOURCES.md`; the Lean proofs are `lean/WeakClassTilt.lean` (protocol §9) and
`lean/WeakClassPower.lean` (the sampling bound), receipts `lean/WeakClassTilt-lean-receipt.json` and `lean/WeakClassPower-lean-receipt.json`.

## Question
Can any coordinate statistic computed from at most T sampled points separate anomalous, small-trace or supersingular curves from ordinary ones with useful power at 16–18 bits, and how does the detectable effect scale with T and p?

## Standing
Public synthetic toy instances only. Every number in this directory is an unverified assertion tagged `[pcc:unverified]` until a signed verdict exists. No `PCC-*` id is minted unless the commit carries a coordinate-input evaluator. No sub-rho, ECDLP-breakthrough or NIST-size claim is made or implied.
