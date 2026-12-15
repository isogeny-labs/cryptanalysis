# Smaller-box prime-field ECDLP: tracking draft

Status: draft research and executable controls in [isogeny-labs/cryptanalysis#2582](https://github.com/isogeny-labs/cryptanalysis/pull/2582). Mathematical and executable results in this directory are `[pcc:unverified]` unless independently established otherwise.

## Objective

Implement and document the arbitrary-`X` smaller-box balance for Kaarelson-style prime-field index calculus, with exact exponent arithmetic and deterministic toy dilation-energy controls. Compare candidate arity `m` against the previously published arity `m + 1` formulation without claiming a new asymptotic exponent set.

## Implemented artifacts

- `suite/src/cryptanalysis/smaller_box.rs`, exported as `cryptanalysis::smaller_box`: checked integer roots, separate strict/inclusive interval side conditions, exact rational cost exponents, explicit averaged-energy bounds, Cauchy--Schwarz support bounds, and exhaustive toy controls.
- Ten standalone unit tests covering degenerate inputs, overflow, the balance, the five-summand cube-root case, direct histogram comparison, and toy energy/coverage calculations.
- `REPORT.md` and `IDEA_LOG.md`: formulas, accepted and rejected leads, source audit, reproducibility, novelty limits, failed development runs, and remaining mathematical and Lean obligations.
- `src/balance_rows.rs` and `balance_rows.csv`: exact graph rows emitted by the tested Rust exponent functions.
- `balance.svg`, `build_report.py`, and `REPORT.pdf`: a source-linked explanatory visual and condensed report. No benchmark or canonical progress graph is changed because no measured speedup was produced.

## Validation and scope limits

The standalone module passed ten tests and standalone `clippy-driver -D warnings`; its tested and committed source SHA-256 is `266190e2696013b9db74283157f089a47f20b672e483be5bf5616c33bf15786f`. The generated PDF passed ASCII validation and two-page rendered inspection without warnings. These are producer-run checks, not independent verification. Full-suite build, Cargo module tests, full Clippy, and Lean compilation remain unrun.

Only toy or synthetic parameters are used. This is not an operational attack on deployed keys or curves. Toy enumeration does not prove the asymptotic coverage theorem, decomposition cost, rank, or an end-to-end ECDLP result. No PCC claim is minted by this draft.

The candidate balance is `X = p^(1/(m+1))`, with conditional expected time `p^(2/(m+1)+o(1))` and space `p^(1/(m+1)+o(1))`, assuming the stated decomposition and averaged-energy prerequisites. For `m = 5`, this is the already achievable cube-root exponent, not a new exponent record.

## Tracking limitation

The branch was created from `aburan28/cryptanalysis:main` at `007ee6bd2ae1a6af8c7c103109981b7d60014303`. The required `docs/ACTIVE.md` line remains open: the available whole-file connector cannot safely patch that concurrently maintained 449-line register without risking truncation, and local authenticated Git transport is unavailable. The complete register was retrieved read-only through the public repository API for a future non-destructive update. This limitation is not a completed tracking step. Draft PR #2582 remains unmerged, and automatic merge is not enabled.
