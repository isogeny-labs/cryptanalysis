# Regularity three on the full grid

**One shared list of 26 auxiliary polynomials gives regularity three before imposing a summation constraint.** This retains $u,v,r$ and extends the first nine forms of [#2862](../multiset_ambient_20261214/README.md) in order. Both the 29-variable width and the maximum definition degree of six are minimal for this ambient regularity budget. After restriction, 14 or 15 quadratic constraint rows suffice for a single degree-three span on every parameter. Their generation uses ambient coefficient operations without a target quotient or surviving sites. [pcc:unverified]

The common table grows substantially. The following totals compare the same thirteen grids with [#2864](../multiset_enrich_20261214/README.md), counting each common table once. Variable steps count multiplication by one variable followed by normal reduction. A step has a different price in the two representations. [pcc:unverified]

| Quantity | #2864 | Here |
|---|---:|---:|
| Variables including $u,v,r$ | 12 | 29 |
| Highest-part regularity | 4 | 3 |
| Common rows | 1,365 | 4,505 |
| Common nonzero terms including heads | 573,382 | 1,889,856 |
| Minimum additional constraint rows per parameter including $q$ | 31–33 | 14–15 |
| Terms in these minimum prefixes, summed | 172,676 | 77,998 |
| Variable steps for the prefixes, summed | 876 | 346 |
| Single-span cap for those prefixes | 4 | 3 |

The new table has 3.30 times the support. This comparison measures representation and degree, with no inference about wall time or other generators. The [individual records](summary.csv) distinguish minimum prefixes from the uniform 15-row option. [pcc:unverified]

## Sharp ambient representation

A sorted triple from $\mathbb F_{13}$ maps to its three elementary symmetric functions $u,v,r$. The corresponding monic cubic determines the multiset including repetitions. Thus the ambient grid has $\binom{15}{3}=455$ distinct sites. Write $P_i$ for polynomials through degree $i$ in the lifted variables. Regularity is the first homogeneous degree filled by the ideal of highest parts of the supplied equations. A full layer at or before three permits reduction of all higher monomials to $P_2$. Consequently $s$ variables need $\binom{s+2}{2}\ge455$. At 28 variables there are only 435 slots. At 29 there are 465. [pcc:unverified]

If every auxiliary admitted a representative of degree at most five in $u,v,r$, all of $P_2$ would have representatives through degree ten in those three variables. That space has dimension at most $\binom{13}{3}=286$. Hence maximum degree at least six is necessary, independently of the width, for such a graph of the entire grid. The bounds concern the ambient algebra and do not use the smaller dimensions after restriction. [pcc:unverified]

[forms.json](forms.json) starts with the nine parent coefficient rows of length 52. The seventeen new rows have length 80. Read each in degree order starting at two, then lexicographic order of nondecreasing lists of factors from $u,v,r$. Stop at degree five for the old rows and six for the new rows. The first candidate in the [protocol](protocol.txt) succeeds. With variables ordered as $u,v,r$ followed by those forms, the **first 455 words through degree two** in the same ordering, starting with 1, form a basis $B$. Its evaluation determinant on the lexicographically sorted grid is 5 modulo 13. [pcc:unverified]

[ambient.rs](ambient.rs) uses the parent Chinese remainder construction. Split the thirteen nodes into five pairs and one triple. Use sorted triples of factor labels and invariant monomial orbit sums under permutations of equal factors. These 56 blocks represent the full function algebra by Chinese remaindering and symmetry. Apply the local multiplication matrices along word prefixes. Elimination selects $B$ and converts the last ten quadratic words and all 4,495 cubic words to expansions in $B$. The resulting common equations have one head per converted word. [pcc:unverified]

Each cubic reduction lowers total degree. Once the degree is at most two, the ten remaining substitutions replace omitted words by basis words without reintroducing any omission. Thus normal reduction $N$ uses only multiples within the degree of its input. The common quotient is spanned by $B$ and maps onto the full function algebra by the determinant witness. This proves equality of dimensions and identifies the common ideal with the graph ideal. In particular the degree-six auxiliary definitions are consequences of the low-degree equations. All cubic heads occur and ten quadratic heads cannot fill the 435-dimensional quadratic layer. Regularity is exactly three. [pcc:unverified]

## One constraint and a sharp list of consequences

Translate the symbolic resultant using the 35 orbit sums with sorted exponents between zero and four, as in #2862. This gives $q\in P_2$. In the ambient function algebra its multiples are exactly the functions vanishing on its zero fiber, by division off the fiber. Thus adjoining $q$ gives the desired reduced graph, and eliminating the auxiliary variables recovers the vanishing ideal in elementary coordinates. [pcc:unverified]

Write $z_1,\ldots,z_{17}$ for the new forms. Use the list
$$ q,\ N(qz_1^2),\ldots,N(qz_{14}^2). $$
All 195 rows across thirteen inputs have degree exactly two. The first ordering works without cyclic shifts. Every added equation lies in the same ideal by normal reduction, and the original constraint remains. Even the full list leaves at most 25 quadratic heads counting the ten common ones. Top-form regularity stays three. [pcc:unverified]

Let $n$ be the fiber size and $m=455-n$. For the first $k$ rows $g_i$, the span of original multiples through degree $D\ge2$, modulo the common equations, is
$$W_{D,k}=\sum_{i=1}^k N(g_i P_{D-2}).$$
Normal reduction proves the reverse inclusion within the degree budget. In particular at cap three each exact quadratic row contributes at most 30 directions. To recover the full relation space through degree two one needs all $m$ directions in addition to the ten common dependencies. Therefore $k\ge\lceil m/30\rceil$. This lower bound fixes the common equations and the exact degree of the added constraints. [pcc:unverified]

For every prefix the measured dimensions are $k$ at cap two and $\min(30k,m)$ at cap three. Their intersections with $P_1$ have dimensions zero and $\max(0,\min(30k,m)-425)$ respectively, using basis representatives. This proves sharpness. Parameters 2, 3, 6 and 9 need 15 rows, the other nine need 14. A uniform length of 15 suffices without prior knowledge of the fiber size. [pcc:unverified]

## Degree consequences

- With $q$ alone, the exact single-span cutoff is four. At three only 30 directions occur. At four the multiplier space $P_2$ spans all functions. With the minimum prefixes the cutoff is three. Completeness at either cutoff persists for all larger caps by the same ambient normal reduction. [pcc:unverified]
- Allowing reduced rows to be multiplied again gives exact iterative closure degree three for every nonempty prefix, in the convention of [#2863](../multiset_falls_20261214/README.md). At cap three, two successive variable steps from $q$ with reduction suffice for every multiplier word through degree two. At cap two the initial span contains no nonzero affine relation, so no further nonconstant multiplication fits. A missing quadratic relation witnesses last fall degree three. [pcc:unverified]
- For any degree-compatible order every cubic is a leading monomial of some relation because $P_2$ spans all fiber functions. At $n>30$ the affine rank is 30. Adjoining any individual variable square raises it to 31. Thus the smallest variable's square is standard and its cube is a minimal generator of the initial ideal. The reduced basis has maximum degree three. For $n<30$ the affine rank is $n$, so all quadratics are leading monomials and the reduced basis has maximum degree two. Some quadratic generator is necessary since $n>1$. [pcc:unverified]
- These cutoffs also hold for containing a Gröbner basis. For $n>30$ the required $465-n$ independent quadratic leading terms cannot be supplied until the quadratic relation space is complete, since there are no affine relations. For $n<30$ every shorter prefix at cap three lacks the required affine relations. At cap two all prefixes lack either sufficient quadratics or the required affine relations. [pcc:unverified]

## Accounting and reproduction

Setup stores $29\cdot4105=119045$ block action coefficients. It uses 4,959 prefix extensions over 56 blocks, one basis selection among 465 columns in dimension 455, 4,505 conversions for the common rules and 35 for the translator. There are 1,885,351 nonzero right-side coefficients, including 4,131 in the ten quadratic tails. The translator has 10,413 nonzeros in 15,925 positions. The total number of field operations in setup was not measured. [pcc:unverified]

[append.rs](append.rs) charges the same symbolic expansion and 455 multiplications and additions per active orbit as #2862. The [input costs](costs.csv) sum to 187,915 translations of individual coefficients and 5,444 terms in the thirteen original constraints. [reduce.cpp](reduce.cpp) uses two dense variable actions per extra row. Each costs $455^2$ multiply-adds including zero slots. That is 5,382,650 or 5,796,700 multiply-adds for 14 or 15 total rows per parameter. The old uniform 33-row option used $70\cdot364\cdot455=11593400$ products plus separate additions. The new uniform choice has 81,759 constraint terms in aggregate. Verification is separate. [pcc:unverified]

Run `./replay.sh --emit /tmp/T767-output 15` here with a fresh directory to stop before any rank or site audit of the constraints. Lengths 1 and 14 are also supported. In `ambient.json` the omitted indices are zero-based. The rule arrays give right sides in $B$ order for the ten omissions then the cubic monomials in sorted-factor order. `map.bin` contains the 35 translator rows in lexicographic exponent order. `constraints.json` lists the single constraints. `rows.bin` groups the requested prefix by parameter 0 through 12 with one byte per coefficient, 455 bytes per row. [pcc:unverified]

Run `./replay.sh /tmp/T767-audit` for the full replay. [verify.cpp](verify.cpp) checks 2,049,775 common evaluations, 15,925 translator values and 88,725 constraint values against the [independent Sylvester calculation](test_quadratic_grid.py). It compares evaluation ranks, including ranks after adjoining affine columns, with the coefficient route for every prefix. [QuadraticGrid.lean](QuadraticGrid.lean) checks the numerical lower bounds, sharpness implication and normalization given the reduction hypotheses. The finite calculations and polynomial arguments are outside Lean. [pcc:unverified]

PCC-20261214-33a7aa awaits independent verification. [pcc:unverified]
