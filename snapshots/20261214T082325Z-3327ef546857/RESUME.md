# Resume research/s4-projection-20261214 after #2846
## Goal
Halve products and additions on the 39 matched cases, with no additional inversions.
## Lead / hypothesis
Project only needed ordinary monomials, memoize repeated partial sums, and combine after projection.
## Spec
suite/research/s4_projection_20261214/protocol.txt freezes accounting and cases.
## State
Compare #2846 cost rows and #2844 byte hashes. Use /tmp/T749 for reproduction.
## Next steps
Run ./replay.sh in the research directory once present. Use exp build and exp compute locally.
## Runs in flight
No outstanding local jobs at this checkpoint. Check PR #2847.
## Stop and success conditions
Check all stage counts and table bytes independently. Preserve ideal and closure on 106483 cases. Report any missed budget.
