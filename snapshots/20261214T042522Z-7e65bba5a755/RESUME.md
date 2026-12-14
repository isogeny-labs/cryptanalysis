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

COMPLETE. Width-9 replay of #2793 passed byte for byte (all 15 rows incl.
costs) before the wide runs. Wide runs failed at Grid::new: rank 106/120 at
w=14, 107/136 at w=15. Measurement suite passes: spanning asserted for every
width 5..13; factor coincidences F13=F0=-r, F14=F1; width-14 decomposition
(one escaped generator G0,13 = v^2*prod F_d; 105 carrying generators divided
by r are the negated width-13 grid; 105+1=106). verify.sh green, lint-prose
0 findings. Claim PCC-20261214-d44d0c minted (unverified, CI signs on main).
PR #2812 retargeted to main, ready, auto-merge enabled. problems record +
index row landed. HEAD 7e65bba5a.

## Next steps

None for this task — track PR #2812 to merge (CI: research-gate + the new
s4-widepanel replay workflow). The owner chooses the unblocking route for
widths > 13 (F17 panel vs repeated-node generalization) per the problems
record.

## Runs in flight

None. CI on PR #2812 head 7e65bba5a.

## Stop and success conditions

Success achieved: cap measured, decomposition asserted, PR ready. Remaining
obligation: merge (auto-merge will fire when checks pass) and confirm the
merge commit.