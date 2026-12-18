# Resume: cryptanalysis @ claude/ghs-cover-fq6-20261208

## Goal
Explicit genus-3 Weierstrass model for the GHS cover of `E / F_{p^6}`. Study
`ghs-weierstrass-rr-20261215`, successor to the MERGED predecessor
`ghs-cover-fq6-20261208` (PR #2940, merge commit
70e80c94bed180d9948289b43c9996937d6d0fc3). Tracking draft PR #2952.
No speed claim, no ratio, no distance-to-rho number: this study produces a
model the engine can compute with, it does not measure an attack. PREREG kill
criterion K2 makes a blockage a null result, to be reported, not forced.

## Lead / hypothesis
The predecessor left `H` in the symmetric `(x, e_2)` chart, where 7 of the 8
Weierstrass points sit at infinity and there is no Mumford model. The PREREG's
hypothesis was that this is a CHART ARTEFACT, not a geometric obstruction:
Weierstrass points are the zeros of `G_2 + 2e_2` on the genus-0 quotient
`Q = H/iota`, so parametrising `Q` moves them into the affine chart.

Confirmed, with a closed form. `Q -> P^1_x` is the degree-4 `(Z/2)^2`-cover of
`P^1_x` branched exactly over `{a_0, a_1, a_2}`, cycle type 2+2 over each, so
`x = A(t)/B(t)` with `A - a_i B = c_i q_i^2` (the three-squares condition),
`sigma` permuting the three relations cyclically. Writing `g_i^2 = c_i` and
`P = g_0 q_0`, `Q_ = g_1 q_1`, `R = g_2 q_2`:

    G_2(x) = A[(PQ_)^2 + (Q_R)^2 + (RP)^2] / B^3
    e_2    = A * P Q_ R (P + Q_ + R)       / B^3

and `(ab+bc+ca)^2 = a^2b^2 + b^2c^2 + c^2a^2 + 2abc(a+b+c)` collapses the sum:

    G_2 + 2e_2 = A (P Q_ + Q_ R + R P)^2 / B^3   =>   H : Y^2 = A(t) B(t)

degree 7, genus 3, square roots cancelled, so the model is `F_{p^2}`-rational
whenever `A, B` are. The chart obstruction is gone.

`A, B` are `F_{p^2}`-rational exactly when all five coefficients of
`Phi = c_0 q_0^2` lie in `V_1 = F_{p^2} + F_{p^2} a_0`. PREREG Amendment 1
proves `dim_{F_{p^2}} V_1 = 2` and `V_1 = F_{p^2} + F_{p^2} a_0` STRUCTURALLY
(every non-degenerate instance, every odd p), so no brute-force V_1 is needed.
Membership is the second divided difference of `z` over `(a_0, a_1, a_2)` —
an O(1) test, checked against enumeration on all 15625 elements at p = 5.

## Spec
`suite/docs/highgenus/evidence/ghs-weierstrass-rr-20261215/PREREG.md`, frozen at
85f80bc97, Amendment 1 at 4b0a786ac (dated, pre-outcome). Gates W0-W5,
predictions P1-P4, kill criteria K1-K2.

## State
Code: `suite/src/highgenus/ghs_rr.rs` (+ `pub mod ghs_rr;` in `mod.rs`),
fixture generator `suite/examples/ghs_rr_fixture.rs`.
Commits on this branch: 4b591917d (model + W0-W3), 527d57010 (W4),
c582134b4 (W5), plus a prose-gate wording fix.

- W0 three-squares identity for all three i (only i=0 holds by construction)
- W1 deg f = 7, squarefree
- W2 A, B in F_{p^2}[t]
- W3 #H(F_{p^2}) = p^2 + 1 — NECESSARY ONLY, the quadratic twist shares it
- W4 L(T) = 1 + c_3 T^3 + q^3 T^6 (cyclic shape), L(1) = #E(F_{p^6}) EXACTLY.
  Strongest gate; first recomputation of the divisibility that does not go
  through the fibre product at all.
- W5 Mumford/Cantor via the suite's existing `highgenus::cantor`: divisors
  validate, identity/negation, associativity, doubling, `N.D = O`, and the
  suite's explicit genus-3 formulas agree with generic Cantor.

9 unit tests passing; clippy clean on the new file; `lint-prose` 0 findings.

## Known dependency, disclosed not hidden
W0-W4 build `F_{p^6}` with `Fp::new` only, which never sets `Kind::Ext` and so
never reaches `fpext::OddExt` — the insulation the predecessor established.
W5 must hand the coefficient field to the Cantor engine as an `Fp`, so it goes
through `Fp::new_ext(p, 2)`, which DOES set `Kind::Ext`. W5 therefore depends
on `OddExt` and W0-W4 do not. Cross-checked, not assumed: `order_kills`
multiplies random divisors by the order computed in W4, which touches no
`OddExt` code.

## Independent re-derivation
Scratch Python in `/tmp/claude-0/s/440702282150/scratchpad/ghs-rr/`
(`solve2.py`, `model.py`, `w4.py`, `psi.py`) — standalone, no repo imports.
Reached the same closed form and the same numbers before the Rust existed:
at p = 5, N1 = 26, N2 = 626, N3 = 16364, L(1) = 15872 = #E(F_{5^6}).
SCRATCH, not evidence; the Rust is the deliverable.

## Next steps
ALL DONE as of 2026-12-18. PR #2952 is READY FOR REVIEW at head f9642cf55,
subscribed for PR activity, tracked to merge. Remaining work is only: watch CI,
fix failures this change causes, merge once green. Do NOT append net-new PCC
claims or new research .md files to this branch now that the PR is non-draft
(AGENTS.md "Ready-for-Review PR Freeze"); CI fixes and defect fixes inside
files this PR introduced are allowed.

Landed: Rust model + W0-W3 (4b591917d), W4 L-polynomial (527d57010), W5
Mumford/Cantor (c582134b4), fixture (29704d707), c_0 label fix + standalone
verifier (3fb30e37b), DLP round trip + evidence README + problem closed
(eeaf90c75), merge of main with ledger re-chained (f9642cf55).
Claim PCC-20261218-b59baf, standing unverified. Run hash rh1-f33478c69ab0e9c4,
thinking level medium.

## Environment notes
- The benchrec push block that cost the predecessor a week is LIFTED in this
  container: plain `git push` works, no `BENCHREC_SKIP` needed.
- The CI clippy gate `cargo clippy --all-targets -- -D warnings` is RED on main
  with ~69 pre-existing errors across files this branch never touches; none is
  in `ghs_rr.rs`. Not this lever's scope, but it means the gate cannot be read
  as green/red for this change alone.
- `.resume/RESUME.md` is a shared, gitignored slot that sibling lever sessions
  overwrite; do not expect this file to survive.

## Runs in flight
None. No long-running or background job belongs to this branch. The only run
this study needs is the fixture generator example `ghs_rr_fixture`, built and
launched from the `suite/` directory with the release profile; it finishes in
minutes. It is deterministic (master seed 0x6768735f72723030) and writes
`suite/docs/highgenus/evidence/ghs-weierstrass-rr-20261215/model-fixtures.json`.
Re-running it reproduces the file byte for byte, so it is safe to repeat.
No benchmark launcher, so no `bench.record` is owed: this study reports no
timing, ratio or speed number at all.

## Stop and success conditions
SUCCESS (reached): gates W0-W5 all pass on toy instances, i.e. an explicit
`F_{p^2}`-rational genus-3 model `Y^2 = A(t)B(t)` exists, its Jacobian order
equals `#E(F_{p^6})` recomputed from the model's own point counts, and Mumford
arithmetic runs on it. That is the whole deliverable: a model the engine can
compute with.

STOP, per PREREG kill criteria:
- K1: if the three-squares condition had no non-degenerate solution, report
  infeasibility and stop. It does have solutions, so K1 did not fire.
- K2: a blockage is a NULL RESULT, reported, not forced. Do not manufacture a
  model by weakening a gate, and do not report any ratio, speedup,
  distance-to-rho or A/B number from this study: none is in scope.

Do NOT claim: that this is faster than anything; that it beats the
index-calculus baseline or rho; any novelty or "first" (research-kb was
unreachable, so no prior-art check was possible). W3 is NECESSARY ONLY and must
never be quoted as if it pinned down the curve rather than its twist class.
