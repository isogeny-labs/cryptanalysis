# Wild actions for periods 3 and 5

- **Status** investigating [pcc:unverified]
- **Kind** proof gap
- **Affected work** [minimum genus](../proofs/abstract_descent/TAME.md)
- **Next action owner** unassigned
- **Last updated** 2026-12-19

## Problem

The proposed sharp bound of eight for exact isomorphism periods 3
and 5 over odd finite fields needs independent review.

## Evidence and uncertainty

The [last characteristic-three calculation](../proofs/abstract_descent/POSITIVE.md)
links the earlier reductions. Its GAP search leaves two direct products
excluded in the text. Lean covers arithmetic subclaims only.

## What would unblock it

Independently validate the branch bounds, group reductions and
genus-eight example or identify a specific failing implication.

## Next discriminating step

Reconstruct the point stabilizer and Sylow counts directly from the
jump table, including the two-tame-orbit equality case. Check that
the central quotient preserves the necessary order-15 condition.
Compare the resulting orders with the GAP transcript. Any additional
order requires reopening the group search. Agreement would support
the coverage of the enumeration, leaving earlier notes to review.

## Resolution and history

2026-12-18. Unresolved. The tame calculation and order-p bounds are
recorded in draft #3010.

2026-12-18. Both characteristic-seven rows excluded in the linked
follow-up pending review. Characteristics three and five remain open.

2026-12-19. The [small-characteristic note](../proofs/abstract_descent/SMALL-WILD.md)
and positive-genus follow-up supply proposed exclusions for the remaining
rows. Independent review is outstanding.
