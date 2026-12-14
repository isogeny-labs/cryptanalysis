# Resume: research/s4-fieldcap-20261213, PR #2820

## Goal

Field-generic Hasse grid cap measurement over F17: prove the grid spans R_w
for every width up to the field prime (so widths 14-15 become reachable, the
F13 cap of PR #2812 being a field-size effect), measure the deficiency past
the cap against the growth formula deficit(p+r) = sum_{j=1..r}(p+j), and
assert the r=1 duplicate-node decomposition at width p+1.

## Lead / hypothesis

From problems/s4-hasse-grid-width-cap.md (PR #2812): the F13 cap is caused by
nodes repeating residues mod 13. Over F17 the cap should be 17. Frozen
predictions P1-P4 are in suite/research/s4_fieldcap_20261213/protocol.txt,
including the F13 control (deficiencies 14 and 29 at widths 14, 15 must
reproduce #2812 by a second, independent implementation).

## Spec

suite/research/s4_fieldcap_20261213/protocol.txt; generator main.rs
(self-contained field-generic re-implementation; no pinned includes — the
F13 core cannot be modified because every s4 suite pins it by SHA-256).

## State

Code written. Build/run in flight. Conductor T-719 still holds the ledger/
claims scopes and coord_start_work 500s/blocks on attach — working without a
lease; the PR and checkpoints carry the state. PR #2812 status: merge conflict
resolved twice, S4 widthcap replay workflow passed, pcc-gate re-running after
the body wording fix (strong-claim word 're-verified' removed).

## Next steps

1. Build: exp build -- rustc --edition=2021 -C opt-level=1 -C overflow-checks=yes --test main.rs -o /tmp/T697test
2. Run: exp compute -- /tmp/T697test --exact fieldcap --nocapture > /tmp/T697out.out
3. Assemble results.csv from the output; write README.md, report figure,
   verify.sh; mint the PCC data claim (domain: non-ecdlp, evaluator: fieldcap);
   tick docs/ACTIVE.md; mark PR #2820 ready and enable auto-merge.
4. Track both PRs (#2812 merge, #2820) to completion; if main advances and
   either PR goes DIRTY, re-merge (ACTIVE.md: keep every line; ledger:
   checkout --ours + tools/pcc/ledger_rebase.py --onto origin/main).

## Runs in flight

None yet; build starts after this checkpoint push.

## Stop and success conditions

Success: F13 control reproduces #2812 (deficiencies 14, 29); F17 spanning
asserted for every width 9..17; growth formula holds at r=1,2,3 over F17
(18, 37, 57); r=1 decomposition asserted at width 18 (171 carrying
generators, rank 172). A failed assertion is a finding: record it, do not
silently weaken the prediction.