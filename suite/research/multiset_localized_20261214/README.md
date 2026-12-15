# Local monomial bases from coefficient quotients

On the thirteen full $\mathbb F_{13}$ summation grids, the localized direct rules use **22,523 terms**. This cuts the [#2859](../multiset_rewrites_20261214/README.md) triangular total by a factor of 5.72. It costs 3,486 terms more than the [#2860](../multiset_indicators_20261214/README.md) direct indicators. The constructor receives no list of surviving sites. It still computes the full split quotient, and some local matrices reveal sites directly. This measures representation size after quotient construction. It gives no speed or solving-degree claim for the original system. [pcc:unverified]

## Matched costs

The [per-grid records](costs.csv) all retain the elementary variables $u,v,r$ and $n-4$ auxiliaries for a grid of size $n$. All count nonzero terms including heads and constants, over 14,424 equations altogether. Every graph has regularity two. Each #2859 column uses its cheapest list per grid. [pcc:unverified]

| Coordinates | Equations | Terms |
|---|---|---:|
| #2859 | Triangular with at most two products | 128924 |
| #2859 | Independent with at most two products | 128916 |
| Local monomials | Direct, best omission | 22523 |
| #2860 indicators | Direct, best omitted sites | 19037 |
| #2860 indicators | Unrestricted on direct winners | 18589 |
| Any affine completion | #2860 lower bound | 16418 |

For example, at $t=0$ there are 57 affine slots across 28 nonempty components. Omit local coordinates 0, 9, 10 and 11, using zero-based order below. This yields 2,379 terms, compared with 2,015 for direct indicators and 13,262 for the best #2859 triangular table. Local coordinates index basis functions, so these indices need not identify individual sites. [pcc:unverified]

## Construct before evaluation

[local.rs](local.rs) uses the [symbolic input](../s4_orbitbase_20261214/control.rs) and [coefficient algebra](../s4_orbitbase_20261214/algebra.rs) of [#2852](../multiset_actions_20261214/README.md). Partition the field nodes in order into five pairs followed by the triple 10, 11, 12. For each nondecreasing triple of factor indices use a tensor quotient by the three factor polynomials. Use sums of monomials over orbits of permutations of equal factors. Reduce the symmetric input in this basis and quotient by its multiplication image. Project the unit and the three elementary multiplication actions. Empty components contribute no coordinates. [pcc:unverified]

By the Chinese remainder theorem the grid algebra is the product of those invariant blocks before imposing the input. Indeed an invariant family is determined by its restrictions to sorted blocks fixed by their stabilizers. Over the field each block is a function algebra on the corresponding multisets, and quotienting by the multiplication image retains precisely the functions on the zero subset. This explains the coefficient computation without requiring evaluation for construction. [pcc:unverified]

In a nonempty component start with the unit. Scan local monomials by degree and then lexicographic order of nondecreasing factor lists, where 0, 1, 2 mean $u,v,r$. Keep a word exactly when its coefficient vector increases rank. The elementary variables separate multisets by the coefficients of the monic cubic with those roots, so they generate all functions by finite interpolation. The scan reaches the dimension of the block. Skipping extensions of dependent words is valid because multiplying an earlier word by the same monomial preserves the order after sorting. [pcc:unverified]

Extend each retained function by zero to other blocks. The resulting list is a basis of the product algebra. Its elements are local monomials multiplied by the corresponding block idempotent. Products between different blocks vanish. Products within a block and products with global variables are computed by applying the local matrices to the unit along the two words and converting to the retained basis. Global products concatenate their local expansions. [pcc:unverified]

## Why four omissions suffice

Let $A$ have columns giving the local coordinates of $1,u,v,r$. For a set $F$ of four omitted indices, let $J$ be its complement. The proposed basis has coordinate map
$$ (c,b)\longmapsto(A_F c,\ A_J c+b). $$
It is bijective exactly when $A_F$ is invertible. A nonzero kernel vector $c$ gives the relation $(c,-A_J c)$ in the singular case. Otherwise a product with local coordinates $y$ has the unique expansion [pcc:unverified]

$$c=A_F^{-1}y_F,\qquad b=y_J-A_J c.$$

[Localized.lean](Localized.lean) proves recovery, reconstruction and necessity for this two-block map given the indicated cancellation laws. The finite algebra and enumeration are outside Lean. [pcc:unverified]

Every variable product has one monic quadratic rule with that affine expansion. Reduction lowers degree and leaves at most $n$ independent affine monomials. Evaluation maps onto the full $n$-dimensional function algebra by the basis argument, proving equality and recovery of the original vanishing ideal on elimination. No nonzero affine relation exists, and the highest parts contain all quadratics, giving regularity two. The exact cost for this basis is $n(n-1)/2$ plus the sums of the support sizes of $c$ and $b$ for every retained variable pair with repetition. This proves optimality within the fixed local list once every invertible omission is scored. [pcc:unverified]

## Work and information exposed

- The constructor solves 56 coefficient blocks per grid, 728 in total. The multiplication images have 5,915 columns altogether, at most 12 per block. Their total rank is $5915-594=5321$. The resulting local dimensions range from zero to six. Of 297 nonempty blocks, **120 are one-dimensional**. Each such block gives the elementary triple directly as its three scalar actions. Larger blocks expose their sizes and full multiplication information. No claim of hiding solutions is intended. [pcc:unverified]
- Local basis selection and product construction use 7,982 matrix applications after the tensor quotients. In a dimension $d$ block, count the candidate extensions through the last accepted word. Then add $(d+4)(3+\sum_w |w|)$ for all unordered pairs of the $d+3$ words including the global variables. Each occurrence is used once with each other word and twice in its square. This count excludes the earlier quotient and later scoring steps. [pcc:unverified]
- Search tests 3,064,265 four-subsets. Of these, 1,915,497 are invertible. There are 15 minimizing frames across 13 grids, including two each for $t=7,11$. The search skips excluded variables. If $y_F=0$ it charges the unchanged support of $y$. Otherwise it evaluates the correction on every coordinate. No optimality is asserted across partitions, local word orders or more general equation bases. [pcc:unverified]

## Reproduction

Run `./replay.sh /tmp/T763-results` with a fresh output directory. [emit.py](emit.py) exports the lexicographically first minimizing frame before verification. The script checks both output digests. [test_localized.py](test_localized.py) then groups the independently enumerated sites by factor indices, scans all words by degree without prefix pruning, inverts the evaluation matrix, reconstructs every product and tests every emitted equation pointwise. [check.cpp](check.cpp) uses the reconstructed data to tabulate all $13^4$ affine corrections per product and uses cofactors to check every frame, optimum and tie. The separate application count and pinned controls are checked in the same replay. [pcc:unverified]

In `local.jsonl` each block records three factor indices, ambient orbit count, quotient dimension and retained words. The product indices refer to the three global variables followed by the entire local list, with zero products omitted. The field `wins` contains every minimizing omission in local indices. In `rules.json` variable order is $u,v,r$ followed by all unomitted words in block order. The rules follow lexicographic variable pairs with repetition. Each right side lists nonzero index and coefficient pairs, index zero denoting the constant and positive indices denoting variables. [pcc:unverified]

PCC-20261214-e69139 awaits independent verification. [pcc:unverified]
