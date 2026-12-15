# Gowers U^3 and multiplicative energy of log_G(V) on ordinary prime-order curves; E^x detects CM j=0 orbit bases (closes IDEA-20261109-6a9a3d)

Status: complete (negative-for-this-protocol; U^3 power limited). See `REPORT.md`; frozen protocol `PROTOCOL.md`, seeds `SEEDS.json`, Rust crate `native/log-image-u3-ex`, Lean `lean/LogImageEnergy.lean`.

## Question
Do the discrete-log images of constructible factor bases (x-interval, Kummer coset, Dickson, split-graph) on ordinary prime-order curves carry quadratic-phase (Gowers U^3) or multiplicative (E^x in F_N^*) structure that the U^2 and additive-energy statistics do not see, measured against size-matched random negation-closed nulls with planted and CM positive controls?

## Mechanism
See the lead brief reproduced in `PROTOCOL.md` (hypothesis, exact instances, reference arms, success and stop conditions, falsifier, cost boundary). `SEEDS.json` freezes every seed before any measurement.

## Standing
Public synthetic toy instances only (ordinary non-special curves unless a CM control is named). Every number in this directory is an unverified assertion tagged `[pcc:unverified]` until a signed verdict exists. No `PCC-*` id is minted unless the commit carries a coordinate-input evaluator. No sub-rho, ECDLP-breakthrough or NIST-size claim is made or implied.
