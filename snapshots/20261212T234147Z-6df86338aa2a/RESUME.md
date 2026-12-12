# Resume: cryptanalysis @ claude/focused-faraday-kdx3qw

## Goal
Make point lifting a possibility for relation finding in index calculus (owner, 2026-12-12): express rational point lifting (xedni mechanism) as an `ic bench` decomposition oracle so it runs under the trunk lead-sweep protocol (`workspace:docs/lead-testing/PROTOCOL.md`) against the fixed `prime-abscissa + mitm` baseline on the pinned fields at m = 2..9, and measure its relation yield and its ceiling. Draft PR #2723 (this repo), trunk PR workspace#739. Toy and public roster instances only. Every number `[pcc:unverified]`.

## Lead / hypothesis
Trunk lead specs `workspace:docs/lead-testing/leads/LIFT-01-bounded-point-lifting.json` (lift arm) and `LIFT-01c-bounded-modp-control.json` (finite-field ceiling). A relation over Q on the lift curve reduces to the same bounded relation modulo p, so the lift arm cannot return a relation the control misses; the measured quantity is the lift realization rate (`lift_exact_certified / lift_candidates`) and the cost ratio to the baseline. Prediction (JKSST conditional obstruction): realization rate 0 at every m on both phase-1 instances.

## Spec
Oracle `lift-bounded` in `suite/src/cryptanalysis/ic_framework/lift_bounded.rs`: pairs of base abscissae, signed coefficients |c1| + |c2| = m, lifts x + p u, y + p v with u, v in [-J, J] (`shift`), lift curve y^2 = x^3 + a2 x^2 + a4 x + a6 through the three lifted points, sieve modulo 2^61-1 and 2^62-57, exact BigRational certificate, reduction re-check. Parameters `m`, `mode=lift|modp`, `sieve=p|aux`, `shift=0..2`. Registered in `ic bench --list` and the prime runner. Unit tests: 6 (planted exact lifts at J = 0 and J = 1, negative-ordinate window, sieve agreement, parameter rejection).

## State
Module written and registered; `cargo test --release --lib lift_bounded` 6/6. Clippy gate and `ca-ic` rebuild in progress. Next: trunk `lead_sweep.py catalog --update`, scratch `try` on prime 16, phase-1 `run` of both specs (prime 16 and 18 bits, m = 2..9, registry seeds), bench record here (`tools/benchrec.py`), pcc measurement claim, trunk note `workspace:docs/notes/point-lifting-relation-finding-20261212/` with graph and PDF, results-index record, ACTIVE ticks, both PRs ready.

## Next steps
1. Read `/tmp/claude-0/s/859478339273/scratch/build2.log` (clippy, bench tests); fix and commit `lift_bounded.rs` + `bench.rs` + `ic_framework/mod.rs`.
2. From the trunk: `python3 tools/lead_sweep.py catalog --update`, `try --prime 16 --factor-base prime-abscissa:size=40 --oracle lift-bounded --m 2..4 --baseline`, then `run docs/lead-testing/leads/LIFT-01*.json --phase 1 --jobs 2`.
3. Record: bench record + raw cell files (S3 upload blocked: no AWS CLI or credentials in this container), pcc claim, trunk note, results index, session logs, tick ACTIVE lines, mark PRs ready, auto-merge, track CI.

## Runs in flight
None. (The release build / clippy run is a build, not an experiment.)

## Stop and success conditions
Success for this task: lifting is runnable under the protocol, both phase-1 sweeps complete or record their resource limits, and the realization rate and cost ratios are reported per cell with the counting-bound ceiling. An obstruction (realization rate 0) is an outcome. Stop at the registry's wall and memory limits; never read a kill as a negative result.

## Blockers
- S3 checkpoint push and raw-data upload: no AWS CLI, credentials or upload token in this container (recorded; the local RESUME.md is committed on the branch instead).
- research-kb MCP not connected; `scripts/research-kb` finds no executable. Prior art taken from files on disk and the KB receipts in `crypto#7826` section 8.
