# shifted-m2 quadratic-quotient Horner replaces the (5d-5)x(5d-5) mixed-sign PRS for split-graph m=3 all-8 decomposition (PR #2755 follow-up)

Status: complete — decision **inconclusive** (P1, P2 hold; P3 trial-drift falsifier fired; P4: MITM cheaper). See `REPORT.md`; every number `[pcc:unverified]`.

## Question
By the pigeonhole principle on three signs, every split-graph m=3 relation over all eight sign branches is a same-sign m=2 relation on a target shifted by one factor-base point; does a quadratic-quotient Horner remainder plus a univariate pseudo-GCD on the shifted targets recover exactly the exhaustive relation set at a lower counted field-operation cost than the bivariate subresultant chain of PR #2755?

## Mechanism
See the lead brief reproduced in `PROTOCOL.md` (hypothesis, exact instances, reference arms, success and stop conditions, falsifier, cost boundary). `SEEDS.json` freezes every seed before any measurement.

## Standing
Public synthetic toy instances only (ordinary non-special curves unless a CM control is named). Every number in this directory is an unverified assertion tagged `[pcc:unverified]` until a signed verdict exists. No `PCC-*` id is minted unless the commit carries a coordinate-input evaluator. No sub-rho, ECDLP-breakthrough or NIST-size claim is made or implied.
