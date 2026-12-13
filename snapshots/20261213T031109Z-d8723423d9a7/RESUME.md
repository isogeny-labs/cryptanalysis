# Resume: cryptanalysis @ research/prime-field-qq-secant-prym-20261212

## Goal
Assess existing prime-field ECDLP index-calculus relation-finding leads across the `isogeny-labs` repositories (explicitly evaluating Prym varieties and gluing for relation diversity/cost) and resolve the algebraic point-decomposition relation-solving bottleneck by implementing a non-enumerative quadratic-quotient Horner-GCD (`qq-horner-gcd`) split-graph secant solver in Rust (`suite/src/cryptanalysis/prime_qq_prym_relations.rs`, `ca-icx qq-prym-relations`), paired with Prym pushforward/dual-projection empirical controls, `d=3..6` prospective fresh-cell evaluation, a coordinate-only end-to-end DLP evaluator (`eval_point(E, G, Q)`), and Lean 4 equivalence and deck-norm proofs. Draft PR #2736. Public toy and historical benchmark curves only. Every empirical figure `[pcc:unverified]`.

## Lead / hypothesis
1. **Split-graph `qq-horner-gcd` solver (`LEAD-ICP-split-graph-secant-presentation`, `source:abae5c25dda31ef721a7d9e56490c7c3`):** Existing December SOTA (`degree-preserving-four-branch-sharing`, `suite/src/cryptanalysis/prime_split_graph.rs`) shares only the `(g1, g2)` F4 basis and still spends ~96.5% of field ops in four per-branch 3-variable F4 + FGLM solves `[pcc:unverified]`. Dividing `h(T)` once by `Q_m(T) = T^2 - u(m)T + v(m)` in `F_p[m][T]` (`deg_m <= 2d-2`) yields shared remainder `A_h(m) T + B_h(m)` across all four sign branches, reducing both same-sign branches and the symmetric opposite-sign pair `(+,-)/(-,+)` to low-degree univariate GCDs in `F_p[m]` without F4, FGLM, or any factor-base point-list scan. Hypothesis: 0 root/witness/rank mismatches across all 972 historical runs + 26 capped `fp127-d5` systems + 6 fresh `d=3..6` cells, >=5x lower `charged_field_ops` than `degree-preserving-four-branch-sharing` on `candidate` for `d>=3`, genuine split-graph polynomial degree advantage (`2d-2` vs `4d-2`) over matched-size nongraph controls (`low-x`, `hash-x`), and no order reversal across `w in {0, 0.1, 1}` `[pcc:unverified]`.
2. **Prym / gluing relation leads (`LEAD-ICP-prym-witness-relation-diversity`, `source:f9f01a817cfa22a0c5c46b2691b9bcc6`; `DEC-20261027-918bc2`, `source:2c48fd23c333734e38d5b2fdece750de`; `IDEA-20260902-a0ed78`, `source:2a14bb2345bf3f0c0f1631051d10ab65`; `IDEA-20260905-0e0982`, `source:c41f9901ba78d281d79ba794c02eede5`; `LEAD-TRF-same-field-genus-g-embedding`, `source:53301a85dd7730cfd82045552a5579c1`):** Ambient prime-field `E -> J(C)` transfers suffer `#J(C)(F_p) = Theta(p^g)` Tate order inflation; relative bielliptic genus-2 and genus-3 plane-quartic Prym pushforwards reduce by deck norm to quadratic-residue-restricted relations on `E(F_p)` (~50% target QR-lift miss + subset-interpolation witness multiplicity collapse, zero rank increase over direct `E(F_p)` relations); and Frey-Kani `(2,2)` dual projections `(f_{1*}, f_{2*})` produce identical integer relation matrices `M^{(1)} = M^{(2)}` (`delta_rank = 0`) on disjoint factor-base unknowns.

## Spec
- Frozen protocol, predictions, and seed manifest:
  - `research/prime_field_qq_prym_relations_20261212/PROTOCOL.json`
  - `research/prime_field_qq_prym_relations_20261212/PREDICTIONS.md`
  - `research/prime_field_qq_prym_relations_20261212/SEEDS.json`
- Native Rust implementation: `suite/src/cryptanalysis/prime_qq_prym_relations.rs`, wired into `suite/src/cryptanalysis/mod.rs` and `ca-icx qq-prym-relations` (`suite/src/cli/tools/icx.rs`), plus unit tests and coordinate-only `eval_point(E, G, Q)` wrapper `research/prime_field_qq_prym_relations_20261212/validation/eval_point.py`.
- Formal Lean 4 proof: `research/prime_field_qq_prym_relations_20261212/lean/PrimeQqPrymRelations.lean` with pinned `lean-toolchain` and `lean-receipt.json`.

## State
- Completed cross-repo survey (`research-kb` SQLite catalog `/srv/research-kb/data/catalog.sqlite`, `cryptanalysis`, `crypto`, `workspace` including PR #736).
- Opened draft PR #2736 on branch `research/prime-field-qq-secant-prym-20261212` after committing `docs/ACTIVE.md` alone (`91cc2146b`).
- Frozen `PROTOCOL.json`, `PREDICTIONS.md`, and `SEEDS.json` prior to any experiment execution.

## Next steps
1. Push initial pre-experiment checkpoint (`scripts/checkpoint.sh push` and `scripts/checkpoint.sh gate`).
2. Implement `suite/src/cryptanalysis/prime_qq_prym_relations.rs` and `ca-icx qq-prym-relations`; run unit tests, clippy, and `rustfmt` under `exp build --`.
3. Write and verify `PrimeQqPrymRelations.lean` with `/home/adamburan/.elan/bin/lean` and `python3 tools/audit_lean_evidence.py`.
4. Execute frozen benchmark tracks under `tools/benchrec.py` and `exp compute --`, write `REPORT.md`, `REPORT.svg` (<64 KiB), `REPORT.pdf` (<64 KiB), and `validation/eval_point.py`, pass all local PCC/benchrec/research gates, mark PR #2736 ready, and enable auto-merge.

## Runs in flight
None yet (pre-experiment checkpoint).

## Stop and success conditions
- Every historical (`972` runs + `26` capped `fp127-d5` systems) and fresh (`6` cells, `d=3..6`) target run completes with 0 undetermined solves and 0 root/witness/rank mismatches against the F4 baselines.
- All three tracks (Track A `qq-horner-gcd` ablation, Track B Prym/gluing pushforward & dual-projection controls, Track C coordinate-only `eval_point(E, G, Q)` vs matched negation Pollard rho) are measured with exact `charged_field_ops` and recorded in `bench.record/v1`.
- Lean 4 proofs verify with zero `sorry` and zero custom axioms, and all repository pre-push and CI gates pass.
