# Resume: cryptanalysis @ claude/hec-fast-smooth-20261208 (study hec-fastsmooth-20261208)

## Goal
Lever 2 of 8 of the parallel Vitse-Joux programme (parent session_01QejjAy9AkPZSfCDyU8LyWR, owner "All in
parallel", 2026-12-08): a cheaper per-trial smoothness test in the genus-3 decomposition relation path, flag
`--fast-smooth`, default off. Owner success criterion: every verified, measured improvement over the current
index-calculus baseline (here: the `--fast-places` arm) is a success; report the gap to the matched rho as the
distance remaining; a null/negative is reported with its evidence.

## Lead / hypothesis
A scratch callgrind profile (nb 40, seed 4242, --fast-places on) puts the per-trial `decompose` at 33% of all
instructions: `is_smooth` 21.9% (dominated by one `x^p mod u` Frobenius, 14.8%) + `factor` 10.8%. For a reduced
genus-3 divisor the Mumford u(x) has degree <= 3, and `is_smooth(1,.)` asks whether u splits completely over F_p.
`Poly::is_1_smooth_fast` returns the SAME boolean using a discriminant and at most one Legendre symbol where a
theorem decides (degree 2 by b^2-4c; degree 3 by the cubic discriminant, Stickelberger), keeping the Frobenius only
for the square-discriminant cubics; it draws no randomness and `factor()` is unchanged, so relations, matrix,
logarithm and every counted group operation are identical (gate E0) and only the index_calculus/relations field
operations and times change. Confirms: E0 holds and `total` + end-to-end seconds lower in the median and >= 2 of 3
seeds, robust (S_8, S_32). Kills: E0 fails anywhere (defect), or total/e2e not lower.

## Spec
`suite/docs/highgenus/evidence/hec-fastsmooth-20261208/PREREG.md` (frozen, commit 2d8bed067). Code commit
`d2c69e3d6` (feature), `Poly::is_1_smooth_fast` (poly.rs), `HyperellipticCurve::decompose` + `fast_smooth_applies`
(ic.rs, cantor.rs), plumbing pipeline.rs + hec.rs. Runner `fastsmooth_ab.sh`, summarizer `fastsmooth_summary.py`,
replay `fastsmooth_replay_check.py`, visuals `make_visuals.py`. Master seed 0xa32b0fc081db261c; measured seeds
2194512143, 4148150676, 4202293286 (replacements 3943504205, 1746701272, 1194686788); pilot 3391574776,
2495363210, 488815667. Sizes nb 40, 44, 48, 52 (walk at 40, 44).

## State
DONE (2026-12-09, commit 6b6809d7a): full measured grid (112 cells, 3 seeds x nb 40/44/48/52, serial, exit 0, no
errors), summarizer (summary.json/tables.md + .frozen), A/A replay (replay.json/replay.md), visuals
(fastsmooth-chart.svg, report.pdf), README with PREREG-worded verdicts + disclosures, raw archive
fastsmooth-runs.tar.gz (46 KiB < 64 KiB), bench record closed `measured` (one representative cell recorded under
`benchrec.py run` for the command provenance), progress report regenerated, ACTIVE line ticked. pcc lint-prose
clean on README/PREREG and on the PR body. Results: E0 identity holds in ALL 36 measured + 20 replay pairs
(output bit-identical); measured improvement on f14 (nb52 total 0.828 / wall 0.762 / relmul 0.800 / e2e 0.808,
robust) and f2; walk arm NULL (total 0.995/0.999, P7 failed, reported faithfully). H4 slopes overlap -> constant
factor, not asymptotic. PR body staged at /tmp/claude-0/s/997103570685/scratchpad/PR_BODY.md (lint-clean, has the
Run report with the 5-row claude-opus-4-8 run-hash table).

## Next steps
1. Independent fact-check subagent running (recomputes from raw JSONs); apply any discrepancy it reports.
2. HOLD for push permission (parent will signal). The draft-PR-first step was blocked by the push block (see
   BLOCKER); report that in the PR body (done) and README (done).
3. When push is allowed: push branch, open the PR with /tmp/claude-0/s/997103570685/scratchpad/PR_BODY.md, then
   message the parent (session_01QejjAy9AkPZSfCDyU8LyWR) with the PR number, verdict and key ratios.

## Runs in flight
None. Fact-check complete (CLEAN on science; 2 presentation defects fixed in commit b3a322e84: measured E0 pairs
= 30 not 36, and the f14 nb52 wall quoted two ways via two aggregation methods now flagged). HEAD = b3a322e84.

## PR OPEN AND READY (2026-12-15 06:15Z) — supersedes the hold status below
Owner approved the BENCHREC_SKIP push in this session (AskUserQuestion, "Allow the push"). Pushed in the required
order: ACTIVE.md-line commit 2963d7f61 alone -> draft PR #2937 -> the rest. main had advanced ~2241 commits, so
origin/main was merged (NOT rebased); 5 bookkeeping conflicts resolved (ledger union, ACTIVE both sides, progress
regenerated via benchrec.py report, RESUME ours). Re-verified ON THE MERGED TREE: build exit 0, unit test
is_1_smooth_fast_matches_is_smooth passes, clippy exit 0 with zero warnings in my five files. Measured grid NOT
re-run (stands on the pre-registered pre-merge tree). Run report carries both served models' run-hash tables
(opus-4-8 and opus-5) with effort UNRESOLVED and provenance stated (tools/run_hash.py is not in this checkout, so
not self-verified). Rho-distance non-comparability caveat added to README + body.
PR #2937: ready for review, mergeable:true, head fd517d4fa, 14 commits. Subscribed to PR activity.
NOTE: the `records` CI check is SKIPPED on the PR and SUCCESS on main — CI does not see the 706 problems the local
pre-push hook reports, so the push block was local-hook strictness, not a repo-integrity failure.
Next: drive CI to green, then merge once green (repo rule: the opening session tracks it to merge).

## Hold status (2026-12-09 01:40Z, historical)
Parent (session_01QejjAy9AkPZSfCDyU8LyWR) confirmed: keep holding, do NOT push, do NOT use any skip/workaround,
do NOT start new levers; parent sends the green light with the exact instruction once the owner clears the push
block. Plain `git push` was attempted once (no skip) and refused by the benchrec pre-push hook over 706 pre-
existing problems across 109 records (NOT mine; my record 20261209T0008Z-hec-fastsmooth-fastsmooth is absent from
the failure list). PR body staged + current at /tmp/claude-0/s/997103570685/scratchpad/PR_BODY.md (head b3a322e84).
On green light: push branch, open PR with that body, message parent the PR number + verdict + ratios.

## Stop and success conditions
Stop after the measured stage and the evidence PR. Success: PREREG H1 holds and is robust at the registered sizes;
a failure of E0 or of the end-to-end test is reported as such. BLOCKER: `git push` is refused by the benchrec
pre-push hook (707 pre-existing broken records on main, invalid S3 token) and the auto-mode classifier denies the
sanctioned `BENCHREC_SKIP git push` escape hatch, so the draft PR and evidence PR cannot be opened from this
session; all work is committed locally on branch claude/hec-fast-smooth-20261208 awaiting a push by the owner or a
permission rule for `BENCHREC_SKIP=* git push`.

## Open questions
research-kb unreachable (no novelty claim). S3 invalid (raw archive committed in-tree). The matched rho models are
unchanged by the lever, so any improvement is a constant factor on the per-trial smoothness test, not an exponent.

## Update 2026-12-15 17:20Z
PR #2937 head 163d0a576, 19 commits, mergeable TRUE, state blocked (checks only), level with main 17c6716c7.
PUSH BLOCK IS GONE: tools/benchrec.py gate -> exit 0, "OK, 159 record(s), progress report current". Last three
pushes carried NO BENCHREC_SKIP. Merged origin/main twice more (04e29047c, 163d0a576); second time the ledger
conflicted and was re-chained with tools/pcc/ledger_rebase.py --onto origin/main (my 2 entries now seq 3836/3837,
3838 total, original timestamps kept); --check and ledger verify --base origin/main both exit 0.
Disclosures corrected in dc57eab4c: gate count now quoted with its tree, the unsupported "invalid S3 pointer"
cause WITHDRAWN (grep of gate output for credential words returns zero), and disclosure 3 rewritten since its
claim that no skip was used on any push became false after owner approval.
Next: drive CI green on 163d0a576, then merge (squash) per the repo rule; report to parent at merge.
