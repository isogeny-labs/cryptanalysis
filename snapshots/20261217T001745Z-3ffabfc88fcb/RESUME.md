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
**ZS-2 is run and reported.** `cargo test --release --lib
cryptanalysis::zhang_scale_groups` = 10 passed, 0 failed; clippy clean on the
module and both examples; the frozen grid ran in 1m47s and its output is
`zs2-scale-groups/tables.raw` (quoted verbatim in `TABLES.md`). Verdict: H0
confirmed, H1 and H2 refuted on the `s = d` family - P1 45/45, the equal-mass
control reads `needed/N_G = 1.000` and `gamma = 0.900/1.799/2.699`, and the
telescope needs `gamma = 1.127/2.221/3.298` at `d = 1,2,3`. Read back through
PR #2970's map that is `nu = 1.78..1.82`, `c = 3.63..3.68`, against the
preprint's `sqrt12`; `c = sqrt6` needs `nu = 4`. ZS-2b (correlated forms,
A3/A4) is void by the protocol's own control rule: A1's equal-mass control
does not transfer to `d > s`. Records written: `REPORT.md`, `TABLES.md`,
`figures/`, `REPORT.pdf`, `build.log`, `build.sh`. ACTIVE line ticked, session
log `docs/session-logs/2026-12-17.md` written.

## Next steps
1. Commit and push the branch; update PR #2973's body with the run report,
   mark it ready for review, add the `large-file-ok` label for `REPORT.pdf`,
   and track it to merge.
2. ZS-3: fix the positive control for `d > s` (renormalise over the restricted
   set, not the ambient lattice) and re-run the correlated family past
   `d = 5`; `nu` rose with `d` there (2.19, 2.48, 2.53) on the void run.
3. Price the three-axis routes below `sqrt6` from PR #2970 that avoid
   `smooth-cutoffs` (cheapest `c = 2.121`, crossover 131 bits), now that the
   two-axis ones are closed on uncorrelated instances. `e_node = 6` is
   untouched.

## Blockers
- Shared `research-kb` MCP server and CLI unavailable this session, so no
  novelty claim is made anywhere in ZS-1a, the constant map or ZS-2.
- The S3 artifact store is unreachable: `aws` was missing (installed with
  `pip install awscli`) and this environment's credentials are rejected by the
  bucket (`InvalidAccessKeyId` on PutObject, 403 on HeadObject). Data files
  over 64 KiB stay out of Git (regenerable, SHA-256 in `build.log`) and the
  `large-file-ok` label carries the PDF.
- Numerics are double precision; the preprint's own error bounds at its `A_0`
  are far below that floor, which is why A2 exists.
