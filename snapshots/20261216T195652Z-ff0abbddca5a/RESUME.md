# Resume: cryptanalysis @ feat/upbeat-dirac-429syq

## Goal
Stage A falsification test of the search layer (Sections 3 and 4) of K. Zhang,
"Elliptic Curve Discrete Logarithms in L[1/2] Time" (preprint 2026-12-16,
kzoacn/math), tailored to the ECC2K-130 family (owner instruction 2026-12-16:
"make sure the code is tailored to ecc2k130"). Follow-up to the assessment
merged in PR #2962 (`ecdlp-ideas/zhang-l-half-sphere-sums-20261216/ASSESSMENT.md`).
Tracking: docs/ACTIVE.md line, draft PR #2964. Nothing is claimed as an ECDLP
result; the instrument is brute force and tests the paper's weights and search
exactly, not its cost.

## Lead / hypothesis
Proposition 3.2 (`Omega(v) != 0` iff `R_v = O`) and the Section 4.2 sphere
search (least witness = order; logarithm search = least `i` or absence) hold
when the sums are evaluated exactly, in characteristic 2 on the Koblitz shape
`y^2 + xy = x^3 + a x^2 + 1` over GF(2^m) (ECC2K-130's field polynomial at
m = 131) and on prime-field toys. A failure of P1 or P2 is a counterexample to
the paper's search layer as read.

## Spec
`ecdlp-ideas/zhang-l-half-sphere-sums-20261216/stage-a/PROTOCOL.md` and
`seeds.json` (master seed afb01db6...57c91, blake3 derive_key
"isogeny-labs/zhang-stage-a/v1"). Instrument:
`suite/src/cryptanalysis/zhang_sphere_sum.rs` (generic Field trait: Fp and
F2m backends; long Weierstrass curve; Stange net by the (3.4) doubling
recursion; C_{b,v} by (3.6)/(3.7); Omega (3.9); Section 4 search with
brute-force sums; Ecc2k130 constants from ecc2k130_index_calculus.rs) and
runner `suite/examples/zhang_stage_a.rs`. Panel: Koblitz a=0 m=13 (r=2003),
a=1 m=17 (r=65587), a=0 m=17 (137*239, enumerated blocks), a=0 m=19
(r=130873); F_p cross-check 12/14 bits; one j=1728 absence instance; ECC2K-130
single-weight spot checks at 131 bits.

## State
RUN DONE 2026-12-16 (commit e334483ae protocol; results in stage-a/results.jsonl, REPORT.md: outcome confirmed, 21/21, 0 P1 violations, 16/16 controls failed as required, ECC2K-130 16/16). Remaining: commit + push + PR #2964 ready + auto-merge + track CI.
Done earlier: assessment merged (#2962); module written, 9 unit tests pass
(`cargo test --release --lib zhang_sphere_sum`), incl. Example 3.3 fixture,
F2m vs suite F2mElement cross-check, Lucas order vs published ECC2K-130 r,
Koblitz-13 zero set and (3.4), end-to-end sphere solves on Koblitz-13 and
F_4099, ECC2K-130 weights at 131 bits. Clippy clean on the new files (one
pre-existing clippy error elsewhere: sym_techniques/hash/characteristic_search.rs:611).
Not yet: pilot timing, final PROTOCOL/seeds for the Koblitz panel committed,
run, analysis, REPORT.md, bench record close, PR ready.

## Next steps
1. `cargo build --release --example zhang_stage_a`; pilot one Koblitz-13 instance
   to time Omega; fix replicate counts in PROTOCOL.md; commit protocol + seeds.
2. Run: `cd suite && cargo run --release --example zhang_stage_a -- --koblitz
   0:13:6,1:17:6,0:17:4,0:19:2 --fp 12:2,14:2 --absence 1 --ecc2k130-spots 1
   --seed-hex <manifest> --commit <head> --out
   ../ecdlp-ideas/zhang-l-half-sphere-sums-20261216/stage-a/results.jsonl`
3. `python3 -I .../stage-a/analyze.py results.jsonl` -> REPORT.md; benchrec
   metric/close; tick ACTIVE line; PR ready + auto-merge.

## Blockers
Checkpoint S3 upload has no token in this session (documented in
docs/ACTIVE.md "Blocked / questions"); research-kb MCP/CLI and the lead atlas
are unavailable; prior art checked against the three checkouts.
