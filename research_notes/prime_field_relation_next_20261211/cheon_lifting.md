# Cheon/two-torsion prescribed-lift successor (lane 9a continuation)

Date: 2026-12-11. Study: `CHEON-H-XEDN-4A5B50-FIXEDBASE-20261211`.
All scientific outcomes in these notes are `[pcc:unverified]`.

## Frozen question

Test the materially different H-XEDN-4a5b50 Cheon/two-torsion prescribed-lift family on the source curve `y^2=x(x^2-x+16)`, rather than rerunning lane 9a's `5077.a1` subset sampler. The successor exhausts fixed-base pairs, all four sign arms, the frozen representative and ordinate-shift boxes, and primitive coefficients with infinity norm at most 8. It retains lane 9a's exact source replay, degree-through-three alias span, untouched held-out cells, direct charged-API control and byte replay. Promotion additionally requires a coordinate-only arbitrary-target interface and coordinate-checked recovery on every held-out finite-control target.

The original H-XEDN-4a5b50 32-pair corpus is identified by the KB, but its current GitHub blobs are VLT1 ciphertext and no plaintext corpus is available in this checkout. This experiment therefore uses the explicitly frozen successor corpus in `input.json`; it does not claim exhaustion or falsification of the original 32 pairs. The published parameters recovered through the KB are preserved: source curve `A=-1,B=16`, primes 31, 43, 59, 83 (plus historical 353), `t_max=64`, four representatives per point, ordinate shifts `[-8,8]`, all four sign arms, and relation bound 8.

## Literature position before outcomes

- Cheon--Lee--Hahn--Chee, *Elliptic Curve Discrete Logarithms and Wieferich Primes*, section 4, constructs integral lifts on `y^2=x(x^2+ax+b)` with prescribed signed-square abscissae. It supplies rank bounds and a p=353 example, not a theorem that two lifted points are dependent. Primary PDF: https://www.math.snu.ac.kr/~jhcheon/publications/2000/JWISC00_CLH.pdf
- The KB's H-XEDN-0ea2b6 and IDEA-20261016-bf8f49 records describe a conditional signed-square independence obstruction and identify same-sign arms as outside its opposite-sign escape lemma. Removing sufficient independence hypotheses is not evidence of dependence.
- Mahalanobis, arXiv:2607.09814v2 (10 July / 6 August 2026), gives a finite-field zero-minor/hyperplane-arrangement relation search. It is not a characteristic-zero lift and states that, including probability, it is no better than exhaustive search.
- Panny--Robert--Sferlazza, ePrint 2026/137 (revised 1 December 2026), Hensel-lifts implicit equations and endomorphisms to compute traces. It does not prescribe global rational points or create Mordell--Weil dependence, so it does not supersede Cheon for this question.
- Akshima et al., ePrint 2026/3187 (received 3 December, approved 9 December 2026), gives a Boolean-tensor-network index-calculus algorithm. Its relation finder uses randomly hashed factor bases and linear algebra, not a rational prescribed-lift construction. It is important adjacent primary literature but does not supersede Cheon within the requested lifting family.
- Kaarel Kaarelson's 2026 *A Fast Algorithm for Elliptic-Curve Discrete Logarithms* uses Semaev-style decomposition and a counting engine over integer constraints. Its primary repository explicitly separates the decomposition theorem from the paper-only DLP assembly; it is not a characteristic-zero prescribed-point lift. https://github.com/kaarelkaarelson/fast-ecdlp
- Liu--Zhang--Ren, ePrint 2026/3020 (received 24 November, revised 3 December 2026), uses deterministic affine-interval factor bases and terminal-preserving Boolean tensor contraction. It does not construct rational lifts of the input points and therefore does not supersede Cheon for this experiment. https://eprint.iacr.org/2026/3020
- Bounded ePrint searches for `xedni` and `elliptic curve lifting`, arXiv/web searches for 2026 Xedni/prescribed-rational-lift work, and the KB through 2026-11-20 found no additional July--December 2026 primary prescribed-global-lift construction. This is a bounded search result, not proof of absence.

## KB sources checked

Catalog revision `d47bbc4827ae4884b5df841f6110b2f2`, refreshed 2026-11-20.

- `source:05e93dff6321d2f8068626d8f7e02654`, `crypto-autoresearcher:ledger/hypotheses/H-XEDN-4a5b50.yaml`.
- `source:aef2e2f75f5789b226f0b40b00070f5f`, `crypto-autoresearcher:ledger/hypotheses/H-XEDN-0ea2b6.yaml`.
- `source:57299e1e361fec0e64e4940cfadf348d`, `crypto-autoresearcher:ledger/proposals/IDEA-20261016-bf8f49.yaml`.
- `source:93777f878ea9578e31b951b83b110fb7`, `crypto-autoresearcher:knowledge/leads/ecdlp/ic-prime/LEAD-ICP-char0-lifting-xedni-smoothness.yaml`.
- `source:d41bdedf2869a9746b5f0db4b229c427`, `crypto-autoresearcher:experiments/EXP-XEDN-0c0182/specification.yaml` (eligibility census, not a dependence result).
- `source:9d6c25a9fa87219860b0bd269ce18095`, `crypto-autoresearcher:ledger/questions/RQ-XEDN-3bfe2e.yaml`.
- Local primary evidence: `research/prime_field_relation_execution_20261210/lanes/lane9a/{PROTOCOL.md,REPORT.md,replay.rs,summary.json}`.

## Execution state

Protocol, predictions, deterministic seed manifest and input are frozen before outcomes. Rust implementation and results will be appended after the checkpointed run. No benchmark or wall-time claim is planned; the cost comparison uses the frozen charged-API model, so no benchrec timing record is applicable.

## Pre-outcome implementation controls

The initial driver dependency path was corrected before compilation. Exact rational arithmetic then passed a planted `2P-Q=O` control. The first fixed-base control rejected p=31 because its source group has no odd-order point, consistent with the indexed eligibility specification's order-32 warning. `AMENDMENT-20261211-A1.md` retains p=31 as an explicit degenerate order-2, one-base-point control rather than dropping or replacing it. No relation outcome rows existed at amendment time. Initial type/selection test failures are implementation controls, not mathematical negative results.

The first release build completed in 11m41s and the diagnostic rebuild in 13m22s, both above the frozen 10-minute build budget; these resource deviations will remain explicit. The first run stopped on `internal residue failure in first ordinate`; the diagnostic run localized it to p=31, source `(0,0)`, sign `+`, `t=31`, `w=-248`, numerator residue 15 mod 31. The normalized Cheon equation divides by `t^2`, so representatives with `t=0 mod p` are now skipped as ineligible rather than assigned a fabricated ordinate. A regression control covers this path. Neither failed attempt wrote `results.json` or produced a relation outcome. Five focused unit controls pass after the repair. Strict full-library Clippy reported 33 pre-existing findings and one new `manual_is_multiple_of` finding; the new finding was fixed and unrelated files were not edited. A pre-result accounting review also added target-side source replay and final `[x]G=Q` multiplication to each coordinate-only receipt. The stale release build was terminated with SIGTERM before producing a replacement binary; the final source snapshot again passes all five focused controls. Before outcomes, the implementation was also routed through the existing Xedni modules: every emitted relation requires both affine rational replay and `PlaneCubicGroup` replay, and target recovery calls `recover_shifted_source_discrete_log` before the final coordinate check. One high-level Xedni replay call is charged per emitted relation in addition to the actual affine operation stream. The earlier build in flight was terminated before this source change; no experiment result exists.

The first Xedni-integrated run stopped before `results.json` with `chosen origin is not on the plane cubic`. The homogeneous Weierstrass encoder had placed its nonzero coefficient at `Y^3` rather than `Y^2Z`, so `[0:1:0]` was not on the encoded curve. The coefficient order is now `-X^3 + Y^2Z - A X^2Z - B XZ^2`, and a positive `P+(-P)=O` plane-replay regression passes together with all five focused controls. This was an implementation defect, not a relation outcome. The completed final release build before this repair took 15m15s.

Run 3 completed the full panel and wrote 48-KiB output, but post-run inspection invalidated it: at subgroup orders 3 and 5, unreduced alias multiset multiplicities entered `RelationSystem`, yielding impossible ranks larger than the fixed-base dimension. The raw file is retained as `results-run3-invalid-alias.json` with SHA-256 `f01d6fbc663c79b99ac7c790932b74e612c221c47fab93590b9460819299c3ec`; none of its alias ranks or promotion conclusions is cited as a result. The reducer now canonicalizes every alias row modulo `r`, and a tiny-subgroup rank-bound regression plus all six focused controls pass. The corrected release build took 41m14s under contention before run 3; the invalid run is not a mathematical negative or positive result. A corrected debug-driver attempt (run 4) hit the hard 600-second execution cap with exit 124 and wrote no `results.json`; it is inconclusive infrastructure evidence, not a zero-yield result. The optimized corrected build is still required for the complete panel.

## Final corrected outcome

The optimized corrected run 5 and its replay both completed and are byte-identical, SHA-256 `aced3ffba4464b72c6a7610642e9f4dbc7f6232c50d1d475e8a5d5c45dd8f229`. Across 17,918 candidate cells, 210 nonsingular candidates had two certified non-torsion points. The family emitted 18 exact, primitive, unplanted same-sign dependencies: 16 at development p=43 and two at held-out p=59. Every dependency is a direct source line alias; rank beyond line/conic and degree-through-three aliases is zero on every cell. Thus the Cheon mechanism has a constructive dependence positive on this successor corpus but no useful non-alias relation yield.

The coordinate-only interface correctly recovers 4/4 targets at p=43 and 2/2 at held-out p=59, but 0/1 at degenerate p=31 and 0/2 at held-out p=83. All returned candidates are correct; complete held-out recovery fails. Lift/direct charged-API ratios are 15.883721, 150.514187, 52.969697 and 47.078788 at p=31,43,59,83, so neither held-out cell has a direct-cost win. `held_out_promotion=false`. All four frozen predictions hold. This is `[pcc:unverified]`, toy-scale, and does not test the original encrypted 32-pair corpus.

The final optimized corrected build took 26m27s under contention. The producer validator passes charged-total identities, all replay/mutation controls, alias rank bounds, all-scalar target grading and the promotion conjunction. Six focused module controls, 17 existing `xedni_lift` controls and 12 existing `xedni_solver` controls pass. No new theorem or Lean declaration is introduced; the report contains the scope/proof map. Next discriminating action is a same-sign selector that avoids full ordinate-box enumeration on fresh larger-prime held-out cells, with the same non-alias and direct-cost gates; an exact dependency alone is now only a positive control.
