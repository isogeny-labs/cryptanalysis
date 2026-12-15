# Cubic recovery from quadratics alone

**All thirteen F13 summation fibers have exact regularity three using only 16, 23 or 31 quadratic equations.** These counts include every equation. The widths and row counts are sharp for recovery of all relations through degree three by one span of degree-bounded multiples. The 335 equations contain 13,761 nonzero coefficients. [pcc:unverified]

| Parameters t | Sites n | Width w | Available quadratics | Selected | Rank through three | Homogeneous cubic rank |
|---|---:|---:|---:|---:|---:|---:|
| 2, 9 | 26 | 8 | 19 | 16 | 139 | 120 |
| 3, 6 | 27 | 8 | 18 | 16 | 138 | 120 |
| 7 | 42 | 10 | 24 | 23 | 244 | 220 |
| 4, 8, 11 | 55 | 12 | 36 | 31 | 400 | 364 |
| 1, 5, 10, 12 | 56 | 12 | 35 | 31 | 399 | 364 |
| 0 | 57 | 12 | 34 | 31 | 398 | 364 |

## Using the systems

Take just systems[t] from [quadratics.json](quadratics.json). Each row is one polynomial set to zero over F13. Use increasing degree from zero to two, then lexicographic order of sorted zero-based variable index lists. Thus the first entries are the constant followed by the linear coefficients. Row lengths 45, 66 and 91 correspond to widths 8, 10 and 12. No graph rows, field equations or separate summation equation are needed. [pcc:unverified]

The first three coordinates of a triple a,b,c are u = a+b+c, v = ab+ac+bc and r = abc. Append the first w−3 entries of forms, evaluated in u,v,r with the same ordering starting at degree two. Lists of length 16 end at degree three and lists of length 31 end at degree four. The forms describe the embedding. The first seven reproduce [#2873](../multiset_cubic_width_20261214/), including all four draw7 forms from [#2868](../multiset_grid_degree_20261214/). Two further quartic forms extend this family to width twelve. [pcc:unverified]

## Why fewer variables or rows cannot suffice

Require n distinct rational points, exact regularity three in the highest-part convention and all relations through degree three in the span of the equations and their multiples of total degree at most three. First restrict to the affine hull. Choose affine coordinates there and extend polynomials back by an affine projection. This preserves the spanning requirement because any relation on the hull lifts to a relation on the points. Restrictions of input equations either vanish identically or remain quadratic, since no nonzero affine relation survives. Denote the hull dimension by w, positive because n > 1. [pcc:unverified]

Full homogeneous degree three lets every cubic monomial agree on the points with a polynomial through degree two. Multiplying and reducing gives the same for higher degrees. Interpolation then gives evaluation rank n through two, also after restricting to the hull. Write M(d) = binomial(w+d,d). The available quadratics have dimension b = M(2)−n and the required span has dimension c = M(3)−n. Each independent input contributes at most w+1 rows with its linear multiples. Thus [pcc:unverified]

```
c ≤ (w+1)b
(w+1)b − c = w ((w+1)(w+2)/3 − n)
3n ≤ (w+1)(w+2).
```

The table uses the first positive width passing this last inequality in each case. With k inputs we also need k ≥ ceil(c/(w+1)). The quotient before rounding is (w+2)(w+3)/6 − n/(w+1), increasing with w. Thus extra variables cannot reduce the row lower bound. The [audit](audit.csv) checks both inequalities against the preceding integer and verifies equality with the rounded bounds. This argument concerns a single span. It gives no minimum for iterative solvers permitting further multiplication after degree falls. [pcc:unverified]

## Construction and verification

Reuse the shared algebra on all 455 sorted triples. The symbolic quartic q defines the quotient by its multiplication image, which retains precisely the factors where q vanishes. The [selector](select_rows.py) reconstructs the shared forms from draw7 and SplitMix64 seeds 775 and 776. It expands quadratic words in elementary monomials, projects through the symbolic maps, and computes dependencies in 32 column orders per parameter. Keys use five successive field draws per word with stream seed 776+t. Among these dependencies take the shortest linearly independent rows first, with stable ties. Each first selection reaches the full required rank, so no dense fallback was used. No target site list enters the selection. There is no claim of minimum support. [pcc:unverified]

[Independent verification](test_quad_only.py) uses direct Sylvester determinants on all 455 triples. It checks the exact zero set on the graph, affine independence of the coordinate functions, quadratic evaluation rank n, full filtered rank M(3)−n, and both highest layers. The degree-two highest parts have rank only 16, 23 or 31, while the cubic layer is full, proving exact regularity three. [pcc:unverified]

For each cubic monomial subtract a polynomial through degree two agreeing on the fiber. This difference belongs to the degree-three relation span. Multiplying these differences reduces any polynomial vanishing on the fiber to a vanishing polynomial through two, already in the span. Hence the generated ideal is the full reduced vanishing ideal, even away from the ambient graph. This also explains how the omitted quadratics are recovered by cancellation among cubic multiples. [pcc:unverified]

## Costs and disclosure

| Representation | Width | Regularity | Rows across 13 fibers | Nonzero terms |
|---|---:|---:|---:|---:|
| [#2872 primary](../multiset_seven_four_20261214/) | 7 | 4 | 316 | 31,020 |
| [#2873](../multiset_cubic_width_20261214/) | 6, 8, 9, 10 | 3 | 1,093 | 52,235 |
| Quadratics alone | 8, 10, 12 | 3 | 335 | 13,761 |

Totals count common rows once and include constants. Old rows and terms in audit.csv give the parameter portion of #2873 before adding 64 shared rows with 5,080 terms. The wider graphs raise the number of columns through degree three from 84–286 to 165–455. Even dense storage of the new rows takes only 26,966 field entries. Term counts alone imply no runtime advantage. [pcc:unverified]

Replay retains the #2873 setup of seven 455-square actions and thirteen padded quotient maps. Building the ideal images uses 5,902 actions and the shared elementary pool adds 371, though these quadratic words only need elementary degree eight. These counts exclude projection, elimination and the 416 shuffled bases. Width now groups the 55-site fibers with the 56- and 57-site fibers, and row count reveals the same class as width. The full equations still determine the sites and their number. [pcc:unverified]

Run `./replay.sh` with an optional fresh output directory for a rebuild including input hashes and byte comparisons. Use `exp compute -- python3 -B test_quad_only.py` for the direct check. [QuadOnly.lean](QuadOnly.lean) verifies the conditional capacity inequality, width and row implications and induction from low-degree membership and a degree-lowering step. The finite ranks and polynomial arguments remain outside Lean. [pcc:unverified]

PCC-20261214-f87b17 awaits independent verification. [pcc:unverified]
