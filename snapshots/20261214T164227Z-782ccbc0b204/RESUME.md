# Resume: cryptanalysis @ research/prime-graeffe-membership-20261214

## Goal
Answer the cost question of `LEAD-ICP-shared-coefficient-membership`: is membership of
*all* roots of a monic polynomial `C` of degree `m` in a Kummer or Dickson tower factor
base `V = {x in F_p : M_t(x) = c_top}` testable by `t` Graeffe steps in `O(t m^2)` field
operations, with exact agreement against root-finding and the quotient-ring tower test,
and does the symbolic (unknown-coefficient) system share the quotient-ring tower's
degree growth? Prime-field index-calculus workstream, wave 3. Worktree
`/home/adamburan/work/wt-prime-graeffe-membership-20261214`, branch
`research/prime-graeffe-membership-20261214`, draft PR
https://github.com/isogeny-labs/cryptanalysis/pull/2884, Conductor task `T-788`.

## Lead / hypothesis
Lead source: the orchestrator brief for wave 3 of the prime-field IC workstream, and the
README frozen in `research/prime_field_graeffe_membership_20261214/README.md` (commit
`ec4cdba21`). The adjacent, already-measured lead
`research/prime_field_qrs_tower_split_20261213/` (PROTOCOL.md section 2, M1) states the
native membership test this lead is the cost question for: "All roots of `C` lie in `V`
iff `C | M_t - c_top` iff the tower `R^(0) = x`, `R^(k+1) = (R^(k))^2 (-2) mod C` ends at
the constant `c_top`." Hypothesis: the Graeffe transform `G(C)(x^2) = (-1)^m C(x) C(-x)`
(Kummer step), composed with a Taylor shift `x -> x + 2` (Dickson step), decides the same
membership in `t` steps and fewer field multiplications, and the two symbolic towers share
a per-level doubling of total degree in the unknown coefficients.
Confirms the lead: exact agreement on squarefree inputs plus a lower multiplication count.
Kills the lead: any disagreement with root-finding on a squarefree input (falsifier F1),
or a per-step cost whose fitted exponent in `m` falls outside `[1.8, 2.2]` (F2).
Expected genuine gap: the quotient-ring test is *strictly stronger* -- it also enforces
squarefreeness (`M_t - c_top` is squarefree), which the Graeffe test does not. Preregistered
as prediction P2 / falsifier F4.

## Spec
Protocol: `research/prime_field_graeffe_membership_20261214/PROTOCOL.md` (frozen before any
measurement). Seeds: `research/prime_field_graeffe_membership_20261214/SEEDS.json`,
schema `experiment-seeds/v1`, PRNG splitmix64 v1, root
`5be2ffb044aff8e0beedaefa15c5121a2690038b5ca281cdd1425aa0d2600327`, child streams derived as
`SHA256("<stream-name>" || root)`.
Instances (public synthetic toy fixtures, reused from the adjacent lead so the two are
comparable): K1 Kummer `p = 12289`, `y^2 = x^3 + 3x + 9`, `n = 12143`; D1 Dickson
`p = 8191`, `y^2 = x^3 + 3x + 2`, `n = 8219`; K3 hold-out Kummer `p = 40961`, `a = 3`,
`b` and `n` derived by the binary after the freeze commit.
Arms: `graeffe` (candidate), `qring` (strongest existing native baseline, the adjacent
lead's test), `rootfind` (Cantor-Zassenhaus + per-root tower), and matched same-target
negation-map Pollard rho in the same binary and process (context anchor only).
Cost boundary: exact `F_p` mul / inv / add counters inside the membership call, cold per
call; factor-base construction reported separately and never netted out.

## State
Protocol and seeds frozen and committed (this checkpoint accompanies that commit).
Conductor `T-788` claimed, scope `dir:research/prime_field_graeffe_membership_20261214`
write_exclusive, PR #2884 linked. `git config core.hooksPath .githooks` enabled.
No measurement has been taken yet: no cell has been run, no counters exist, every number
owed by this lead is still unmeasured. Nothing is half-built beyond the frozen documents.
Raw output, once produced, lands in
`research/prime_field_graeffe_membership_20261214/data/` (per-cell JSONL) and
`results-summary.json`, with bytes over the policy threshold pushed to the private store
`isogeny-labs/artifacts` (S3 is not to be relied on, owner direction 2026-12-14).

## Next steps
1. Build the standalone zero-dependency crate (no measurement yet):
   `cd /home/adamburan/work/wt-prime-graeffe-membership-20261214/research/prime_field_graeffe_membership_20261214/native/graeffe-membership && cargo test --release && cargo clippy --all-targets -- -D warnings`
2. Run the frozen panel (single thread, pinned, 4 GiB cap):
   `cd /home/adamburan/work/wt-prime-graeffe-membership-20261214/research/prime_field_graeffe_membership_20261214 && taskset -c 22 ./native/graeffe-membership/target/release/graeffe-membership run --protocol PROTOCOL.md --seeds SEEDS.json --out data`
3. Symbolic degree-growth levels and the secondary msolve cells, same binary,
   `--stage symbolic` and `--stage msolve` (msolve 0.9.4 at `/usr/bin/msolve`, 60 s timeout).
4. Emit `results-summary.json`, `report.svg`, `report.pdf` from the binary (`--stage report`).
5. Lean: `research/prime_field_graeffe_membership_20261214/lean/` (core Lean 4 only,
   toolchain `leanprover/lean4:v4.35.0`), `lake build`, `#print axioms` receipt, 0 sorry.
6. REPORT.md, session-log entry, artifacts-store push, then `gh pr ready 2884` and
   `gh pr merge 2884 --auto --merge`, then track to merge and `conductor task done T-788`.

## Runs in flight
none

## Stop and success conditions
Budget: single thread on CPU 22 only (never CPUs 0-3 / 32-35), under 4 GiB RSS, msolve
timeout 60 s per call, symbolic level timeout 120 s; censored cells are kept and reported,
never dropped or rerun for a better number.
Success: every registered cell run or censored, with the preregistered predictions P1-P5
each resolved by measurement and the decision recorded as positive /
negative-for-this-protocol / obstructed / inconclusive.
Failure (lead dies): falsifier F1 -- any `graeffe` vs `rootfind` disagreement on a
squarefree input. Other falsifiers F2-F4 close individual predictions, not the lead.
Stop rule: no cell is added to the panel after outcomes are seen; no seed is rerolled.

## Open questions
Whether the quotient-ring test's extra strength (it rejects repeated abscissae for free)
is worth more to the index-calculus pipeline than the Graeffe test's lower multiplication
count, since the adjacent lead relies on exactly that squarefreeness to kill the `m!`
root-ordering multiplicity. The membership test is one inner step of relation collection:
no end-to-end or sub-rho claim follows from any ratio measured here, and no `PCC-*` id is
minted (no coordinate-input evaluator is built).
