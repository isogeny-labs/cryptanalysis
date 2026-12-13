# Correcting complete root slices on a finite cubic grid

A quartic can miss quadratically many multisets yet be easy to solve. Count the surviving multisets *outside* its complete root slices. Denote this number by $b$. With at least one such slice and $b=O(w)$, the construction below returns the entire reduced grevlex basis in **$O(w^4)$ field operations**. The general selector keeps the bound $O(w^{2+\log_2 7})$ from [the degree-block study](../s4_grid_blocks_20261212/README.md). The maximal case retains its $O(w^4)$ bound. [pcc:unverified]

On the nine original interior and near cases the Rust selector cut field counts by **93.93%** compared with PR #2733. On 20 prospective inputs it saved **94.65%** in aggregate. The [comparison](#operation-counts) includes all ties and the field counts from both earlier methods. These are results for standalone finite polynomial algebra in Rust. [pcc:unverified]

A small value of $b$ is distinct from a small positive defect, which [the gap theorem](../s4_grid_gap_20261212/README.md) rules out at large width.

## Exact decomposition

Take $w\ge5$ distinct nodes $D$ in a field and write $N(w)=\binom{w+2}{3}$. For each multiset of three entries write $(u,v,r)=(x+y+z,xy+xz+yz,xyz)$. Retain the $s$ triples on which the degree-four polynomial $Q(u,v,r)$ vanishes. This computes the ideal of the full coefficient grid plus $(Q)$ by the product-of-fields argument in [the boundary proof](../s4_grid_boundary_20261212/README.md). Use increasing grevlex with $u>v>r$. Standard monomials have degree less than $w$, including for repeated entries and in small characteristic. All minimal leading monomials thus have degree at most $w$.

The [scan](scan.rs) increments a node's integer counter once per retained multiset containing it, including when it occurs twice or three times. A node $d$ is complete exactly when this counter reaches $w(w+1)/2$, the number of possible remaining pairs. The condition is equivalent to divisibility by $H(d)=d^3-ud^2+vd-r$. Indeed after fixing $d$ the polynomial in the two other roots has individual degrees at most four and vanishes on $D^2$. Interpolation makes it identically zero and the kernel of this substitution is $(H(d))$ as in the gap proof.

Let $h$ count these distinct marks, $L$ be the product of the $h$ corresponding factors, and $M$ its leading monomial. The union $S$ of their complete slices has $N(w)-N(w-h)$ points. The other $b$ surviving points form $U$. The scan keeps the root indices so this partition uses no extra field arithmetic. At positive defect $h\le3$. We now assume $1\le h\le3$.

## Separate the already independent columns

The slice ideal is the full grid ideal plus $(L)$. Exactly $N(w)-N(w-h)$ monomials of degree below $w$ are outside $(M)$. Denote this set by $B$. By dimension and the two leading constraints, $B$ is precisely the standard set on $S$. Every member also stays standard on $S\cup U$, since any dependence on earlier columns would restrict to one on $S$.

Keep the original candidates of degree at most $w$ excluding proper multiples of the leading monomial of $Q$. This excludes neither standards nor minimal heads. Since $L$ divides $Q$, all members of $B$ and all degree-$w$ heads outside $(M)$ remain available.

For each other candidate $m$ whose immediate predecessors are standard, form

$$
g_m=m-\operatorname{NF}_S(m).
$$

Its tail lies entirely in earlier members of $B$. There are two cases.

1. Outside $(M)$ the monomial has degree $w$. [slices.rs](slices.rs) uses the boundary study's universal trace polynomials, with $h$ slices in the exponent diagram instead of four. There are $h(2w+3-h)/2$ distinct such heads. The grid trace has the prescribed head with a tail of degree strictly below $w$. Reducing that tail by $L$ finishes the relation.
2. For $m$ divisible by $M$, first divide by $L$ in grevlex. The remainder can still contain degree-$w$ monomials outside $(M)$. Replace each of those using the preceding boundary relations. All replacements are now below degree $w$ and outside $(M)$, so a single additional pass suffices. This step matters even when the input is itself a single monomial.

The exact exponent shift used in the first step takes place in the universal cubic algebra before imposing $L$. Hence a zero root, repeated root or mark at zero needs no inversion.

## Interpolate only the correction

In every prefix, replacing each processed column $m$ outside $B$ by $g_m$ subtracts a combination of earlier retained columns and preserves the prefix span. In these coordinates evaluation has the block form

$$
\begin{pmatrix}
S_B & 0 \\
U_B & V
\end{pmatrix},\qquad V_m=g_m|_U.
$$

The earlier columns in $S_B$ are independent, including for a prefix that ends in the middle of a degree. Consequently a corrected column is dependent exactly when its vector $V_m$ is dependent on earlier such vectors. This is an ordered decision, valid with singular prefixes and zero columns. A candidate with a nonstandard predecessor can be skipped because it is already in the leading ideal and is not a minimal generator.

The [Rust calculation](peel.rs) keeps normalized pivots in the residual rows, their representations in the original correction columns and the columns themselves. A zero residual gives $g_m+\sum_j c_jg_{m_j}$ for earlier independent corrections. It vanishes on both sets. The head is $m$ and every other term is either in $B$ or is an earlier independent $m_j$. Thus the relation is monic and reduced. The predecessor test finds exactly the minimal heads. The residual rank is $b$ because evaluation on the union is surjective and $B$ accounts for $|S|$ dimensions. When $b=0$ all correction columns give immediate relations.

## Cost including recovery

The input scan costs $O(w^3)$ field operations. The boundary proof gives $O(w^4)$ for building the slice relations with full coefficients. There are $O(w)$ minimal heads in the whole computation. Except possibly for the leading monomial of $Q$, they lie outside its principal monomial ideal. Cover this complement by four slices fixing one exponent. On a slice fixing one more exponent leaves at most one minimal head, by divisibility. Exactly $b$ extra independent columns occur. Hence just $O(b+w)$ corrected columns need to be built.

Each division can visit at most $O(w^3)$ monomials with a constant number of field operations per monomial. There are at most $O(w)$ same-degree replacements, each of length $O(w^2)$. Only $O(w^2)$ monomials remain in each corrected column. Precomputing the candidate evaluation matrix on $U$ takes $O(bw^2)$ operations. Evaluating one correction takes $O(bw^2)$, eliminating it with representations takes $O(b^2)$, and expanding the coefficients of a dependency takes at most $O(bw^2)$ more. The resulting bound is

$$
O\big(w^4+(b+w)(w^3+bw^2+b^2)\big).
$$

This includes the $O(w^3)$ output coefficients. At most $b+1$ field inversions are needed in the partial-slice branch. An inversion is a unit operation in the bound. The code counts all multiplications used for inversion by exponentiation and records the number of inversions separately. The branch uses at most $O(w^4)$ words when $b\le5w$. Ordered-map indexing and data motion are outside the field model. [pcc:unverified]

The [selector](main.rs) first uses the maximal algorithm when $s=2w^2-4w+4$. It then uses the correction if $h>0$ and $b\le5w$, and otherwise uses the general selector from PR #2734. In particular the $O(w^4)$ partial-slice guarantee does not extend to arbitrary residual sizes. The uncapped path is measured separately on all eligible positive-defect cases. [pcc:unverified]

## Three prescribed roots and a linear residual

Fix three distinct marks and write $Q=L R$ with any nonconstant affine linear $R=a+cu+dv+er$. The complete slices alone contribute $(3w^2-3w+2)/2$ multisets. The following statements distinguish a class with a quartic bound from the worst-case choice of domain. [pcc:unverified]

### Explicit positive residuals

Take $R=u$, $w=3+2m$, marks $0,1,2$ and remaining nodes

$$
E=\{8^i,-2\cdot 8^i:1\le i\le m\}
$$

over the rationals or modulo any prime greater than $6\cdot8^m$. There is no modular wrap to zero for a nonzero triple sum. In a zero sum, group by exponent and consider the least exponent. Its integer coefficient must be divisible by eight and lies between $-6$ and $3$. It must be zero, which uses all three entries at that exponent, two positive and one negative. There are exactly $m$ residual multisets. Thus $b=m$, $s=\Theta(w^2)$ and the defect $(w-3)(w-2)/2-m$ is positive. This gives the quartic field bound on an unbounded family with a growing correction. [pcc:unverified]

### Any linear residual on a sufficiently large field

Here is a uniform count of how many domains have the requisite small residual. For a finite field with $q$ elements set $M_0=q-3$, $n=w-3$. Consider all $n$-element subsets of the unmarked nodes with equal weight. There is no randomness in the algorithm.

If $R$ is proportional to $H(d)$, either the fourth mark makes the set maximal, or no correction is needed. Otherwise no unmarked node gives a complete slice. Over the whole pool of $M_0$ nodes, the sharpened linear estimate of [the gap proof](../s4_grid_gap_20261212/README.md) bounds the number of three-distinct zero multisets by $(M_0^2+2M_0)/6$. At most $3M_0$ zero multisets have exactly two equal entries. At most $n$ all-equal multisets can be selected, even if the entire diagonal vanishes in characteristic three.

The proportion of subsets containing any given $j$ distinct nodes is at most $(n/M_0)^j$ by cancellation of binomial coefficients. Therefore the fraction of domains needing more than $5w$ corrections is at most

$$
\frac{3M_0(n/M_0)^2+(M_0^2+2M_0)(n/M_0)^3/6}{5w-n}.
$$

Indeed, each such domain contributes more than $5w-n$ zero multisets with at least two distinct entries. This bound tends to zero whenever $w^2/q\to0$, uniformly in the chosen linear factor. For large $w$ these nonproduct cases have positive defect by the gap classification. The quartic branch thus covers almost all such domains in this regime. This fraction follows from counting subsets independently of the panel. [pcc:unverified]

For arbitrary domains $b$ can grow quadratically, as in the full prime-field zero-sum example in PR #2737. Obtaining a quartic bound for every linear residual on every domain remains open here.

## Operation counts

[All totals](results.tsv) · Stages for the [original](old-stages.tsv), [boundary study](held-stages.tsv) and [prospective](fresh-stages.tsv) panels · [One-page PDF](report.pdf) · [SVG](report.svg)

The comparison columns give the selectors from [#2733](https://github.com/isogeny-labs/cryptanalysis/pull/2733) and [#2734](https://github.com/isogeny-labs/cryptanalysis/pull/2734) and the frozen selector from this study. Changes use #2733 as the denominator. Each row sums the field counts of its inputs once. A long prefix has more influence on that total than a short one. Prefixes within families are correlated.

| Panel or family | Cases | #2733 | #2734 | New | Lower / equal / higher | Saved |
|---|---:|---:|---:|---:|---:|---:|
| Original | 18 | 38,092,209 | 78,190,010 | 11,517,827 | 4 / 14 / 0 | 69.76% |
| Boundary study | 20 | 302,240,263 | 496,340,256 | 38,257,616 | 5 / 15 / 0 | 87.34% |
| Previous panels | 38 | 340,332,472 | 574,530,266 | 49,775,443 | 9 / 29 / 0 | 85.37% |
| Prospective | 20 | 3,426,045,600 | 5,458,242,885 | 183,415,864 | 19 / 1 / 0 | 94.65% |

| Panel or family | Cases | #2733 | #2734 | New | Lower / equal / higher | Saved |
|---|---:|---:|---:|---:|---:|---:|
| Interior | 4 | 28,326,836 | 68,424,637 | 1,752,454 | 4 / 0 / 0 | 93.81% |
| Near | 5 | 280,995,213 | 475,095,206 | 17,012,566 | 5 / 0 / 0 | 93.95% |
| Both targets | 9 | 309,322,049 | 543,519,843 | 18,765,020 | 9 / 0 / 0 | 93.93% |
| sumline | 4 | 1,337,497,596 | 1,827,838,478 | 64,992,876 | 4 / 0 / 0 | 95.14% |
| prodline | 4 | 946,315,616 | 2,352,933,085 | 57,625,352 | 4 / 0 / 0 | 93.91% |
| pairplane | 4 | 807,399,596 | 940,289,756 | 36,075,541 | 4 / 0 / 0 | 95.53% |
| oneslice | 4 | 276,359,969 | 276,359,969 | 17,947,645 | 4 / 0 / 0 | 93.51% |
| binary | 2 | 24,737,351 | 23,686,061 | 735,543 | 2 / 0 / 0 | 97.03% |
| ternary | 2 | 33,735,472 | 37,135,536 | 6,038,907 | 1 / 1 / 0 | 82.10% |

### Largest widths in the original targets and new prime families

| Family | Width | Marks | Surviving | Remaining | #2733 | New | Saved |
|---|---:|---:|---:|---:|---:|---:|---:|
| interior | 20 | 2 | 411 | 11 | 20,159,322 | 1,094,230 | 94.6% |
| near | 24 | 3 | 874 | 45 | 181,557,160 | 10,927,210 | 94.0% |
| sumline | 32 | 3 | 1587 | 98 | 833,426,564 | 39,170,418 | 95.3% |
| prodline | 32 | 3 | 1589 | 100 | 532,188,089 | 33,990,940 | 93.6% |
| pairplane | 32 | 2 | 1114 | 90 | 455,833,638 | 19,980,432 | 95.6% |
| oneslice | 32 | 1 | 628 | 100 | 183,701,508 | 11,605,525 | 93.7% |

In the tables on disk, `boundary` is the #2733 selector and `selected` is the #2734 selector. The label `previous` is the #2730 reference on the two earlier panels. The label `blocks` runs the degree-block calculation alone. The label `peel` calls the uncapped correction when eligible. The label `new` applies the frozen policy. Records for individual stages split additions, products and inversion markers.

The [driver](main.rs) checked the 298 calculations against the ordered lists of coefficients from #2733. It evaluated one copy of each identical list at every retained multiset and compared independently with scalar elimination through width eight. The earlier inputs replayed the frozen stage counts from #2733 and #2734, including the previous and pure block paths. The 18 original inputs also matched the earlier selected counts and the ten available basis snapshots. All 2,391 stage rows add up to the listed totals. [pcc:unverified]

All nine original target rows improve. The other 29 earlier inputs tie. In the fresh panel 19 rows improve and the maximal ternary case ties. Every eligible row actually had $b\le5w$, so the uncapped and selected partial-slice paths agree. These data do not locate an empirical crossover or test a large-residual fallback at scale. The binary and ternary examples have either no residual rows or maximal size. Separate small tests exercise nonempty residuals in characteristics two and three. [pcc:unverified]

At width 32 the sumline case retains 1,587 points. Three marked roots cover 1,489 of them, leaving only 98 residual pivots. Constructing and evaluating corrected columns takes more operations than the residual elimination and lift combined. This distinction matters for scaling to larger residuals. [pcc:unverified]

### Where the arithmetic goes

These are the largest widths taking the partial-slice branch in each family. The second group includes the product of marked factors, trace construction and reduction on the slices. The third includes evaluation of the corrected columns.

| Family | Width | Target and scan | Slice relations | Correction columns | Rank and lift | Total |
|---|---:|---:|---:|---:|---:|---:|
| interior | 20 | 45,111 | 995,069 | 36,208 | 17,842 | 1,094,230 |
| near | 24 | 247,829 | 5,150,617 | 4,717,510 | 811,254 | 10,927,210 |
| sumline | 32 | 611,736 | 15,704,088 | 19,856,258 | 2,998,336 | 39,170,418 |
| prodline | 32 | 354,218 | 11,103,643 | 18,496,807 | 4,036,272 | 33,990,940 |
| pairplane | 32 | 527,772 | 8,927,061 | 8,564,995 | 1,960,604 | 19,980,432 |
| oneslice | 32 | 258,409 | 5,293,251 | 4,008,537 | 2,045,328 | 11,605,525 |
| binary | 16 | 85,439 | 368,754 | 38 | 0 | 454,231 |
| ternary | 17 | 105,269 | 868,336 | 38 | 0 | 973,643 |

## Reproduction and evidence

Use `./verify.sh` with Rust, Bash and GNU coreutils. It checks [hashes](inputs.sha256), regenerates [the 20 new prefixes](fresh.tsv) with [fixtures.rs](fixtures.rs), runs the tests and rebuilds all four measured tables. On the shared host compilation and tests use `exp build` and the panel uses `exp compute`. The [protocol](protocol.txt) at `0a2220787` preceded the input freeze at `aef8ef9f6`. The runs use checked arithmetic on the specified fields, with rustc 1.100.1 and a single code generation unit. The host was a Threadripper PRO 9975WX. Operation counts have no timing component.

[Field arithmetic](field.rs) charges each executed field addition, subtraction and multiplication once. The two extensions use table arithmetic with the polynomial bases in the protocol. Composite tags 64 and 81 distinguish signed arguments in the inherited prime kernels from canonical extension elements. Integer trace coefficients are embedded in the prime subfield. An extension operation is one operation in that extension, without weighting it by prime-field cost. The five initial [Rust controls](tests.rs) include dense elimination, nonempty corrections over both extensions, complete and empty sets, zero and repeated roots, and equality of the generalized maximal trace and the original stage counts on prime controls.

The first small comparison at `d5d8bbd87` exposed missing degree-$w$ replacements after division. The fix at `bf960545f` passed those tests. The [first full run](initial-failure.txt) stopped at the last ternary input. In both extension families $1+u+v+r=(1+x)(1+y)(1+z)$. In the binary family $-1$ is already marked. In the ternary family $-1$ first appears in the longer prefix, creating a fourth complete slice. The mistaken positive-defect assertion was removed and the extension version of the maximal trace was tested against independent elimination. The corrected run uses `b2dbed74c` with the original inputs and selection rule. This is a rerun following a correctness repair, with no tuning to the observed counts. [pcc:unverified]

A later sixth test at `23aec758f` checks the growing zero-sum example for $m=1,2,3,4$ over the field of order 65,537. It verifies the number of residual rows and compares each coefficient with dense elimination. This added test leaves the measured algorithms unchanged. [pcc:unverified]

## Partial Lean proof map

[GridPeel.lean](GridPeel.lean) models the two evaluation spaces and coefficient spaces by additive commutative groups. In namespace `GridPeel`, `prefixDecision` proves a span equivalence for any prefix once the slice columns are independent. The map $f$ gives the earlier slice coefficients, and $v$ maps the earlier corrected columns to their residual values. The query has slice coefficients $x$ and residual $y$. The proof allows dependent columns in $v$. The lemma `uniqueLift` adds independence of $v$ on the selected columns and proves uniqueness on the combined system. The lemma `recover` proves simultaneous cancellation in both evaluation spaces. The lemma `budget` bounds the variable terms in the arithmetic estimate for $0\le b\le5w$, $w\ge1$. [pcc:unverified]

Run `lake env lean /absolute/path/to/GridPeel.lean` in a prepared checkout of crypto-lean `d3eb3b2a661637f7ee708cb247935cafb0fb10e6` with Lean 4.35.0 and Mathlib `cfc55fc58714a59dc06e6e79edc6d1d95140d3c2`. The [axiom audit](lean-axioms.txt) lists no axioms for the first two results, and only `propext`, `Classical.choice` and `Quot.sound` for the other two. The separate [corpus](../../../tools/lean/registered-mathlib-sources-20261117.json) pins Lean 4.35.0-rc4 with Mathlib `021c46bdd042f67b538b9f9871d556a93713a9a9`. The local environment lacks `lean4checker --fresh`.

The identification of complete nodes and standard monomials, construction of the slice normal forms, identification of the prefix maps, operation accounting, family arguments, and correspondence with Rust are written proofs. The Lean declarations do not verify the Rust implementation.

## Next question

The full prime-field zero-sum family has a genuinely quadratic residual. Can we compute the ordered bivariate interpolation profile and lift all its normal forms in quartic field cost there? A general solution should account for all slice corrections including the dense residual evaluations and the final reduced coefficients.
