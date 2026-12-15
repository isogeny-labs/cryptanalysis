# QRS-Tower & QRS-Split — S_m-invariant quotient-ring squaring tower coupled to the monic Riemann–Roch norm (msolve vs PKM_BAL)

Status: measured; decision **obstructed** (P1 holds 200/200, P2 holds on the registered cells, P3 growth per level stays far above matched rho). Results: [REPORT.md](REPORT.md), `results-summary.json`, `report.svg`/`report.pdf`, raw rows in `data/`, Rust crate in `native/qrs-tower/`, Lean in `lean/QrsNorm.lean`. Every number is `[pcc:unverified]`.

## Question
Does running the Kummer or Dickson squaring tower inside the quotient ring F_p[x]/(C(x)), with C the monic degree-m Riemann–Roch norm quotient of a section in L((m+1)O-(-R)), lower the F4 solving degree and matrix size of prime-field point decomposition relative to the point-level PKM balanced tower, with 100 percent SAT/UNSAT agreement with exhaustive enumeration?

## Mechanism
See the lead brief reproduced in `PROTOCOL.md` (hypothesis, exact instances, reference arms, success and stop conditions, falsifier, cost boundary). `SEEDS.json` freezes every seed before any measurement.

## Standing
Public synthetic toy instances only (ordinary non-special curves unless a CM control is named). Every number in this directory is an unverified assertion tagged `[pcc:unverified]` until a signed verdict exists. No `PCC-*` id is minted unless the commit carries a coordinate-input evaluator. No sub-rho, ECDLP-breakthrough or NIST-size claim is made or implied.
