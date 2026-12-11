# Resume: cryptanalysis @ feat/supersingular-vectorization-20261211 — COMPLETE

## Goal (done)
Implement the HyperSolver paper's (Panny–Rueger–Sferlazza–Udovenko, Dec 2026)
§4 "vectorization" phase in Rust: the second Delfs–Galbraith phase — a
meet-in-the-middle over action boxes (Definition 4.1 / Algorithm 3) that finds
the horizontal F_p-isogeny path between two F_p-rational supersingular curves,
reusing the merged (2,3)-ladder module's machinery.

**Merged**: PR #2599, merge commit `ea11f9d60` on main (2026-12-11T23:19:59Z),
auto-merged after the required checks (`store`, `gate`, `records`) passed on
head `117da3e81`.  Conductor: work recorded and finished under T-187
(`verifying`); T-185's attempt expired mid-chase — see "Conductor" below.

## What landed

- `suite/src/cryptanalysis/modular_polynomial.rs`: `phi_prime(l)` — exact
  `Phi_l` for every prime `l ≤ 17` via the q-series linear solve (symmetric
  coefficient pairs; Laurent orders `K ∈ [−(l+1)², 8]`), solved mod the
  Mersenne primes `2^521−1` / `2^607−1`, centered lift, exact Z verification.
  Phi_2/Phi_3 reproduce the shipped tables coefficient-for-coefficient;
  Phi_5/Phi_7 compute and verify.  Key bug fixed en route: `solve_moduli`
  computed `2 << 521 = 2^522` (composite) instead of `2^521 − 1`, so Fermat
  inverses were invalid and kernel/rank were garbage.
- `suite/src/cryptanalysis/supersingular_ladder/modular.rs`: `phi_table`
  generalised to any prime level (cached).
- `suite/src/cryptanalysis/supersingular_ladder/vectorization.rs` (new):
  `fp_l_neighbours` (all F_p-rational roots of Phi_l(X, j) — the j-level
  superset of the paper's oriented ideal actions, recorded deviation),
  `ActionBox` BFS with per-prime budgets + non-backtracking steps,
  `mitm_path` (deterministic splice), `verify_path`, seeded `random_fp_walk`.
- `suite/examples/hypersolver_vectorization_demo.rs`: end-to-end demo at
  p = 999983 (11 mod 12; the ladder demo's p = 1000003 cannot host an
  F_p-rational walk from 1728 — no F_p 3-neighbour there; scan evidence in
  the report).
- `research/hypersolver-vectorization-20261211/REPORT.md`: scope, deviations,
  evidence, bugs found, follow-ups.
- 17 new tests (7 vectorization + 10 modular_polynomial), all passing; full
  lib suite green except the known pre-existing highgenus plane-trigonal
  seeded regression (problems/highgenus-plane-trigonal-seed-regression.md)
  and a load-flaky koblitz gate test that passes standalone.

## CI notes (reported on the PR)

- The only failing check was `cppcheck` (analysis workflow):
  `tools/pqbias/generators/wolfssl/gen.c:51 unusedStructMember` — from the
  already-merged pqbias work (428c05259), not this PR (no C files in the
  diff).  Reported in
  https://github.com/isogeny-labs/cryptanalysis/pull/2599#issuecomment-7638396376
  for the pqbias thread.  Not a required check; did not block the merge.
- `docs/ACTIVE.md` conflicted twice with main (lines from other sessions);
  resolved by union per AGENTS.md, every session's line kept.  The task line
  is ticked.

## Conductor

- T-185 was claimed (fencing epoch 1) but its lease expired mid-merge-chase
  and the attempt went back to `queued`; it cannot be finished from here and
  `coord_checkpoint` fails from this OpenCode runtime ("no Claude Code
  transcript for /home/adamburan/work/wt-hypersolver-20261210 has been
  written since 2026-11-11" — this session runs under OpenCode).  T-185's
  work is fully recorded in PR #2599 and T-187; the task should be cancelled
  or left to expire (another session must not redo it).
- T-187 (auto-created via `coord_start_work` while closing out) was reported
  and finished with `outcome: succeeded`, commit `ea11f9d60`; its status is
  `verifying`.

## Follow-ups (recorded in REPORT.md, not started)

- Oriented ideal actions proper (class-group / ideal arithmetic; this
  implementation works at the j-invariant level over the verified superset).
- Live ladder→MITM endpoint wiring (orientation transport of the distinguished
  witnesses).
- §5 CUDA layer; §6 quaternion post-processing; incremental alternating box
  growth; levels > 17 (CRT / p-adic lifting).

## Commands (from `suite/`)

```sh
cargo test --release --lib supersingular_ladder::vectorization
cargo test --release --lib modular_polynomial
cargo run --release --example hypersolver_vectorization_demo
```

## Stop and success conditions

All success criteria met: (a) phi_prime reproduces the shipped Phi_2/Phi_3
and passes exact q-series verification for l = 5, 7; (b) MITM returns verified
paths on seeded fixtures (depths 4, 6, 8; demo depth 8) with the fixture
endpoints; (c) files clippy/fmt clean, PR ready, auto-merged, merge commit
verified on main.  Nothing in flight.