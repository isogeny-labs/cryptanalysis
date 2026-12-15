# Which width-11 monomials are unavoidable?

For all 891 selected S₄ instances, **every one of the 45 candidates is required** for a presentation using at most 12 or 13 extra relations. Allowing 14 relations lets us drop exactly one candidate. Ordering alone cannot improve the full-layer result of [#2798](../s4_prefix_20261213/README.md). This is a support statement. It does not imply that computing a combination requires materializing each monomial remainder separately. [pcc:unverified]

## What the two counts measure

Take the 12 original and 879 additional width-11 cases with a one-dimensional initial deficit at degree 10 from the [fixed panel](../s4_prefix_20261213/results.csv.gz). All use the same $a=b=1$ quartic $Q$ over $\mathbb F_{13}$. Keep the grid equations and the affine remainder span $B$ through multiplier degree 7. The candidate list consists of the 45 remainders $N(Qp)$ with $p$ a degree-8 monomial in $u,v,r$. We can add linear combinations modulo $B$. The **budget** counts added relations. Their **support** counts distinct candidate indices used anywhere in the combinations. The target is regularity 9 using [filtered heads](../s4_extension_20261213/README.md). [pcc:unverified]

## Certificate independent of candidate order

Eliminate all pivot columns of $B$ from each candidate, as in [#2797](../s4_extension_20261213/README.md). Let $A$ send a 45-entry coefficient vector to its projected polynomial. Let $P$ retain just degrees 9 and 10 of $A$, and $K=\ker P$. These finite facts are checked separately on each input.

* $A$ has rank 45 and no nonzero combination has degree below 8.
* $K$ has dimension 9. Its elements map to the low rows of degree 8.
* In degree 9 the old homogeneous block still lacks 30 dimensions. [pcc:unverified]

For each candidate $i$, let $c_i$ be the coordinate functional on $K$ that reads coefficient $i$. For an omitted set $J$ put $s=\dim\langle c_i:i\in J\rangle$. Rank-nullity gives exactly $9-s$ low dimensions using only the complement of $J$. In a filtered basis of $n$ additional relations, at most $9-s$ pivots are low. A low pivot contributes at most three directions at degree 9 by multiplication by the three variables. A degree-9 pivot contributes at most one and a degree-10 pivot contributes none. Consequently

$$
30\le n+2(9-s), \qquad n\ge 12+2s.
$$

Every $c_i$ is nonzero, and no two are proportional. The code checks this by computing the largest number of coordinates contained in rank-zero and rank-one subspaces. For rank one it suffices to span a line by each nonzero coordinate in turn and count all coordinates it contains. The maxima are zero and one on every input. Thus one omission requires at least 14 rows and two require at least 16. This proof quantifies over every linear combination and every reordering of this fixed candidate pool. It leaves changes of coordinates, base or multiplier layer open. [pcc:unverified]

## Construction and sharpness

The [initial test](initial.csv) constructed 12 rows with all candidates and 14 rows omitting $u^8$ on each instance. The budget of 13 reuses the 12-row witness. For every selected combination, the test checks membership by reduction against the old basis plus the permitted **original** remainders. It then inserts only the selected rows into the old basis and recomputes the complete filtered profile through the first zero. It must reach exactly degree 9. [pcc:unverified]

An additional test after the initial results measured two ranks. The 27 variable multiples of a basis of the nine low heads have rank 27 modulo the old degree-9 block. Degree-9 heads of the full projected pool alone add all 30 missing directions. Both statements hold on all 891 inputs. They imply the following stronger construction. [pcc:unverified]

Suppose the omitted coordinate functionals are independent, so $s=|J|$. Restriction $K\to\mathbb F_{13}^J$ is onto. Given any coefficient vector, subtract a kernel element agreeing with it on $J$. This kills the omitted entries and preserves its image under $P$. In particular, degree-9 heads obtained with zero degree-10 part are still available, with the same degree-9 coefficients. [pcc:unverified]

1. Take a basis of the $9-s$ low combinations supported on the retained indices. The three variable products of each head add $3(9-s)$ independent directions because the full low product map is injective.
2. Complete to the degree-9 target with $30-3(9-s)$ middle heads. For each one use the restriction argument to remove the omitted coefficients while preserving its top two layers.

This yields exactly $12+2s$ added relations. No lower cutoff can result since the full candidate pool already has cutoff 9 and removing rows cannot improve the filtered cutoff. In particular **any single omission costs two extra relations and any pair costs four**. The pair statement follows from the rank argument. The program did not run separate full profiles for every pair. Independence of larger omitted sets is not assumed. [pcc:unverified]

| Budget | Minimum support | Evidence |
|---:|---:|---|
| 12 | 45 | Full support forced and attained |
| 13 | 45 | Same witness and same lower bound |
| 14 | 44 | One explicit omission and a uniform construction |

At 16 relations the construction permits every pair. It could permit more than two omissions when the corresponding functionals are dependent. Establishing the best possible support beyond budget 14 requires controlling these dependencies. [pcc:unverified]

## Replay

The [protocol](protocol.txt) fixes the input family and original three budgets. In [results.csv](results.csv), mask is the bit set of grid nodes, t the fourth coordinate, low the dimension of the projection kernel, and zero the number of zero coordinate functionals. For each budget, b bounds the number of omissions from above, o is the number attained, mask records the omitted indices, and size counts actual selected rows. Index zero is $u^8$ in descending $u$ then descending $v$ exponent order. The last two columns give the additional low-product and middle ranks. The [Rust test](main.rs) uses triangular substitution on the projected matrix and checks every kernel basis vector directly against the two layers. It shares the earlier grid and rank primitives. [pcc:unverified]

After the lab checkpoint gate run `./verify.sh`. It verifies [input pins](inputs.sha256), reconstructs the input panel from the compressed fixture and checks the full results and axiom log byte for byte. The [scoped workflow](https://github.com/isogeny-labs/cryptanalysis/actions/runs/49200355748/job/151356246131) also checks the original 16 columns. PCC-20261214-50ca39 records the finite claim pending independent verification. [pcc:unverified]

The [Lean proof](Support.lean) is partial. Support.omissionBound derives the numerical inequality given the pivot, product and restriction bounds. Support.tight specializes it to budgets through 13. Support.forced proves the support implication given vanishing of the restricted coordinates. See the [axiom log](lean-axioms.txt) for the standard foundations used. The linear algebra bridge, finite ranks and constructive sharpness proof remain outside Lean. No fresh external kernel check was run. [pcc:unverified]
