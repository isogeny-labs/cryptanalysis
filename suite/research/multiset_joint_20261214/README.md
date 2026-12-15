# Joint support constraints at 37 degree-ten entries

**Support 17 is mandatory.** If a dictionary of 57 scaled singleton forms on these thirteen split F13 fibers has exactly 37 entries of elementary degree ten and all others of degree at most nine, one of the latter has support {3, 30, 211, 225, 277} on the eight large fibers. A different such entry uses support 8 or 19, placing sites 67 and 291 together. A third uses site 93 or 259 on fiber 10. [pcc:unverified]

The minimum remains **37–39**. The [39-entry dictionary](../multiset_completion_20261214/README.md) retains minimum widths, regularity two, 15,005 equation terms and 26,196 coefficients in total. The new exclusions concern the lower endpoint and supply no new construction or runtime estimate. [pcc:unverified]

## Remaining cases

A common low entry has degree at most nine and serves all eight large fibers L = {0, 1, 4, 5, 8, 10, 11, 12}. A pack lists the K common low supports in the enumeration of [#2889](../multiset_twenty_20261214/README.md). None extends to a small fiber. The [parent ledger](../multiset_forced_20261214/ledger.csv) leaves 58 of 472 packs. Group packs of equal size by their union of sites, since they consume the same large memberships and the same number of misses on every small fiber. [pcc:unverified]

| K | Parent | Excluded here | Open packs | Distinct remaining membership sets | Packs with support 16 |
|---:|---:|---:|---:|---:|---:|
| 3 | 3 | 1 | 2 | 2 | 0 |
| 4 | 31 | 7 | 24 | 22 | 4 |
| 5 | 24 | 0 | 24 | 22 | 12 |

At K three only {8, 15, 17} and {15, 17, 19} survive, both requiring six to twelve entries selected on all thirteen fibers by the parent ledger. Among all 50 survivors, only {7, 9, 17, 19} omits both 14 and 15. Eight use both sites 93 and 259. Survival leaves feasibility undecided. [pcc:unverified]

## Reusing a split proof

The [integer checker](test_joint.py) uses [the parent split rule](../multiset_forced_20261214/README.md). Each internal node splits an integer count of low rows serving seven large fibers at q into counts at most q and at least q+1. Each leaf supplies signed adjustments bounded on its path and a price table for memberships, misses and row fees. Membership prices are nonnegative, so allowing omitted memberships in the budget is safe. A negative residual at every leaf rules out the entire pack. [pcc:unverified]

| Excluded pack or pair | Leaves | Largest residual |
|---|---:|---:|
| {6, 8, 9, 15} and {7, 8, 9, 14} | 24 | −31,323 |
| {6, 9, 15, 19} and {7, 9, 14, 19} | 12 | −37,472 |
| {14, 17, 19} | 68 | −8,476 |
| {6, 9, 17, 19} | 6 | −31,431 |
| {7, 8, 9, 17} | 31 | −16,795 |
| {6, 8, 9, 17} | same 31 | −218,809 |

In the first two lines exchanging sites 93 and 259 between supports 6 and 15 gives supports 7 and 14. The exchange preserves every charge. The final two lines have different site unions. Their shared tree works because the checker recomputes the residual for each pack separately. The two initial trees were discovered during follow-up to #2896. Additional trees came from branching on fractional counts in a linear relaxation. Incomplete searches yield no exclusions. [pcc:unverified]

## Small-fiber selections

Among the seven-large low rows, 24 serve at least two small fibers. Each serves exactly two, skips large fiber 12, and uses one of two sets of large sites. Every surviving pack consumes at least one site in {180, 196, 238, 131}. This leaves only {156, 192, 79, 253}. Two rows of that type would both require site 156 on fiber 0. Thus at most one such row is possible. With support 16 even that row is excluded. [pcc:unverified]

There is a related restriction for **six or seven** large selections. Call a row mixed here if it skips 7, selects at least one fiber from {2, 9} and at least one from {3, 6}. Of the 114 mixed low rows enumerated in #2889, the following two families remain after accounting for the prescribed common memberships. [pcc:unverified]

* Without support 16 there are 56 rows using the remaining set of four large sites above. Any two share a membership. With support 16 all 56 are excluded. [pcc:unverified]
* Every surviving pack allows the same two exceptional rows locally. Both have selection mask 6970 and use sites 37, 104, 160 and 281. They differ by choosing {31, 171} or {119, 254}. Only one can occur. [pcc:unverified]

Consequently the local maximum is two, or one with support 16. In the two-row case the checker finds a disjoint pair using seven and six large selections respectively. This costs one extra large miss and fits the K−2 extra misses in every case. These are local bounds before completing the other entries. [pcc:unverified]

## Verification

Run `./replay.sh` in this directory. It verifies the parent hashes, regenerates the determinant and linear-algebra inputs through the parent replay, and reads [141 integer schedules](charges.txt) and the [split trees](trees.json). The signed schedules use the fourteen-line parent format. The replay checks the explicit streams, generic exact covers, residuals, pack counts and mixed-row intersections without a floating-point solver. [pcc:unverified]

Run `lean Joint.lean` and compare the [axiom list](lean-axioms.txt). The [partial formalization](Joint.lean) proves the site exchange, its effect on a strict bound, and the mandatory-support conclusion conditional on the parent alternatives and exclusions, with the exchanged rows listed first. The finite enumerations, price checks and ledger remain outside Lean. [pcc:unverified]
