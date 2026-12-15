# Which sites can be omitted?

On either triple of fibers {1,5,12} or {4,8,11}, **19 of 64 ordered omission patterns** admit a local assignment of 57 scaled singleton coordinates. This classifies the projection that keeps only membership coverage, one omission per fiber and the rule that an indicated site supplies every selecting fiber containing it. Interpolation and compatibility with other fibers remain open for these local assignments. [pcc:unverified]

There is also a restriction specific to 37 degree-ten entries among the 57 forms of degree at most ten. Count only entries of degree at most nine selected by exactly seven of the eight large fibers {0,1,4,5,8,10,11,12}. At most six of these entries can also serve fiber 7. At most two can serve fiber 3 and at most two can serve fiber 6. The bounds apply separately. They cover [all 35 packs](../multiset_seven_high_20261214/remaining.txt) and do not settle their feasibility. [pcc:unverified]

## Local classification

Label the three fibers A, B, C. Each omitted site has four possible incidence masks within the triple, since its own fiber must be present. Draw an arrow from the omitting fiber to the other fiber when the omitted site belongs to exactly two. A singleton belongs to one fiber and a triple site to three. The two double omissions in the first two rows below either point at each other or both point to the third fiber. [pcc:unverified]

| Omitted site types | Orientation or identity condition | Patterns |
|---|---|---:|
| Singleton and two doubles | Reciprocal or common target | 6 |
| Triple and two doubles | Reciprocal or common target | 6 |
| Three doubles | No directed three-cycle | 6 |
| Three triples | All three omit the same site | 1 |

There are 15 sites on each pair alone, 13 triple sites and n singleton sites per fiber. Counting actual omitted site indices gives 6(n+13)·225 + 6·15³ + 13. In particular two reciprocal omissions may refer to the same double site or different ones. [pcc:unverified]

| Fibers | n | Possible triples of site indices | All triples of site indices |
|---|---:|---:|---:|
| 1, 5, 12 | 13 | 55,363 | 175,616 |
| 4, 8, 11 | 12 | 54,013 | 166,375 |

### Necessity

Give each double membership weight 3, each triple membership 2 and each singleton 0. The total is 348. Omissions cost at most 9. A row scores at most 6. With three fibers selected, any two heavy sites intersect. With two fibers selected a triple or a full double fills both, and otherwise each contributes at most 3. With just one fiber the maximum is 3. Consequently each row scores at least 339 − 56·6 = 3. The possible scores are 3, 4 and 6, so at most one row falls short. The total omitted weight is 6, 8 or 9. A triple site indicated anywhere on these fibers must supply two or three memberships in that row. Thus it cannot split. If all three omissions are triple memberships they must remove a single site, since every partially omitted triple site would need its own row scoring 4. [pcc:unverified]

Write Oᵢⱼ for an omission on i of a site on the pair ij alone. Let Pᵢ count rows skipping i that take one half of an ij double and one half of an ik double. Let Dᵢⱼ count rows taking the j half of an ij double as their only heavy membership. Such a row scores 3. Counting how many of the 15 doubles on ij supply both memberships in one row gives [pcc:unverified]

    15 − Oⱼᵢ − Pᵢ − Dᵢⱼ = 15 − Oᵢⱼ − Pⱼ − Dⱼᵢ.

Sum the rearranged differences Oᵢⱼ − Oⱼᵢ around AB, BC, CA. The P terms cancel. With loss 6 or 8 the sum is zero. With loss 9 there is one row scoring 3, so the sum is ±1. This gives the arrow conditions in the table. [pcc:unverified]

### Sufficiency on the triple

[omissions.py](omissions.py) groups concrete omission triples under permutations of sites with the same incidence, preserving equality of indices. For each surviving representative it chooses the possible deficient double and tries counts Pᵢ up to the number of skips on fiber i. It places full doubles first, pairs the remaining halves, places triple sites and fills unused slots with singletons. A separate check verifies all 57 rows, the exact omitted indices and every incidence on each selected fiber. Relabeling gives witnesses for the entire class. The checker also projects both [39-entry assignments](../multiset_completion_20261214/README.md) onto each triple. [pcc:unverified]

## Three quotas at the lower endpoint

The [integer schedules](charges.txt) use the [parent pricing rule](../multiset_seven_high_20261214/README.md). For a count c, add x to the price of each counted low row. Each low must earn 10,000,000 and each high at least zero after the adjustment. If B is the residual budget after removing a pack, feasibility requires B + xc ≥ 0. Since x is negative, B + xq < 0 excludes c ≥ q. [pcc:unverified]

| Fiber | x | q | Maximum B + xq over 35 packs |
|---|---:|---:|---:|
| 7 | −2,566,554 | 7 | −48,403 |
| 3 | −3,557,719 | 3 | −48,417 |
| 6 | −4,408,115 | 3 | −48,404 |

The same prices cover packs of four and five. The stream checker uses the five-pack setting and the residual uses the actual pack size. The retrospective linear program suggested prices. Only the integer inequalities enter the proof. The checks exclude no additional whole pack. The minimum remains **37–39**. The existing construction retains minimum widths, exact regularity two, 15,005 equation terms and 26,196 total coefficients. No new dictionary or runtime improvement is claimed. [pcc:unverified]

Run `./replay.sh` to verify the parent hashes, regenerate incidences and evaluation dependencies by determinants, replay the parent proofs and check the local witnesses and all 105 residuals. [Nine negative controls](controls.py) test the omission rules, row checks and quota calculations. [Omissions.lean](Omissions.lean) proves the conditional deficit, cancellation and signed inequality steps. Compare `lean Omissions.lean` with [lean-axioms.txt](lean-axioms.txt). The finite enumeration and budget calculations remain outside Lean. [pcc:unverified]
