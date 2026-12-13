# Resume: cryptanalysis @ claude/focused-faraday-kdx3qw

## Goal
Make point lifting a possibility for relation finding in index calculus (owner, 2026-12-12): express rational point lifting (xedni mechanism) as an `ic bench` decomposition oracle so it runs under the trunk lead-sweep protocol (`workspace:docs/lead-testing/PROTOCOL.md`) against the fixed `prime-abscissa + mitm` baseline on the pinned fields at m = 2..9, and measure its relation yield and its ceiling. Draft PR #2723 (this repo), trunk PR workspace#739. Toy and public roster instances only. Every number `[pcc:unverified]`.

## Lead / hypothesis
Trunk lead specs `workspace:docs/lead-testing/leads/LIFT-01-bounded-point-lifting.json` (lift arm) and `LIFT-01c-bounded-modp-control.json` (finite-field ceiling). A relation over Q on the lift curve reduces to the same bounded relation modulo p, so the lift arm cannot return a relation the control misses; the measured quantity is the lift realization rate (`lift_exact_certified / lift_candidates`) and the cost ratio to the baseline. Prediction (JKSST conditional obstruction): realization rate 0 at every m on both phase-1 instances.

## Spec
Oracle `lift-bounded` in `suite/src/cryptanalysis/ic_framework/lift_bounded.rs`: pairs of base abscissae, signed coefficients |c1| + |c2| = m, lifts x + p u, y + p v with u, v in [-J, J] (`shift`), lift curve y^2 = x^3 + a2 x^2 + a4 x + a6 through the three lifted points, sieve modulo 2^61-1 and 2^62-57, exact BigRational certificate, reduction re-check. Parameters `m`, `mode=lift|modp`, `sieve=p|aux`, `shift=0..2`. Registered in `ic bench --list` and the prime runner. Unit tests: 6 (planted exact lifts at J = 0 and J = 1, negative-ordinate window, sieve agreement, parameter rejection).

## State
Oracle committed and pushed (f8bc72453, e0d6d0e4d on PR #2723): `lift_bounded.rs` 6/6 tests, my files clippy-clean (pre-existing lints elsewhere under the local 1.97 toolchain), `ca-ic` rebuilt (bench CLI tests 11/11). Trunk: catalog refreshed (27c356ad), runner records an exhausted trial budget as `exhausted` (039803b4, 40/40 tests). Scratch `try` (not evidence) on prime 16 / size 40 / 20k trials: ~70 counted adds per target at m = 2, ~800 bounded mod-p relations per 20k targets, 1 realized as an exact lift at m = 2, 0 at m = 3, 4. Now running phase 1 of LIFT-01 (lift arm) and LIFT-01c (mod-p control) into `workspace:docs/notes/point-lifting-relation-finding-20261212/runs`.

## Next steps
1. Read `/tmp/claude-0/s/859478339273/scratch/build2.log` (clippy, bench tests); fix and commit `lift_bounded.rs` + `bench.rs` + `ic_framework/mod.rs`.
2. From the trunk: `python3 tools/lead_sweep.py catalog --update`, `try --prime 16 --factor-base prime-abscissa:size=40 --oracle lift-bounded --m 2..4 --baseline`, then `run docs/lead-testing/leads/LIFT-01*.json --phase 1 --jobs 2`.
3. Record: bench record + raw cell files (S3 upload blocked: no AWS CLI or credentials in this container), pcc claim, trunk note, results index, session logs, tick ACTIVE lines, mark PRs ready, auto-merge, track CI.

## Runs in flight
None. (The release build / clippy run is a build, not an experiment.)

## Stop and success conditions
Success for this task: lifting is runnable under the protocol, both phase-1 sweeps complete or record their resource limits, and the realization rate and cost ratios are reported per cell with the counting-bound ceiling. An obstruction (realization rate 0) is an outcome. Stop at the registry's wall and memory limits; never read a kill as a negative result.

## Blockers
- S3: no AWS CLI, credentials or upload token in this container. The checkpoint went through the Git transport (`refs/heads/checkpoints/cryptanalysis/claude__focused-faraday-kdx3qw`); raw benchmark data cannot be uploaded to S3 from here and is kept in the branch with its SHA-256 in the bench record.
- research-kb MCP not connected; `scripts/research-kb` finds no executable. Prior art taken from files on disk and the KB receipts in `crypto#7826` section 8.
