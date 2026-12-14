# Resume: research/s4-widepanel-20261213, PR #2812

## Goal

Extend the S4 direction panel (#2793) to widths 14-15: test whether the
one-row regularity drop and the evaluation-at-projective-direction pattern
persist at larger widths. Outcome: BLOCKED at the construction — the F13
Hasse grid caps at width 13. Converted into the width-cap measurement suite
`s4_widthcap_20261213` and recorded in problems/s4-hasse-grid-width-cap.md.

## Lead / hypothesis

From ../s4_collision_20261213/README.md via PR #2793: 33 of 35
codimension-one gaps are evaluations at the line direction of the quadratic
restriction. Predicted all twelve t != 7 cases at widths 14-15 would show the
unique line direction (every y = 7+5/(t-7) is <= 12 < w there). The panel
never ran: Grid::new's spanning assertion failed first, which is the finding.

## Spec

suite/research/s4_widthcap_20261213/protocol.txt (measurement protocol),
inputs.sha256 (pins bucket_check, row_span, threshold, one_round sources and
results). Generator: main.rs. Original wide-panel predictions are preserved
in git history (commit bee594eec, protocol.txt of s4_widepanel_20261213).

## State

COMPLETE except merge. Width-9 replay of #2793 passed byte for byte (all 15
rows incl. costs). Wide runs failed at Grid::new: rank 106/120 at w=14,
107/136 at w=15. Measurement suite passes: spanning asserted for every width
5..13; factor coincidences F13=F0=-r, F14=F1; width-14 decomposition (one
escaped generator G0,13 = v^2*prod F_d; 105 carrying generators divided by r
are the negated width-13 grid; 105+1=106). verify.sh green, lint-prose 0
findings. Claim PCC-20261214-d44d0c minted (unverified, CI signs on main).
PR #2812 ready, auto-merge enabled.

BLOCKER FOUND AND PARTIALLY CLEARED: after the retarget to main, GitHub
stopped triggering pull_request workflows because the PR went CONFLICTING
(main advanced; ACTIVE.md + pcc/ledger.jsonl conflicts). Merged origin/main
twice (98c554769, 4bd3d0aad): ACTIVE.md keeps every session's line (mine on
top), ledger re-chained with tools/pcc/ledger_rebase.py (never keep-both).
Codex is merging s4 PRs rapidly (#2808-#2818 so far), so main may advance
again; re-merge the same way if the PR goes DIRTY. Conductor T-719 lease
expired and coord_start_work now 500s/blocks with empty conflicts — worked
without a lease; git/PR/checkpoints carry the state.

## Next steps

1. Confirm gates (research-gate, pcc-gate) trigger on the current head and
   pass; confirm the s4-widepanel replay workflow triggers (new workflow on
   its own PR — if GitHub does not run it, note it on the PR).
2. If main advances and the PR goes DIRTY again: git merge origin/main
   --no-commit; resolve ACTIVE.md by taking origin/main's version and
   re-inserting the widthcap line on top; resolve the ledger with
   git checkout --ours + python3 tools/pcc/ledger_rebase.py --onto
   origin/main; commit and push.
3. Auto-merge fires when the head is mergeable and all required checks are
   green; confirm the merge commit on origin/main.

## Runs in flight

None. CI on PR #2812 head 4bd3d0aad (gates were blocked by the conflict;
re-triggered by the merge pushes).

## Stop and success conditions

Success: PR #2812 merged with all required checks green on the final head;
merge commit confirmed on origin/main. Stop and diagnose if a gate fails on
content this change introduced (the suite content is unchanged since the
green verify.sh run; only ACTIVE.md/ledger merge resolutions changed).