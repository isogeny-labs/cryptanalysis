# How much does direct substitution cost?

Across the 65 systems of [#2858](../multiset_relations_20261214/README.md), triangular substitution costs **33 extra terms** when each equation may contain at most two quadratic products. The two minima coincide in 40 systems. In the other 25 the gap is one or two terms. These are exact support minima for fixed coordinates and these two classes. The graphs already have regularity two. The comparison says nothing about the solving degree of the original input or the time to construct its quotient. [pcc:unverified]

Each line sums thirteen full $\mathbb F_{13}$ grids with 14,424 equations altogether. We count every nonzero term including constants and heads. The first four lists come from [#2857](../multiset_frontier_20261214/README.md) and the linear bank from [#2853](../multiset_degree_20261214/README.md). The #2858 column is an achieved cost with no limit on the number of products per equation. Only the last two cost columns share the two-product limit. [pcc:unverified]

| List | Original | #2858 | Triangular | Independent | Gap |
|---|---:|---:|---:|---:|---:|
| 6 | 611111 | 110021 | 132913 | 132906 | 7 |
| 8 | 612851 | 113744 | 151634 | 151627 | 7 |
| deg22 | 611173 | 110454 | 148228 | 148223 | 5 |
| deg23 | 611478 | 112638 | 135400 | 135394 | 6 |
| linear | 609439 | 106288 | 128924 | 128916 | 8 |
| Total | 3056052 | 553145 | 697099 | 697066 | 33 |

For example, on list 6 the gap occurs only at $t=4,6,8,12$, with penalties $2,1,2,2$. Moving from the two-product optimum to the more general #2858 basis saves another 22,885 terms on this list. The [individual records](costs.csv) include the maximum substitution depth and number of cyclic components of the returned solutions. Neither statistic was optimized. [pcc:unverified]

## Complete set of choices

On a grid of size $n$, the constant and $n-1$ variables form a basis for functions on the graph. Write $q_i=B_i$ for its $m=n(n-1)/2$ product rules with $B_i$ affine. Projection from vanishing polynomials of degree at most two to quadratic parts is an isomorphism. Surjectivity follows from the rules and injectivity from affine independence. Thus any $m$ independent projected rows give an invertible change of equations, preserving the ideal and filling the entire degree-two leading layer. No degree-one equation exists, so regularity stays two. [pcc:unverified]

Up to scaling, every allowed nonzero row is an anchor $q_i=B_i$ of weight $1+|\mathrm{supp}(B_i)|$ or an edge
$$q_i=c q_j+(B_i-c B_j),\qquad c\ne 0,\quad i\ne j,$$
of weight $2+|\mathrm{supp}(B_i-cB_j)|$. Reversing it inverts $c$ and multiplies the residual by $-1/c$, preserving support. [pcc:unverified]

## Two exact optimization problems

Join anchors to a common root. In a triangular ordering, every dependency strictly decreases the index in that order and eventually reaches the root. The resulting connected graph has $m+1$ vertices and $m$ edges, hence is a tree. Conversely, visiting any spanning tree from the root gives legal substitutions in parent-first order. Minimum support therefore equals minimum spanning tree weight. For the rank test use unit coefficients on edges, giving ordinary incidence rows with the root column removed. Cycles telescope and forest rows are independent by successively removing nonroot leaves. [pcc:unverified]

For independent equations use the actual projected rows $e_i-c e_j$ and $e_i$. Their common nullspace has constraints $X_i=cX_j$ and $X_i=0$ at anchors. In each component of product vertices, propagation along a spanning tree leaves one free scale. An anchor or a cycle whose oriented coefficient product differs from one kills that scale. Otherwise it remains free. Thus a full basis has in each component either a tree with one anchor or a single cycle with nonunit product and no anchor. Indeed each component needs at least as many rows as vertices for full rank and equality must hold everywhere. Parallel edges with distinct coefficients can form a two-edge cycle. [pcc:unverified]

At threshold $k$, write $r(k)$ for the rank of all choices of weight at most $k$ in the appropriate model. A basis contains at most $r(k)$ such rows. Taking independent rows in increasing order attains every bound simultaneously, since rejected rows remain spanned. The minimum is therefore
$$\sum_{k=0}^{n+1}(m-r(k)),$$
as each row contributes once for every threshold strictly below its weight, which is at most $n+2$. Subtracting the two sums gives the gap. [Rewrites.lean](Rewrites.lean) proves the list inequality from domination at every threshold using capped sums. The graph and rank arguments and the finite computations are outside Lean. [pcc:unverified]

## Search and independent replay

[solve.py](solve.py) first links proportional nonzero affine columns by a star of weight-two edges. These independent edges have minimum possible weight, so the greedy order can take them first. After contracting them, changing representatives only rescales the coefficient and residual. An unmatched gain within one class gives a graphic loop or a projected anchor costing one more term than an actual anchor. Between classes the cheapest two distinct gains suffice because they span the whole two-coordinate plane. For trees the cheapest alone suffices. A union structure tracks free component scales and records when a component is forced to zero. [pcc:unverified]

[test_rewrites.py](test_rewrites.py) reconstructs the parent data, checks affine rank and pointwise multiplication, and checks every emitted residual, tree order and cost. [audit.rs](audit.rs) skips all contractions and enumerates every anchor and all twelve gains for each unordered pair. Four bit planes give the support of each difference. On **595,087,320 candidates per class** it checks the following certificate. [pcc:unverified]

1. At each threshold traverse the selected edges. Tag each vertex with its free component and scale, or a common zero tag if forced. Check that the number of selected rows equals the number of vertices minus the number of free components, counting only product vertices.
2. At its own weight each candidate must annihilate the tagged nullspace. Anchors require zero. Endpoints must agree for trees or agree after coefficient scaling for independent bases. This puts the candidate in the selected row span at that threshold and every higher one. The selected rows therefore attain all the required ranks. [pcc:unverified]

Run `./replay.sh /tmp/T761-results` with a fresh destination to retain `rules.json` and `costs.csv`. The script checks input digests and reproduces both files. For each plan and grid the arrays `tree` and `two` contain rows `[i,j,c,terms]`. Product indices start at zero in lexicographic order on variable pairs with repetition. Variable order is the parent order starting with u, v, r. An anchor uses j = −1 and c = 0. The affine residual is a list of nonzero index and coefficient pairs, with index zero for the constant and positive indices for variables. Only the tree array promises parent-first order. [pcc:unverified]

PCC-20261214-5ca797 awaits independent verification. [pcc:unverified]
