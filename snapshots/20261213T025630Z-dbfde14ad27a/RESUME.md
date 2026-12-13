# Resume

## Goal
Point lifting for index-calculus relation finding, iteration 2: does the lift
window pay?  (Owner task 2026-12-12; iteration 1 merged as cryptanalysis
697043a4f / 7adbb23d2 and workspace b339c5c4.)

## Lead / hypothesis
LIFT-02 (workspace:docs/lead-testing/leads/LIFT-02-lift-window.json,
preregistered in workspace#747 commit 631f37f5): the `lift-bounded` oracle at
shift = 1 tries (2J+1)^6 = 729 prescribed lifts per candidate instead of one.
Mechanism: for m = 2 exactness is one vanishing determinant
p*(D0 + L(u,v) + p*Q(u,v)), so a window gives 729 draws over a range of order p
while the work rises 729x.  Predictions P1-P4 and the kill are in the spec.

## State
cryptanalysis PR #2735 (branch claude/lift-window-179712948523800): the
lift_exact_certified_naive counter and naive-first window ordering, 7 module
tests, 12 bench tests, clippy clean, ca-ic rebuilt.  workspace PR #747 (branch
claude/lift-window-1797129515292): the preregistered LIFT-02 spec.
Scratch (not evidence): 16 bits, m = 2, 20k trials: 847 bounded relations,
6 certified at shift = 1 against 1 at shift = 0, 613,594 cells in 0.4 s.

## Next steps
1. Phase-1 run of LIFT-02 into
   workspace:docs/notes/lift-window-20261213/runs (cell wall 1800 s is ample:
   16-bit m = 9 is about 12 s per repeat, 18-bit m = 9 about 30 s).
2. Paired comparison against the recorded shift = 0 census
   (docs/notes/point-lifting-relation-finding-20261212/runs/LIFT-01-*/20261213T003254Z-phase1):
   same fields, seeds and budget, so the bounded relation census must match (P4).
3. Record: note with graph and PDF, results index, bench record, pcc claim,
   session logs, ACTIVE ticks, both PRs ready with auto-merge.

## Stop conditions
Kill: certified(J=1) < 729 * certified(J=0) with a rising cost per certified
lift.  Promote to phase 2 only on the spec's stated condition.

## Blockers
research-kb MCP not connected; no AWS credentials (raw data hashed in Git, S3
upload left to a credentialed session); the checkpoint uses the Git transport.
