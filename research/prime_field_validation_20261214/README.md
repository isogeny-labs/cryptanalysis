# Independent validation of the merged prime-field closures #2794, #2795, #2796

Status: **complete** (validation run finished 2026-12-14; verdicts in [`REPORT.md`](REPORT.md): #2794 confirmed-with-exceptions, #2795 confirmed, #2796 confirmed-with-exceptions — every number an unverified assertion `[pcc:unverified]`). The draft PR (#2885) was opened as the task's first step (owner rule, 2026-11-16).
Frozen protocol: [`PROTOCOL.md`](PROTOCOL.md); frozen seeds: [`SEEDS.json`](SEEDS.json). Both were
committed and pushed before any validation measurement.

## Question
Do the three merged prime-field index-calculus studies replay byte-identically from their committed
frozen inputs, re-derive their headline numbers under a verifier their authors did not write, carry Lean
proofs that build with standard axioms only, and is each decision word entailed by that study's own
frozen protocol falsifier?

| ref | study | reported decision |
|:--|:--|:--|
| #2794 | QRS-Tower & QRS-Split (`prime_field_qrs_tower_split_20261213`) | obstructed |
| #2795 | shifted-m2 quadratic-quotient Horner (`prime_field_shifted_m2_qq_20261213`) | inconclusive |
| #2796 | Gowers `U^3` / multiplicative energy `E^x` (`prime_log_image_u3_ex_20261213`) | negative-for-this-protocol |

Four checks, each with its own falsifier: V1 replay, V2 independent re-derivation, V3 Lean audit,
V4 decision-vs-falsifier. A fifth section (V5) is an observational evidence-chain census.

## Layout

- `native/closure-validator/` — the independent verifier (zero-dependency Rust; subcommands `rederive`, `census`, `msolve-recheck`).
- `logs/` — build, replay, re-solve, re-derivation, tag-census and V5 logs, each naming commit, binary hash and time.
- `lean-audit/` — the `#print axioms` drivers and receipts for the three Lean packages.
- `validation-summary.json` — machine form of every check and verdict.
- `benchmarks/agent-autonomy/episodes/` (repository level) — the three episode records.

## Standing
This directory produces **verdicts about already-merged evidence**, not a new attack: no relation, no
logarithm, no speed claim and no matched-rho arm of its own. Public synthetic toy instances only; no new
curve, prime or scalar is minted here. Every number is an unverified assertion tagged `[pcc:unverified]`
until a signed CI verdict exists. No `PCC-*` id is minted (no coordinate-input evaluator is built). A
validation pass is evidence that recorded numbers follow from recorded inputs — never evidence that the
underlying research claim is true. The three studies' claim limits (toy sizes, no sub-rho, no NIST-size
reading) are carried forward unweakened.
