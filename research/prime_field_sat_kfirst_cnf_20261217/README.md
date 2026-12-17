# k-first CNF for the scalar: staged assumptions and propagation-ordered encodings (follow-up to B3, crypto#8111)

Status: plan complete, execution pending (planning draft PR; the draft is the task's first step under the owner rule of 2026-11-16).

## Question
Does exposing the scalar bits as the primary decision variables (assumption-staged prefixes, propagation-ordered 'shadow' encodings) let CDCL recover k from Q = [k]G with fewer than 2^{b/2} conflicts?

## Protocol
`PROTOCOL.md` in this directory (also filed in the registry: isogeny-labs/cryptanalysis#2987).

## Standing
Public synthetic toy instances only. Every number will be an unverified assertion tagged `[pcc:unverified]`. No `PCC-*` id without a coordinate-input evaluator. No sub-rho or NIST-size claim.
