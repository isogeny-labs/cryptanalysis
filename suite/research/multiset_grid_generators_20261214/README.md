# Minimal generators at every cutoff

**The seven-variable cubic lift from [#2868](../multiset_grid_degree_20261214/) needs just 127 equations to recover every ambient relation through regularity six.** Its direct table has 1,261 rules. Keeping four cubics, eighteen quartics and 105 quintics reduces term count from 426,989 to 46,158. All 924 degree-six heads follow from the lower layers. The regularity stays six. [pcc:unverified]

## Which equations count

Use the 455 multisets of three elements of F13 and retain the elementary coordinates u,v,r. The fifteen cases are all thirteen witnesses in #2868, the moved 29-variable list completed by indicators as in [#2867](../multiset_grid_width_20261214/), and the same prefix completed by the graded monomials of #2868. The grid is fixed before any summation constraint. All counts use ordinary total degree in the named variables. [pcc:unverified]

Let K(d) be the kernel of evaluation on polynomials through degree d. For **each** cutoff d up to regularity D, require that the single linear span of all monomial multiples of the supplied equations of product degree at most d equal K(d). This forbids producing a low-degree consequence by a higher-degree cancellation and then using it for free at a smaller cutoff. Counts below are minimal over arbitrary lists meeting that condition. Terms are minimized among subsets of the fixed direct monic rules with those counts. Other linear combinations could be sparser. The result does not bound the number of arbitrary ideal generators or the cost of solving a restricted system. [pcc:unverified]

## The generator formula

Write k(d) = dim K(d), h(d) = k(d) − k(d−1), with negative layers zero. At step d abbreviate k = k(d−1), h = h(d), p = h(d−1), and write w for width. The space inherited from earlier equations is the following sum. [pcc:unverified]

    L(d) = K(d−1) + sum_i X_i K(d−1).

Indeed, an earlier multiple of degree exactly d has a variable in its multiplier that can be factored out. Conversely expand each element of K(d−1) using the previous cutoff guarantee and multiply that expansion by one variable. This stays in the same single span at d. A new equation of degree d contributes at most one more dimension. Thus the minimum number needed at d is k(d) − dim L(d). Choosing a basis of the quotient at every step realizes all these minima simultaneously. [pcc:unverified]

For each case take the first independent evaluation columns by degree and then lexicographic order on nondecreasing factor lists. Subtract the unique expansion in the accepted columns from each rejected monomial. In every cutoff these direct rules form a kernel basis since their rejected coefficients form the identity and their count equals the nullity. Reading a relation on just the h newly rejected monomials therefore gives coordinates modulo K(d−1). Only the degree d−1 rules can contribute new entries after multiplication. Let r be the rank of their w p products in these coordinates. Then dim L(d) = k+r and **h−r** new rules suffice and are necessary. [pcc:unverified]

These spans also prove the graph presentation. At degree D−1 the accepted columns already span all functions. At D every degree-D monomial has a direct reduction to smaller degree and the corresponding rule belongs to the selected span. Taking degree-D parts shows the selected highest parts fill degree D. Multiplying the reductions handles every higher degree. Evaluation of the accepted columns proves the quotient is exactly the full function algebra. A smaller full layer would force earlier saturation, contradicted by the checked rank profile. [pcc:unverified]

## Three syzygy counts

[Profile](profile.csv) reports cumulative evaluation rank and kernel dimension, new heads, three rank and nullity pairs, selected rows and full and selected term counts per degree. The domains below use the complete kernel bases. They differ from a syzygy count on the final minimal list. [pcc:unverified]

| Map | Rank | Nullity | Interpretation |
|---|---:|---:|---|
| top | r | w p − r | Variable multiples of the last layer modulo older relations |
| pure | s | w k − s | Variable multiples of all earlier relations as polynomials |
| lift | k+r | w k − r | Constant and variable multiples of all earlier relations |

For draw8 at degree five the 320 variable products are independent as polynomials. Their projected rank is only 316. Four combinations land back in the earlier kernel. This is why subtracting all 320 products would undercount the required generators by four. For draw7 at six, the projected rank fills all 924 new coordinates even though the pure rank 1,254 is seven short of the full 1,261. [pcc:unverified]

## Support optimization

In the h new coordinates each direct rule is a unit vector. If r such vectors are omitted, the rest complete the inherited space exactly when the matrix of inherited projections restricted to the omitted columns has rank r. This follows by quotienting by the retained coordinate axes. Maximize the omitted weight, where weight counts every nonzero coefficient including the head. Process columns from heaviest to lightest, later heads first on ties. The pivot columns form a maximum-weight basis because at each weight threshold their number attains the rank of that prefix. Every competing independent set has at most that many columns there. Summing the threshold counts proves optimality. The complementary selection prefers earlier rules on ties. The inherited space depends only on the preceding full kernel, so these choices minimize total support across degrees. [pcc:unverified]

## Comparison

The [summary](summary.csv) includes every case. Selected counts and terms below use the same monomial order in each coordinate system. [pcc:unverified]

| List | Regularity | Direct rows | Selected rows | Direct terms | Selected terms |
|---|---:|---:|---:|---:|---:|
| Nested 4 | 9 | 260 | 171 | 96,871 | 71,100 |
| Nested 5 | 7 | 337 | 312 | 139,109 | 130,238 |
| Nested 6 | 6 | 469 | 427 | 196,105 | 178,051 |
| Original 6 | 6 | 469 | 427 | 195,920 | 177,881 |
| Draw 7 | 6 | 1,261 | 127 | 426,989 | 46,158 |
| Nested 8 | 5 | 832 | 512 | 349,470 | 213,344 |
| Draw 8 | 5 | 832 | 516 | 337,435 | 209,889 |
| Draw 10 | 5 | 2,548 | 454 | 844,568 | 170,520 |
| Draw 14 | 4 | 2,605 | 770 | 1,019,738 | 278,610 |
| Nested 29 | 3 | 4,505 | 4,215 | 1,889,856 | 1,765,122 |
| Indicators 454 | 2 | 103,285 | 103,285 | 293,715 | 293,715 |
| Graded 454 | 2 | 103,285 | 103,285 | 8,446,726 | 8,446,726 |

The two width-six choices tie in rows, with a 170-term advantage for the original quintics. The degree-optimal draw at eight requires four more rows but uses 3,455 fewer terms. Neither width-twelve case admits deletions, and the original saves 20 terms. At width 29 the ten quadratic rules generate 290 independent directions among the cubic heads. Both affine completions need every quadratic rule because there are no affine relations. The indicators have a substantial support advantage despite forcing degree twelve earlier. These comparisons concern stored equations, without counting the cost of expanding multiples. [pcc:unverified]

## Reproduction and proof map

Run `./replay.sh` with local lab wrappers or use the focused workflow. Supply a fresh directory to retain the exports. The binary tables use #2867's order and format. For each monomial byte 1 accepts a basis element and byte 0 precedes 455 expansion bytes padded with zeros. The matching .sel stream has one byte per rejected head, 1 for retained and 0 for omitted. [Selection](selection.csv) gives these bits in order per nonempty degree with uniform runs spelled all or none. [Digests](tables.sha256) pin both streams. [pcc:unverified]

The constructor pivots on rejected coordinates. The independent C++ verifier expands variable multiples in **all** monomial coordinates, adds the earlier rules, then inserts current rules in increasing support order. It checks every selection against the resulting rank increases. Python independently reconstructs input functions, verifies the direct identities at every site and the independence of accepted columns, checks the overlapping #2867 digests, recomputes weights and checks the profiles. [pcc:unverified]

[GridGenerators.lean](GridGenerators.lean) proves the arithmetic minimum and nullity implications and the capped support inequality under threshold dominance. All direct weights are at most 456, so capping there keeps the full cost. The kernel projection, rank arguments, greedy dominance and finite computations remain outside Lean. [pcc:unverified]

PCC-20261214-01d003 awaits independent verification. [pcc:unverified]
