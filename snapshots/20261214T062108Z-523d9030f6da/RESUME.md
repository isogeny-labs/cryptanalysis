# Resume: research/s4-direction23-20261213, PR #2826

## Goal

Field-generic S4 direction panel over F23 at widths 14-15: does the one-row
drop and the evaluation-at-a-projective-direction pattern persist at the
widths F13 could not reach?

## Lead / hypothesis

From problems/s4-hasse-grid-width-cap.md (#2812) and the fieldcap result
(#2820): the grid cap is the field prime. The restriction formula was not
assumed — directions, gaps and one-row outcomes are observations (protocol
Q1-Q4).

## Spec

suite/research/s4_direction23_20261213/protocol.txt; generator main.rs
(field-generic re-implementation mirroring the pinned cost model). F13
replay control: 75 published #2793 rows byte for byte.

## State

COMPLETE. All results in:
- F13 replay: all 75 published rows reproduced byte for byte (validation
  control passed).
- F23 panel: 46 S4 cases (23 coordinates x widths 14, 15) + 2 controls per
  width. 27 codimension-one cases: ALL drop to w-1 via u^(w-3) (trials=1),
  ALL rank-one (evaluation). 17 cases already fill degree w-1 at cap w-4
  (9 coordinates at w=14, 8 at w=15; shared set {6,8,10,15,18,19,20,21}).
  t=4 exceptional: gap 7/8, 6/7 directions growing with width (F13 t=7
  analogue). Controls match F13.
- Restriction identity VERIFIED over F23 for all t != 4: e=4 (root of
  z^3+z+1), y = 4 + 3/(t-4), S4(4,y,z,t) = a^2(bz+c)^2, coeff(4,y) =
  [a,-2at,at^2], coeff(t,t) = [0,b,c], b != 0. Every observed direction is
  [1, 4+y, 4y] (13 at w=14, 14 at w=15, all matching).
- Costs: 27 drops = 5,249,311 incremental multiplications vs 196,222,294
  full next layer.
verify.sh green (rebuild + replay + panel + byte diff), lint-prose 0
findings. Claim PCC-20261214-129fee minted, ledger re-chained. README +
report.svg/pdf landed. HEAD 523d9030f.

Note: PANEL env does not propagate through the exp wrapper (systemd-run);
run() defaults to "all" (replay + panel in one run). verify.sh and the CI
workflow rely on the default.

## Next steps

1. Push, mark PR #2826 ready, enable auto-merge.
2. Track #2812 (widthcap) and #2820 (fieldcap) merges — both were re-merged
   with advanced main and are MERGEABLE pending checks; if DIRTY again, the
   re-merge procedure is in the widthcap/fieldcap RESUME files.
3. Named follow-ups (from the README Consequence): derive the restriction
   constant k from the exceptional root and the curve ((e,k) = (7,5) over
   F13, (4,3) over F23); explain the gap-zero coordinates.

## Runs in flight

verify.sh (rebuild + full run + diff) finishing.

## Stop and success conditions

Success: PR #2826 ready with verify.sh green; the two earlier PRs merged or
tracked. A failed verify is fixed before ready; pre-existing CI failures
(cppcheck ML-KEM C files, induced-transfer-proof) reported with evidence,
not fixed here.