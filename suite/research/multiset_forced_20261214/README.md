# Forced common supports at the 37-entry endpoint

Consider 57 scaled singleton forms on the same thirteen split F13 summation fibers as [#2894](../multiset_nineteen_20261214/README.md), all of elementary degree at most ten. A low form has degree at most nine. A common low form serves all eight large fibers, indexed by 0, 1, 4, 5, 8, 10, 11 and 12. We ask which common supports are possible if exactly 37 forms have degree ten. [pcc:unverified]

**Two sites must occur in the same common low form.** Site 67 has elementary coordinates (3, 1, 8) and lies on fibers 4 and 11. Site 291 has coordinates (12, 11, 1) and lies on fibers 1 and 5. Thus one common low form serves all four of those selections. Its support is exactly one of the following two sets in the parent numbering. [pcc:unverified]

| Common support | Sites |
|---:|---|
| 8 | 57, 67, 154, 291 |
| 19 | 67, 235, 265, 291 |

The previous calculation required site 291 and also allowed support 18, which omits site 67. The individual residual prices now exclude every such case. The [39-entry construction](../multiset_completion_20261214/README.md) retains minimum widths, regularity two, 15,005 equation terms and 26,196 coefficients overall. This result leaves **37–39** open. No change in solving time is claimed. [pcc:unverified]

## Counting packs

A pack is the set of K common low supports. The parent rules out K outside three through five. Each remaining pack consumes an explicit set of site-fiber memberships and K misses on every small fiber. Start with the 158 survivors of the [parent ledger](../multiset_nineteen_20261214/packs.csv). Individual residual schedules eliminate 83 more. The [new ledger](ledger.csv) also records signed bounds on F, the number of entries serving all thirteen fibers. A blank exclusion means the tests left that pack open. It does not establish feasibility. [pcc:unverified]

| K | Packs after #2894 | Individual exclusions | Split exclusions | Left |
|---:|---:|---:|---:|---:|
| 3 | 33 | 23 | 7 | 3 |
| 4 | 95 | 54 | 10 | 31 |
| 5 | 30 | 6 | 0 | 24 |

Of the 58 remaining packs, 54 contain support 17, the set {3, 30, 211, 225, 277}. The four exceptions all have K four. They combine support 9, a choice of 8 or 19, and either {6, 15} or {7, 14}. These two pairs cover the same sites because they exchange indices 93 and 259. Thus only two distinct residual membership sets need testing to force support 17. [pcc:unverified]

At K three the survivors are {8, 15, 17} and {15, 17, 19}, each with F from six to twelve, and {14, 17, 19} with F from seven to ten. [pcc:unverified]

## Integer splits

For each proposed pack remove its fees, misses and exact memberships from the budget as in #2894. Denote the remaining budget by B. Each remaining low form must pay at least u and each high form must pay at least zero. Charge b extra per full form. For the ordinary schedules this gives [pcc:unverified]

    0 ≤ B − (20−K)u + bF.

Take b equal to zero for an exclusion, or plus or minus one million for a signed bound. At K three the two packs {7, 17, 19} and {16, 17, 19} each require exactly ten full forms. Both are excluded by a finer count. [pcc:unverified]

A node of [the proof forest](trees.json) splits on an integer N counting low rows serving exactly seven large fibers. For a pair (d, t) with d positive, count rows missing large bit d and serving every small bit in t. With d zero, allow any missed large bit. With d equal to −1, t denotes a site index and the event counts rows indicating that site. Masks use the bit of index i for fiber i. [pcc:unverified]

For example, the first split for {7, 17, 19} asks whether any such row misses fiber 1 and serves fiber 7. The two arms impose N ≤ 0 and N ≥ 1. In general a split at q imposes N ≤ q or N ≥ q+1. At a leaf, add a price x per counted row for each ancestor event. On an upper arm x is nonnegative. On a lower arm it is nonpositive. Thus xN is at most x times that arm's limit in either case. [pcc:unverified]

The checker verifies the adjusted row charges and requires the following upper bound on the available excess to be strictly negative at **every** leaf. Each split leaf has b zero. The ledger records the largest leaf margin, so even the least restrictive leaf must give a contradiction. [pcc:unverified]

    B − (20−K)u + sum(x times limit)

An omitted membership can only decrease the charge because the underlying membership prices are nonnegative. The signed adjustments count entire rows and are bounded separately. No assumption forces an unselected site to be omitted on other fibers. [pcc:unverified]

## Reading and replaying the certificates

Run `./replay.sh` from this directory. It pins and reruns the parent replay, including determinant inputs and the membership tables. The [checker](test_forced.py) reads [charges.txt](charges.txt) in blocks of fourteen lines. A header gives the tag, scope class, b, u and row fee, then triples (d, t, x). Each of the next thirteen lines gives the miss price followed by the site prices in increasing site index on that fiber. Scope class three requires K three. Classes four and five cover every admissible K. [pcc:unverified]

The generic exact-cover checks are inherited from #2889. The parent stream checker handles the explicit high and six-large low rows in groups of eight schedules. The new checker evaluates all seven-large low rows separately, including their event charges. The 20 common low rows are handled by prescribing the pack. The trees use arrays [d, t, q, left, right] and leaf tags. [pcc:unverified]

Discovery used linear programming with violated rows added on demand. Branches were chosen from fractional counts. The initial individual screen was retrospective. Only the integer schedules in this directory are needed to replay the exclusions. A search that reached a depth limit or did not produce a complete tree supplies no exclusion. [pcc:unverified]

## Proof map

Run `lean Forced.lean` and compare with the [axiom output](lean-axioms.txt). In [Forced.lean](Forced.lean) correction bounds each signed adjustment relative to its limit. Soundness follows by induction over the split tree in sound. The theorem together gives the common-site conclusion given refutations outside the two supports and the two explicit site lists. The row summation and budget subtraction are covered by [Nineteen.lean](../multiset_nineteen_20261214/Nineteen.lean). The finite support enumeration, price checks and construction of the refutations from the ledger remain outside Lean. The formalization is partial and uses propext, Classical.choice and Quot.sound. [pcc:unverified]
