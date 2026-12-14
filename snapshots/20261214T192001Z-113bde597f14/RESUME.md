# Resume: cryptanalysis @ research/prime-m4-all16-shifted-ratchet-20261214

## Goal
Advance prime-field ECDLP index-calculus relation solving and end-to-end coordinate-only DLP cost (`ic:prime-split-graph-secant-lane1`) in Stage-3 beyond PR #2755 and resolve PR #2795's inconclusive follow-up across four coupled tracks: (1) same-graph/same-walk A/B resolution of PR #2795 via Montgomery batch-inverted minority-sign shifted `qq-horner-pseudogcd` (`cq-shifted-batch-m3-all8`), (2) first algebraic arity-`m=4` (`S_5`) split-graph relation solver combining $\mathcal{L}(5\mathcal{O})$ Quartic-Quotient Horner (`qq4-horner-m4-same2`) and complete 16-sign decomposition (`m4-all16-pigeonhole-horner`), (3) `32`-step window-reseeded Gray-barycentric Frobenius split-graph setup scaling up to 14-bit `p = 16381` with zero full-field curve scans, and (4) coordinate-only `eval_point(E, G, Q)` cold `S` and `charged_field_ops` ratchet under `bench.record/v1`, backed by kernel-checked Lean 4 theorems. Draft PR #2822. Public toy curves only (`p <= 16381`). Every empirical figure `[pcc:unverified]`.

## Lead / hypothesis
1. **Same-walk resolution of PR #2795 + Montgomery batch-inverted shifted `qq-horner-pseudogcd` (`LEAD-ICP-split-graph-secant-presentation`, `source:abae5c25dda31ef721a7d9e56490c7c3`):** PR #2795 tripped its P3 trial-drift falsifier because its walk and split-graphs differed from PR #2755. Running Montgomery-batch-inverted minority-sign shifted `qq-horner-pseudogcd` on PR #2755's exact split-graphs and walk stream yields `0.00%` trial drift while cutting hybrid end-to-end `charged_field_ops` by `> 140x-240x` `[pcc:unverified]`.
2. **Arity `m = 4` (`S_5`, all 16 signs; `LEAD-ICP-generic-table-decomposition`, `source:f79857b34aaea8b63405d16c7cb8b427`):** In $\mathcal{L}(5\mathcal{O})$, `(x + u) y = (x - r)(v x + w) - s(r + u)` yields a monic degree-4 curve-intersection quotient $Q^{(4)}_{u,v,w}(T)$ with quadratic coefficients (`c_3 = 2u + r - v^2`, giving analytic `u`-elimination at `d=3`), while partitioning $\{\pm 1\}^4$ into `(4,0)/(0,4)/(3,1)/(1,3)` (10 branches -> 1-point batch shift + `cq-horner-m3-same2`) and `(2,2)` (6 branches -> precomputed same-sign pair batch shift + 1-branch `qq-horner-pseudogcd`) solves all 16 sign branches with zero F4 matrices `[pcc:unverified]`.
3. **Window-reseeded (`W = 32`) Gray-barycentric Frobenius setup & Stage-3 `S` ratchet:** Reseeding the `d+1` non-2-torsion nodes every `32` Gray flips eliminates fixed-node stalls (`fresh-p173-d6`) and scales zero-scan setup to `p = 16381`, while tiered `m=2 -> m=3-all8 -> m=4-all16` probing lowers cold `S` on `probe-p4099-d5` and `probe-p16381-d6` `[pcc:unverified]`.

## Spec
- Frozen protocol, predictions, and seed manifest:
  - `research/prime_field_m4_ratchet_20261214/PROTOCOL.json`
  - `research/prime_field_m4_ratchet_20261214/PREDICTIONS.md`
  - `research/prime_field_m4_ratchet_20261214/SEEDS.json`
- Native Rust module: `suite/src/cryptanalysis/prime_m4_ratchet.rs`, wired into `suite/src/cryptanalysis/mod.rs` and `ca-icx m4-ratchet` (`suite/src/cli/tools/icx.rs`), plus coordinate-only `research/prime_field_m4_ratchet_20261214/validation/eval_point.py`.
- Formal Lean 4 proof: `research/prime_field_m4_ratchet_20261214/lean/PrimeM4Ratchet.lean` (`12/12` kernel-checked theorems under `leanprover/lean4:v4.35.0-rc4`, registered in `tools/lean/registered-mathlib-sources-20261117.json`).

## State
- Opened clean worktree `/home/adamburan/work/wt-prime-m4-ratchet-20261214` off `origin/main` (`8912237f9`), committed `docs/ACTIVE.md`, pushed branch, and opened draft PR #2822.
- Frozen `PROTOCOL.json`, `SEEDS.json`, and `PREDICTIONS.md` (`61048f58b`) and pushed remote checkpoint (`snapshots/20261214T051015Z-61048f58b869/`).
- Kernel-verified and registered `PrimeM4Ratchet.lean` (`12/12` theorems, `111/111` corpus unit tests passing).
- Implemented `prime_m4_ratchet.rs`, `ca-icx m4-ratchet`, `eval_point.py`, and `render_report.py`; passed `4/4` `--release` unit tests and `eval_point.py --self-test` (`6/6`) / `--exhaust` (`138/138`, `mean_s = 3.4579`, `29,833.48` field ops `[pcc:unverified]`).
- Executed canonical single-threaded benchmark suite under `tools/benchrec.py`, closed `benchmarks/records/20261214T1640Z-prime-m4-all16-shifted-ratchet-r1.json`, rendered `REPORT.md`, `REPORT.svg`, and `REPORT.pdf` (`50,909` bytes `< 64 KiB`, `lint-prose: 0 finding(s)`), and updated `docs/ACTIVE.md` (`- [x]`).

## Next steps
1. Merge latest `origin/main` if moved, pass all 8 pre-push gates, push checkpoint and branch, update PR #2822 body via REST API, mark PR #2822 ready for review, enable auto-merge, and verify CI completion.

## Runs in flight
None (benchmark completed and `bench.record/v1` closed).

## Stop and success conditions
- 100% bijection against exhaustive ground-truth signed triples (`m=3` all-8) and 4-tuples (`m=4` same-2 and all-16) with 0 witness discrepancies `[pcc:unverified]`.
- `0.00%` walk-trial drift vs PR #2755 on `ic-stage3-hybrid-m2-m3shifted-samewalk` with `>= 140x` field-op reduction `[pcc:unverified]`.
- Coordinate-only `eval_point(E, G, Q)` recovers `138/138` (`p=131`) and `16/16` (`p=1009, 4099, 16381`) scalars with lower cold `S` on `probe-p4099-d5` than PR #2755 (`1.5815`) `[pcc:unverified]`.
- All Lean 4 proofs pass with 0 `sorry` and 0 custom axioms, and all pre-push and CI checks pass on PR #2822.
