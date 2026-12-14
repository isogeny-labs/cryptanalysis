# Resume: research/s4-direction23-20261213, PR #2826 — MERGED

## Goal

Field-generic S4 direction panel over F23 at widths 14-15: does the one-row
drop and the evaluation-at-a-projective-direction pattern persist at the
widths F13 could not reach?

## Outcome — MERGED 2026-12-14T11:51:17Z, merge commit 374ba9e58

All three workstream PRs are now in main:
- #2812 (widthcap): the F13 Hasse grid caps at width 13 — merged.
- #2820 (fieldcap): the cap is the field prime; F17 spans to width 17;
  deficit(p+r) = sum_{j=1..r}(p+j) — merged.
- #2826 (direction23): the F23 direction panel — all 27 codimension-one
  cases at widths 14-15 drop to w-1 via u^(w-3), every gap is a projective
  evaluation; the restriction identity S4(4,y,z,t) = a^2(bz+c)^2 with
  y = 4 + 3/(t-4) holds for all t != 4 and every observed direction is the
  line direction [1, 4+y, 4y]; the F13 replay control reproduced all 75
  published rows byte for byte. Claim PCC-20261214-129fee.

## How the last mile went

The merge needed eight conflict re-merges against codex's rapid merges
(ACTIVE.md keeps every session's line; ledger re-chained via
tools/pcc/ledger_rebase.py --onto origin/main after git checkout --ours;
.resume/RESUME.md stashed and restored with checkout --theirs around each
merge because it is tracked). The gate failure that survived the conflict
chase had two causes, both fixed: a transient S3 outage
(InvalidAccessKeyId, ~11:02-11:12Z, owner-managed key, recovered by 11:40Z)
and an untagged strong-claim word ("verified") in the PR body. Required
contexts are only store/gate/records (~5 min window), not the full suite.

## Next steps

None for this task. Named follow-ups from the README Consequence, unclaimed:
1. Derive the restriction constant k from the exceptional root and the
   curve: (e,k) = (7,5) over F13, (4,3) over F23.
2. Explain the gap-zero coordinates (9 at w=14, 8 at w=15 over F23; shared
   set {6,8,10,15,18,19,20,21}).

## Runs in flight

None.

## Stop and success conditions

Success achieved: PR #2826 merged with all required checks green; merge
commit confirmed on origin/main; both re-merge heads are ancestors of main.