# Resume: cryptanalysis @ research/prime-m3-all8-pencil-ratchet-20261213

## Goal
Advance prime-field ECDLP index-calculus relation solving and end-to-end coordinate-only DLP cost (`ic:prime-split-graph-secant-lane1`) beyond PR #2736 across four coupled tracks: (1) complete 8-sign arity-3 cubic-quotient elimination (`cq-horner-m3-all8`), (2) first complete solving-work evaluation of the Boolean-offset ordinate pencil (`FB1h29cc024e755c` and prospective prime-field cells) comparing 5/7/9-variable selector F4 arms against selector-free `pencil-qq-horner-pseudogcd`, (3) sublinear-`p` Gray-code barycentric Frobenius split-graph setup (`O(d^2 log p)` per trial, zero full-field curve scan), and (4) end-to-end coordinate-only `eval_point(E, G, Q)` cold `S` and `charged_field_ops` ratchet against PR #2736 and matched Teske negation Pollard rho, backed by kernel-checked Lean 4 theorems. Draft PR #2755. Public toy/historical curves only. Every empirical figure `[pcc:unverified]`.

## Lead / hypothesis
1. **Complete 8-sign `cq-horner-m3-all8` (`LEAD-ICP-split-graph-secant-presentation`, `source:abae5c25dda31ef721a7d9e56490c7c3`):** Same-sign `cq-horner-m3` in PR #2736 captured 2 of 8 sign combinations. For the 6 mixed-sign branches (2 unordered sign orbits `(eps, eps, -eps)`), `D_eps(T) = E_2 T^2 + E_1 T + E_0` has two distinct non-2-torsion roots in common with `Q_{u,w}(T)`, forcing `E_2 != 0`, remainder `M_1 = M_0 = 0`, Vieta third root `x_3 = (E_1 - c_2 E_2)/E_2` satisfying `M_2 = E_2^2 D_{-eps}(x_3) = 0`, `Q_{u,w}(T) | (h(T)^2 - f(T))`, and universal non-vanishing pure-monomial leading coefficient `lc_{w^{2d-2}}(M_1) = h_d^2 u^2 != 0` across all `d >= 3` `[pcc:unverified]`.
2. **Boolean-offset ordinate pencil (`pencil_search_20261101`, `four_tracks_20261101`, `source:292a4a43a6b9a268efa5131d2ce21443`):** Prior work proved canonical homogeneous degrees `7` (7-var linear), `6` (7-var XOR), and `5` (9-var one-hot) vs `9` (2-var dense) on `FB1h29cc024e755c` (`p=17, 8` columns) and left 1-bit-per-slot quartic projection and affine solving work unmeasured. We hypothesize selector-variable F4 loses to 2-var dense F4 due to Macaulay column blowup, whereas `pencil-qq-horner-pseudogcd` shares one degree-`d0` Horner division `h0(T) mod Q_m(T)` per target and solves all offset pairs via constant-shifted `upoly_pseudogcd` without selector variables or complete-splitting setup `[pcc:unverified]`.
3. **Sublinear-`p` setup & online `S` ratchet:** Replacing `O(d*p)` per-trial root scanning with Gray-code barycentric sign flips + nodal quotient `R_sigma(X) = (h_sigma(X)^2 - f(X))/N(X)` + Frobenius `X^p == X mod R_sigma(X)`, and replacing 32-scalar-mul walk initialization + arity-2-only online probing with a 12-addition balanced-ternary walk table + tiered `m=2 / m=3-all8` decomposition lowers cold `S` by `>= 2x` below PR #2736 `[pcc:unverified]`.

## Spec
- Frozen protocol, predictions, and seed manifest:
  - `research/prime_field_m3_pencil_ratchet_20261213/PROTOCOL.json`
  - `research/prime_field_m3_pencil_ratchet_20261213/PREDICTIONS.md`
  - `research/prime_field_m3_pencil_ratchet_20261213/SEEDS.json`
- Native Rust implementation: `suite/src/cryptanalysis/prime_m3_pencil_ratchet.rs`, wired into `suite/src/cryptanalysis/mod.rs` and `ca-icx m3-pencil-ratchet` (`suite/src/cli/tools/icx.rs`), plus coordinate-only `research/prime_field_m3_pencil_ratchet_20261213/validation/eval_point.py`.
- Formal Lean 4 proof: `research/prime_field_m3_pencil_ratchet_20261213/lean/PrimeM3PencilRatchet.lean` (`leanprover/lean4:v4.35.0-rc4`, `audited 14 theorems; 0 failing, 0 trusted`), registered in `tools/lean/registered-mathlib-sources-20261117.json` and `.github/workflows/chained-transfer-induced-proof.yml`.

## State
- Opened worktree `/home/adamburan/work/wt-prime-m3-pencil-ratchet-20261213` off `origin/main` (`3a363305e`), committed `docs/ACTIVE.md`, pushed branch, and opened draft PR #2755.
- Frozen `PROTOCOL.json`, `SEEDS.json`, and `PREDICTIONS.md` (`374391e50`) prior to code or benchmark execution.
- Kernel-checked and registered `PrimeM3PencilRatchet.lean` (`14/14` theorems, `0` custom axioms).
- Implemented `prime_m3_pencil_ratchet.rs` (`4/4` `--release` unit tests passing, `0` clippy/rustdoc findings on our files) and `eval_point.py`.

## Next steps
1. Push pre-benchmark remote checkpoint (`./scripts/checkpoint.sh push && ./scripts/checkpoint.sh gate`).
2. Execute canonical single-threaded benchmark suite under `tools/benchrec.py` (`prime-m3-all8-pencil-ratchet-r1`, `ic:prime-split-graph-secant-lane1`).
3. Render `REPORT.md`, `REPORT.svg`, and `REPORT.pdf` (`< 64 KiB`), close `bench.record/v1`, regenerate `benchmarks/progress/*`, update `docs/ACTIVE.md`, pass all pre-push gates, push, and track PR #2755 to merge.

## Runs in flight
Pre-benchmark checkpoint prior to launching `ca-icx m3-pencil-ratchet suite` under `tools/benchrec.py`.

## Stop and success conditions
- 100% bijection against exhaustive ground-truth signed triples (Track 1) and ordered pairs (Track 2) with 0 undetermined solves and 0 witness discrepancies `[pcc:unverified]`.
- Sublinear-`p` split-graph setup eliminates full-field curve scans and lowers cold setup ops on `d=5..6` cells `[pcc:unverified]`.
- Coordinate-only `eval_point(E, G, Q)` recovers `138/138` (`p=131`), `16/16` (`p=1009`), and `16/16` (`p=4099`) scalars with strictly lower cold `S` than PR #2736 (`27.30` and `15.64`) `[pcc:unverified]`.
- All Lean 4 proofs pass with 0 `sorry` and 0 custom axioms, and all pre-push and CI checks pass on PR #2755.
