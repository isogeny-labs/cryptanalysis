# Resume: research/s4-widepanel-20261213, PR #2812

## Goal

Extend the S4 direction panel (#2793) to widths 14 and 15: test whether the
one-row regularity drop and the evaluation-at-a-projective-direction
explanation (quadratic restriction) persist at larger widths. Stacked on
research/s4-direction-20261213 (PR #2793); retarget to main once it merges.

## Lead / hypothesis

From ../s4_collision_20261213/README.md ("why one direction survives") via
PR #2793: 33 of 35 codimension-one gaps are evaluations at the line direction
of the quadratic restriction S4(7,y,z,t) = a^2 (b z + c)^2 with y = 7+5/(t-7).
At widths 14-15 every y for t != 7 satisfies y < w (all twelve values <= 12),
so all twelve S4 cases per width should show the unique line direction
[1, 7+y, 7y], including the width-11 exceptions t=5,8 (y=11,12) which had
flattening rank three there. Predictions P1-P6 are frozen in
suite/research/s4_widepanel_20261213/protocol.txt before the run.

## Spec

suite/research/s4_widepanel_20261213/protocol.txt (frozen predictions),
inputs.sha256 (pins bucket_check, row_span, threshold, one_round, collision
and direction result files and sources). Generator: main.rs, re-deriving the
direction helpers on the pinned threshold machinery; the width-9 replay must
reproduce the published #2793 rows byte for byte before wide rows are trusted.

## State

Code committed (bee594eec). Build of the test binary /tmp/T695test in flight
(exp build). No results yet. Panel: widths 9 (replay), 14, 15; t=0..12 plus
controls r4 and r4+u per width; caps w-4..w-1; one-row test at cap w-3.

## Next steps

1. Build: exp build -- rustc --edition=2021 -C opt-level=1 -C overflow-checks=yes --test main.rs -o /tmp/T695test
2. Staged runs from the suite directory:
   WIDEWIDTH=9  exp compute -- /tmp/T695test --exact widepanel --nocapture > /tmp/T695r9
   WIDEWIDTH=14 exp compute -- /tmp/T695test --exact widepanel --nocapture > /tmp/T695r14
   WIDEWIDTH=15 exp compute -- /tmp/T695test --exact widepanel --nocapture > /tmp/T695r15
   (full run without WIDEWIDTH prints all three widths behind one header)
3. Compare /tmp/T695r9 rows against ../s4_direction_20261213/results.csv (width-9 block).
4. Assemble results.csv (header + 45 rows), write README.md, report.py/svg/pdf,
   mint the PCC data claim (domain: non-ecdlp, evaluator: widepanel, pin main.rs),
   tick docs/ACTIVE.md, mark PR #2812 ready, retarget to main after #2793 merges,
   enable auto-merge.

## Runs in flight

/tmp/T695test build (exp build cgroup, started ~18:35 PST). Panel runs not
started yet; they follow the checkpoint gate.

## Stop and success conditions

Success: width-9 replay matches all 15 published rows byte for byte; widths
14/15 complete with all internal assertions passing (endpoint identity, rank
identity, expected directions for t != 7, monotone regularities); results,
README and claim land on the PR. Stop and diagnose any assertion failure: a
failed expected-direction assertion at a wide width is a finding (the
evaluation pattern breaks), not a code bug, unless the width-9 replay also
fails. Report every row and cost; no timing claims.