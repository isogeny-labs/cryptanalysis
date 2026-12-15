# Resume cryptanalysis #2933
## Goal
Verify the chained CM19 transfer on the fixed F7 model.
## Lead / hypothesis
Mixed inverse, iterates, extension fields and primitive lines in crypto #3904.
## Spec
research/cm19_complement_20261215/PROTOCOL.md. No paid runs.
## State
A through M in the study, including strict lint failures and the post-format rebuild. All earlier isolated worktrees are integrated. N source in suite/tests/cm19/lines.rs.
## Next steps
Inspect scratch cm19-n and archive the combined target. Update #2933 and crypto #3904. Keep blocked lint distinct from successful tests.
## Runs in flight
N combined target.
## Stop and success conditions
Reject any failed controls. No PCC or time claim.
## Open questions
Proper Jacobian instance and full costs. No KB clearance.
