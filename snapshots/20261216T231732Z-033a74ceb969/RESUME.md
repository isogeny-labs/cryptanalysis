# Resume: cryptanalysis @ aburan28/admiring-edison-9k3xhl

## Goal
Owner goal, 2026-12-16, pinned in the trunk model
`workspace:docs/decompositions/zhang-sphere-sum/FRONTIER.md`: get the
asymptotic constant of K. Zhang's L[1/2] elliptic-net sphere-sum ECDLP
algorithm (preprint 2026-12-16, kzoacn/math) **strictly below sqrt 6**, from
its published `sqrt12 = 3.4641`. The constant map landed in PR #2970 (merged,
`ecdlp-ideas/zhang-l-half-sphere-sums-20261216/constant-map/`). ZS-2, this
effort, tests the one axis that map says everything depends on. Tracking:
`docs/ACTIVE.md` first line, draft PR #2973.

## Lead / hypothesis
The schedule's local term pays `n^{d/2}` per frequency tuple, (10.2), and that
factor is exactly the scale-group product of (9.3),
`N_G = prod_i (1 + 2 J_i)` with `J_i = ceil(log2(2 A_0 L_i)) = O(X_n)`, since
`X_n = sqrt(n log2 n)`. H0: the product is tight, `k(J) ~ J^d`, `nu = 2` is
real and every two-axis route below sqrt 6 dies. H1: `gamma <= d/2`, the
`nu = 4` that gives `c = sqrt6`. H2 (mechanism): `|C_g|` decays like
`2^{-kappa sum_i j_i}`, so the needed groups are a simplex whose radius is set
by the precision, not by `J`, and the whole factor becomes `2^{O(d log log n)}`,
already inside `D*`.

## Spec
`ecdlp-ideas/zhang-l-half-sphere-sums-20261216/zs2-scale-groups/PROTOCOL.md`
(frozen, with amendments A1 on the positive control and A2 on `A_0 = 3` and the
P1 tolerance) and `seeds.json` (splitmix64 streams 7719216443002511171,
2863311530482048843, 1181783497276652981; 3 instances per cell). Instrument
`suite/src/cryptanalysis/zhang_scale_groups.rs` (Phi by an all-positive erf
series, `E_sigma`, the telescope with both endpoint pieces per scale so
`1 + 2J` terms, mode-folding contraction over `d` coordinates) and runner
`suite/examples/zhang_scale_groups_run.rs`. Grid `d in {1,2,3}`,
`L in {1,2,4,8,16}` so `J = 3..7`, `R = 24`, box `|z_i| <= 96`,
`eps in {2^-10, 2^-20}`, telescope and equal-mass control.

## State
Instrument built and green: `cargo test --release --lib
cryptanalysis::zhang_scale_groups` = 9 passed, 0 failed (23:10 UTC), and
`cargo build --release --example zhang_scale_groups_run` succeeded. The first
self-test failed P1 at `A_0 = 4` because the preprint's own bound (1e-22 times
the mass) is below double precision; amendment A2 fixed the criterion, not the
hypothesis, and the grid's `J` values are unchanged. No grid result has been
produced yet. Commits on the branch: ACTIVE line, protocol + seeds,
instrument + A1, A2.

## Next steps
1. `cd suite && ./target/release/examples/zhang_scale_groups_run > ../ecdlp-ideas/zhang-l-half-sphere-sums-20261216/zs2-scale-groups/tables.raw`
   and `-- --jsonl > .../results.jsonl` (about 1-3 minutes; the d = 3 cells
   dominate).
2. Read P1 first, then the control: if the equal-mass control does not report
   `gamma ~ d`, the run is void by the protocol.
3. Then P2/P3/P4 decide H0 against H1/H2. Write `REPORT.md`, `TABLES.md`,
   figures, `REPORT.pdf`; tick the ACTIVE line; mark PR #2973 ready; merge.

## Blockers
- Shared `research-kb` MCP server and CLI unavailable this session, so no
  novelty claim is made anywhere in ZS-1a, the constant map or ZS-2.
- No `aws` binary in this runtime: the artifact store cannot be pushed to, so
  data files over 64 KiB stay out of Git (regenerated, SHA-256 in `build.log`)
  and the `large-file-ok` label carries the PDF.
- Numerics are double precision; the preprint's own error bounds at its `A_0`
  are far below that floor, which is why A2 exists.
