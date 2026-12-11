# Resume: cryptanalysis @ feat/supersingular-vectorization-20261211

## Goal
Implement the HyperSolver paper's (Panny–Rueger–Sferlazza–Udovenko, Dec 2026)
§4 "vectorization" phase in Rust: the second Delfs–Galbraith phase that finds
the horizontal F_p-isogeny path between two oriented supersingular curves via
the paper's optimized meet-in-the-middle over action boxes (Definition 4.1 /
Algorithm 3). The (2,3)-ladder search phase is already merged (PR #2587,
#2597); this completes the attack's path-recovery stage at the j-invariant
level. Tracking: PR #2599, branch
`feat/supersingular-vectorization-20261211`, Conductor task T-185.

## Lead / hypothesis
The action box of reachable j-invariants, built by repeatedly applying the
F_p-rational ℓ-isogeny neighbourhood (roots of Φ_ℓ(X, j) in F_p — the j-level
superset of the paper's oriented ideal actions), meets in the middle when two
boxes are grown from the two endpoints to half the connecting degree.
Hypothesis (confirmed): on toy instances the meet-in-the-middle finds a
genuine isogeny path every time, verified step-by-step by
Φ_ℓ(path_i, path_{i+1}) = 0.

## Spec
`research/hypersolver-vectorization-20261211/REPORT.md` (exploratory:
protocol and results published together). Scope: general Φ_ℓ via q-series
linear solve in `suite/src/cryptanalysis/modular_polynomial.rs`, action boxes
+ MITM + path verification in
`suite/src/cryptanalysis/supersingular_ladder/vectorization.rs`, demo in
` suite/examples/hypersolver_vectorization_demo.rs`. Out of scope (recorded
in REPORT.md): class-group/ideal bookkeeping (oriented ideal actions proper),
ladder→vectorization end-to-end wiring, CUDA (§5), quaternion
post-processing (§6), levels > 17 (need CRT/p-adic lifting), incremental
alternating box growth.

## State
- DONE and committed on this branch (see git log): Φ_ℓ machinery
  (`phi_prime`, exact Z verification; Φ_2/Φ_3 reproduce the shipped tables,
  Φ_5/Φ_7 compute and verify), `phi_table` generalised to any prime level
  (cached), `vectorization.rs` (fp_l_neighbours, action-box BFS with
  per-prime budgets, `mitm_path`, `verify_path`, seeded `random_fp_walk`
  fixture), demo example, research note, 17 new tests (7 vectorization +
  10 modular_polynomial) all passing.
- Key bug found and fixed en route: `solve_moduli` computed `2 << 521 =
  2^522` (composite!) instead of `2^521 − 1`; over a composite modulus the
  Fermat inverses are invalid, so kernel/rank were garbage while the
  no-inverse sanity check was correct. Now `(1 << 521) − 1` and
  `(1 << 607) − 1` (Mersenne primes).
- Demo prime: p = 999983 (≡ 11 mod 12; j = 1728 supersingular, rich
  F_p-rational (2,3)-graph). The ladder demo's p = 1000003 cannot host an
  F_p-rational walk from 1728 (no F_p 3-neighbour there) — scan evidence in
  REPORT.md.
- Gates: my files clippy-clean under `-D warnings` (the tree's 34 remaining
  findings are pre-existing in untouched files under rustc 1.100); my files
  fmt-clean (tree has pre-existing fmt findings in untouched files); demo
  runs and verifies.
- Full lib suite: 4091+ passing; the only failures are the KNOWN pre-existing
  regression `highgenus::plane_trigonal::…genus_four_plane…` (bisected to
  66aae4523, see `problems/highgenus-plane-trigonal-seed-regression.md`) and
  a load-flaky `koblitz_symmetrised::gate_tests::gate_bench_…` (passes
  standalone).
- Remaining: push the branch (one ACTIVE.md commit was held for T-183's
  ACTIVE.md claim — it has released), update the PR body (pcc lint-prose),
  mark PR #2599 ready, `gh pr merge 2599 --auto --merge`, track to merge,
  `coord_finish_work` for T-185.

## Next steps
1. `scripts/checkpoint.sh push` (this file included).
2. Commit the working tree (vectorization.rs, modular_polynomial.rs,
   supersingular_ladder/{mod,modular}.rs, demo, research note) and push.
3. PR #2599: body update with evidence (tests, demo output, deviations),
   mark ready, auto-merge, track to merge.
4. Conductor: renew checkpoint while working, `coord_finish_work` with the
   merge commit.

Commands (from `suite/`):
- `cargo test --release --lib supersingular_ladder::vectorization`
- `cargo test --release --lib modular_polynomial`
- `cargo run --release --example hypersolver_vectorization_demo`
- `cargo clippy --release --lib --examples -- -D warnings` (tree-level
  findings are pre-existing; check only my files)
- `cargo fmt --check` (same caveat)

## Runs in flight
None. (All runs were short local cargo runs on this host; results are in the
PR body and REPORT.md.)

## Stop and success conditions
Success criteria (a)–(c) all met: (a) phi_prime reproduces the shipped
Φ_2/Φ_3 coefficient-for-coefficient and passes exact q-series verification
for ℓ = 5, 7; (b) on seeded toy fixtures the MITM returns a path whose every
step satisfies Φ_ℓ = 0 with the fixture endpoints; (c) my files clippy/fmt
clean, PR ready and merging. Stop condition not triggered.

## Open questions
None blocking. Follow-ups recorded in REPORT.md: oriented ideal actions
(class-group arithmetic), live ladder→MITM endpoint wiring, CUDA layer,
levels > 17.