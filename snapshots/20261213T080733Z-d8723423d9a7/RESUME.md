# Resume: cryptanalysis @ research/prime-field-qq-secant-prym-20261212

## Goal
Assess existing prime-field ECDLP index-calculus relation-finding leads across the `isogeny-labs` repositories (explicitly evaluating Prym varieties and gluing for relation diversity/cost) and resolve the algebraic point-decomposition relation-solving bottleneck by implementing non-enumerative quadratic-quotient Horner-GCD (`qq-horner-gcd`), ratcheted inversion-free `qq-horner-pseudogcd`, and higher-arity $m = 3$ cubic-quotient Horner (`cq-horner-m3`) split-graph solvers in Rust (`suite/src/cryptanalysis/prime_qq_prym_relations.rs`, `ca-icx qq-prym-relations`), paired with Prym pushforward, complementary twist/multi-shift stacking, dual-projection, and parasitic Prym-annihilation empirical controls, `d=3..6` prospective fresh-cell evaluation, a coordinate-only end-to-end DLP evaluator (`eval_point(E, G, Q)`), and 20 kernel-checked Lean 4 theorems. Draft PR #2736. Public toy and historical benchmark curves only. Every empirical figure `[pcc:unverified]`.

## Lead / hypothesis
1. **Split-graph `qq-horner-gcd` & `qq-horner-pseudogcd` (`m=2`) + `cq-horner-m3` (`m=3`) solvers (`LEAD-ICP-split-graph-secant-presentation`, `source:abae5c25dda31ef721a7d9e56490c7c3`):** Existing December SOTA (`degree-preserving-four-branch-sharing`, `suite/src/cryptanalysis/prime_split_graph.rs`) shares only the `(g1, g2)` F4 basis and still spends ~96.5% of field ops in four per-branch 3-variable F4 + FGLM solves `[pcc:unverified]`. Dividing `h(T)` once by `Q_m(T) = T^2 - u(m)T + v(m)` in `F_p[m][T]` (`deg_m <= 2d-2`) yields shared remainder `A_h(m) T + B_h(m)` across all four sign branches, reducing both same-sign branches and the symmetric opposite-sign pair `(+,-)/(-,+)` to low-degree univariate (pseudo-)GCDs in `F_p[m]` without F4, FGLM, or any factor-base point-list scan. At arity `m=3`, target-anchored parabolas `u*Y = -s*u + (X - r)*(X + w)` yield a monic cubic quotient `Q_{u,w}(X)` whose remainder equations `(E_2, E_1, E_0)` in `(u, w)` satisfy `lc_w(E_2) = (-1)^{d-2}(d-1)*eps*h_d*u != 0` and `Q_{u,w}(T) | (h(T)^2 - f(T))`, eliminating `w` via Collins Subresultant PRS + `upoly_pseudogcd` with 100% `F_p`-rational split-graph base membership and `Theta(d^3/p)` hit density `[pcc:unverified]`.
2. **Prym / gluing relation leads (`LEAD-ICP-prym-witness-relation-diversity`, `source:f9f01a817cfa22a0c5c46b2691b9bcc6`; `DEC-20261027-918bc2`, `source:2c48fd23c333734e38d5b2fdece750de`; `IDEA-20261027-0bbc32`, `source:c90985b8e16798808a7322043dd0c10b`; `IDEA-20260902-a0ed78`, `source:2a14bb2345bf3f0c0f1631051d10ab65`; `IDEA-20260905-0e0982`, `source:c41f9901ba78d281d79ba794c02eede5`; `LEAD-TRF-same-field-genus-g-embedding`, `source:53301a85dd7730cfd82045552a5579c1`):** Ambient prime-field `E -> J(C)` transfers suffer `#J(C)(F_p) = Theta(p^g)` Tate order inflation; relative bielliptic genus-2, complementary quadratic-twist + multi-shift stacks, and genus-3 plane-quartic Prym pushforwards reduce by deck norm to principal divisors on `E(F_p)` (`rank_gain = 0`), suffer subset-interpolation multiplicity collapse, and impose a parasitic Prym-annihilation constraint `pi_{Prym*}(div(h)) = 0` suppressing natural relation supply by `~1/#Prym(F_p)` `[pcc:unverified]`.

## Spec
- Frozen protocol, predictions, and seed manifest:
  - `research/prime_field_qq_prym_relations_20261212/PROTOCOL.json`
  - `research/prime_field_qq_prym_relations_20261212/PREDICTIONS.md`
  - `research/prime_field_qq_prym_relations_20261212/SEEDS.json`
- Native Rust implementation: `suite/src/cryptanalysis/prime_qq_prym_relations.rs`, wired into `suite/src/cryptanalysis/mod.rs` and `ca-icx qq-prym-relations` (`suite/src/cli/tools/icx.rs`), plus coordinate-only `eval_point(E, G, Q)` wrapper `research/prime_field_qq_prym_relations_20261212/validation/eval_point.py`.
- Formal Lean 4 proof (20 theorems verified, 0 `sorry`, 0 custom axioms): `research/prime_field_qq_prym_relations_20261212/lean/PrimeQqPrymRelations.lean` with pinned `lean-toolchain` and `lean-receipt.json` (`source_sha256 = d8183dd04804147ded3c450bf92180b93252be9ae5cd7b3850564c216ad5e08e`).

## State
- Completed cross-repo survey (`research-kb` SQLite catalog `/srv/research-kb/data/catalog.sqlite`, `cryptanalysis`, `crypto`, `lfd-summation-systems`, `xedni-prime-ic`, `velu`, `ecdb`, `Isogeny-Labs-Math`, `workspace`).
- Verified all 20 Lean 4 theorems with `/home/adamburan/.elan/bin/lean PrimeQqPrymRelations.lean` (exit code 0) and generated `lean-receipt.json`.
- Implemented Track A (`qq-horner-gcd`), Track A+ (`qq-horner-pseudogcd` with fused 2-step linear-quotient pseudo-remainder), Track B/B+ (bielliptic `g=2` & `g=3` pushforwards, complementary twist & multi-shift cover stacking, Frey-Kani dual-projection control, and parasitic Prym-annihilation 6-subset audit), Track C (`eval_point(E, G, Q)` exhaustive `fresh-p131-d3` + 16-target `probe-p1009-d5` vs matched negation Pollard rho), and Track D (`cq-horner-m3` vs 2-var F4 + exhaustive `C(2d,3)` group-law ground truth).
- Unpacked historical archive `dce970f8e8808f35e19ba8a13082d0ed0486dd34b8018e48868bbc763cfa27b2` to `/tmp/prime-qq-prym-hist/runs/run-20261031T201044Z`.

## Next steps
1. Finish release unit tests, `ca-icx` binary build, and clippy gate (`cargo test --release --lib prime_qq_prym_relations` and `cargo build --release --bin ca-icx`).
2. Push pre-benchmark checkpoint (`scripts/checkpoint.sh push && scripts/checkpoint.sh gate`).
3. Run `suite/target/release/ca-icx qq-prym-relations suite --historical-run-root /tmp/prime-qq-prym-hist/runs/run-20261031T201044Z --protocol research/prime_field_qq_prym_relations_20261212/PROTOCOL.json --seeds research/prime_field_qq_prym_relations_20261212/SEEDS.json --summary-out research/prime_field_qq_prym_relations_20261212/results-summary.json --full-raw-out /tmp/prime-qq-prym-hist/results-full.json` under `python3 tools/benchrec.py`.
4. Verify `python3 research/prime_field_qq_prym_relations_20261212/validation/eval_point.py --self-test`.
5. Render `REPORT.md`, `REPORT.svg` (<64 KiB), and `REPORT.pdf` (<64 KiB), close `bench.record/v1` record and regenerate `benchmarks/progress/`, run all pre-push gates (`audit_lean_evidence.py`, `benchrec.py gate`, `pcc canary`, `pcc ledger verify`, `prepush_research_gate.py`), push, mark PR #2736 ready, and enable auto-merge.

## Runs in flight
Building `ca-icx` release binary and running `prime_qq_prym_relations` unit tests locally on `wrx90` (`suite/target/release`).

## Stop and success conditions
- Every historical (`972` runs + `26` capped `fp127-d5` systems) and fresh (`6` cells, `d=3..6`) target run completes with 0 undetermined solves and 0 root/witness/rank mismatches against the F4 baselines `[pcc:unverified]`.
- All four tracks (`Track A/A+`, `Track B/B+`, `Track C`, `Track D`) are measured with exact `charged_field_ops` and recorded in `bench.record/v1` `[pcc:unverified]`.
- Lean 4 proofs verify with zero `sorry` and zero custom axioms, and all repository pre-push and CI gates pass.
