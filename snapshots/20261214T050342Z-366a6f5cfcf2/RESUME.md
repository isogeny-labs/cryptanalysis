# Resume: research/s4-fieldcap-20261213, PR #2820

## Goal

Field-generic Hasse grid cap measurement over F17: prove the grid spans R_w
for every width up to the field prime (widths 14-15 become reachable, the F13
cap of PR #2812 being a field-size effect), measure the deficiency past the
cap against deficit(p+r) = sum_{j=1..r}(p+j), and assert the r=1
duplicate-node decomposition at width p+1.

## Lead / hypothesis

From problems/s4-hasse-grid-width-cap.md (PR #2812). Frozen predictions P1-P4
in suite/research/s4_fieldcap_20261213/protocol.txt.

## Spec

suite/research/s4_fieldcap_20261213/protocol.txt; generator main.rs
(self-contained field-generic re-implementation; no pinned includes).

## State

COMPLETE. All predictions confirmed:
- F13 control reproduces #2812 (deficiencies 14, 29) by a second independent
  implementation, extended to w=16 (45, formula).
- F17 spanning asserted for every width 9..17 (widths 14-15 reachable).
- Growth formula deficit(p+r) = sum(p+j) at r=1,2,3 both fields: 14/29/45,
  18/37/57. Rank past the cap = dim R_p + r (172/173/174 at width 18/19/20
  over F17): one new direction per duplicate node.
- r=1 decomposition asserted exactly at both widths (171 carrying generators
  at p=17, rank 172; escaped generator G_{0,p} = v^2*prod_{d=1..p-1} F_d;
  carrying/r = negated width-p grid).
verify.sh green, lint-prose 0 findings. Claim PCC-20261214-6eff07 minted and
re-chained onto the current main ledger. README + report.svg/pdf landed.
PR #2820 ready, auto-merge enabled. HEAD 366a6f5cf.

PR #2812 status: re-merged with main a third time (7d633c14a, ACTIVE.md +
ledger resolutions); widthcap replay workflow passing; pcc-gate re-running
after the body wording fix; auto-merge armed.

Conductor note: T-719 holds the ledger/claims scopes and coord_start_work
500s/blocks on attach — both PRs worked without a live lease; the task card
records commit 4bd3d0aad as an artifact.

## Next steps

1. Track both PRs to merge (check-ins scheduled 20:48/21:41 PST; if main
   advances and a PR goes DIRTY, re-merge: ACTIVE.md keeps every line,
   ledger via checkout --ours + tools/pcc/ledger_rebase.py --onto origin/main).
2. After #2820 merges, the follow-on stage (named in its README and PR body):
   the F17 direction panel — normal-form algebra, quartic interpolation,
   solution sets and evaluation directions over F17, with the restriction
   analysis redone (exceptional value = root of z^3+z+1: 7 in F13, 11 in F17).
   That answers the original persistence question at widths 14-15 and beyond.

## Runs in flight

None. CI on PR #2820 head 366a6f5cf and PR #2812 head 7d633c14a.

## Stop and success conditions

Success: both PRs merged with all required checks green on their final heads;
merge commits confirmed on origin/main. A failed check on content this change
introduced is fixed; pre-existing failures (induced-transfer-proof is red
repo-wide) are reported on the PRs with evidence, not fixed here.