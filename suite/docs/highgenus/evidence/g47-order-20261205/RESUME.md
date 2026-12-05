# Resume: cryptanalysis @ claude/higher-genus-followups-20261205

## Checkpoint status (blocker, 2026-12-05)
`scripts/checkpoint.sh gate` exits 1: the upload token in this environment
(`CHECKPOINT_UPLOAD_TOKEN`) expired at 2026-11-12T04:12:09Z, so nothing could be
uploaded to S3. Minting a new token needs AWS credentials that this session
should not repurpose for a write token, and the Git-ref transport
(`refs/heads/checkpoints/...`) would create a remote branch this session is not
cleared to push to. The run was therefore started without an uploaded checkpoint.
Compensation: this note is committed to the PR branch (an authorised remote), the
relation files are append-only and resumable on the session VM (`/home/user/g47/`),
and the code, seeds and exact commands are in the PR. The 2026-11-21 panel runs
(PR #1884) had no checkpoint at all.


## Goal
Finish the genus-47 hyperelliptic index-calculus run over F_3 that PR #1884 left
unfinished (a 2 h background cap stopped it), on the exact seeded curve, and
correct "order" to "candidate lattice index" in `suite/docs/highgenus/RESULTS.md`
(ORDER_CERTIFICATION_AUDIT.md). Draft PR: isogeny-labs/cryptanalysis#2307;
trunk tracking PR: isogeny-labs/workspace#419 (also carries a `bin/ws bump
cryptanalysis`, done). Authorised scope: toy/synthetic instance, a random curve
over F_3, nothing operational.

## Lead / hypothesis
Not a new lead: functional verification of Enge-Gaudry index calculus at genus 47
(`suite/src/highgenus/ic.rs`). Question: with a factor base of the 492 places of
degree <= 7, does a relation set of ~1.4x the places give a lattice index that is
stable under dropping relations, killed by every place that occurs, with a prime
factor N of 20..60 bits in which a planted logarithm is recovered and verified?
Success = all of that. A failed or unstable index is reported as such, not as an
order. No speed claim. [pcc:unverified]

## Spec
- Curve: `/home/user/g47/g47_f.txt` (coefficients of f, constant term first, degree
  95, 63 nonzero terms), p = 3, bound B = 7. It is the curve of
  `suite/docs/highgenus/panel/probe.jsonl` (genus 47, p 3, seed 1), parsed from
  its printed polynomial. Source commit of the tool used: PR branch head.
- Instrument: `suite/examples/highgenus_order.rs` (collect / merge-order / solve) over
  `suite/src/highgenus/relfile.rs`; built with
  `cd suite && cargo build --release --example highgenus_order`
  (binary `suite/target/release/examples/highgenus_order`).
- Why not `ca-ic hec`: its `--relations-file` is only for the fast F_2^k walk
  (rejected for p = 3, checked on a genus-3 F_7 curve, exit 2) and its order phase
  runs single-threaded before that check. First run aborted: `/home/user/g47/run1.NOTE`.
- Seeds: order workers 1..4, dlp workers 11..14, merge seed 1; the factor base is
  built with a fixed RNG seed 0 and carries a digest in every file header.
- Working directory for data: `/home/user/g47/` (outside git). Smoke test on a genus-23
  F_3 curve: `/home/user/g47/smoke/` (planted k = 15094 recovered, verified).

## State
- Code done, 12 unit tests pass (`cargo test --release --lib -- highgenus::ic:: highgenus::relfile::`),
  committed and pushed to the PR branch (66aae452).
- Found and fixed a defect in `ic::lattice_index`: random row subsets were mostly
  singular, giving inflated multiples (349-bit index on an 85% subset of a curve whose
  index is 37 bits; 2x on a 70% subset). Rows are now chosen independent mod 2^61-1.
  Earlier "order bits" in RESULTS.md (2026-11-21) used the old selection and may be
  inflated; the genus-23 F_3 row recomputes to 37 bits (stable), reported as 38.
- Measured so far for genus 47: planner smoothness 4.7e-6 per trial at B = 7
  (`ca-ic hec inspect`); earlier panel measurement 0.123 ms per trial on one core.
  No genus-47 relations collected yet.

## Next steps
1. Order phase, 4 workers (all cores), each resumable by rerunning the same command:
   `cd /home/user/g47/order && for s in 1 2 3 4; do X=<binary> $X collect --f-file /home/user/g47/g47_f.txt --p 3 --bound 7 --mode order --out o$s.jsonl --seed $s --target 170 --max-seconds 6600 --chunk 1 & done; wait`
2. `merge-order ... --files o1.jsonl,o2.jsonl,o3.jsonl,o4.jsonl --n-bits 20,60 --instance-out inst.json --row-out order.row.json`
   Read: relations rejected = 0, places_not_killed_by_index = 0, index_stable_at_85pct.
   If unstable or rank-deficient, collect more (raise --target, same commands) and merge again.
3. DLP phase: same `collect` with `--mode dlp --instance inst.json --out d$s.jsonl --seed 1$s`, then
   `solve --files d1.jsonl,... --instance inst.json --row-out dlp.row.json`.
4. Copy rows and stats lines to `suite/docs/highgenus/panel/` (names `g47-*`), fix wording in
   RESULTS.md (order -> candidate lattice index, genus-47 row, the defect and its effect),
   add the PR run report, mark #2307 and #419 ready, tick the ACTIVE lines.

## Runs in flight
Order phase, started 2026-12-05T22:16:33Z on the session VM (4 cores): four `highgenus_order collect`
processes (pids 4960..4963, seeds 1..4), each `--target 170 --max-seconds 6600 --chunk 1`, files
`/home/user/g47/o{1..4}.jsonl` under `/home/user/g47/order/` with `.stats` lines, logs `w{1..4}.stderr`.
Check: `wc -l /home/user/g47/order/o*.jsonl` (relation lines + 1 header each); done when each file has
171 lines or the process has exited. If the VM was restarted the processes are gone: rerun the step-1
command, it resumes from the files. Collect: step 2 `merge-order`.

## Stop and success conditions
Budget: about 3 h wall per phase on 4 cores. Stop a phase when the target is met; stop and report
if the observed rate implies more than ~6 h for the phase. Success: merge-order row with 0 rejected,
0 unkilled places, a stable index and a planted N, and a solve row with a scalar-multiplication
verified logarithm equal to the planted k. Anything else is reported as the measured outcome.

## Open questions
- Whether the genus-47 lattice index is the true order of the subgroup the 492 places generate
  (only the stability under subsets is checked, not proven; see the audit).
- The 2026-11-21 rows' indices were computed with the old minor selection (see State).
