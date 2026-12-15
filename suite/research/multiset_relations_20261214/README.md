# Sparse equations for the same quadratic graphs

For plan 6 of [#2857](../multiset_frontier_20261214/README.md), changing the equation basis reduces the aggregate support from **611,111 to 110,021 terms** across thirteen full $\mathbb F_{13}$ summation grids. That is a factor of 5.55. Every one of the 65 individual comparisons across five lists more than halves its term count. The coordinates, variable and equation counts, ideal and regularity two are unchanged. The construction still requires the parent coefficient quotient. The counts measure algebraic support, with no timing, byte-storage or original solving-degree inference. [pcc:unverified]

## Matched comparison

Each line sums thirteen systems with 14,424 equations in total. The original column counts the nonzero right-side coefficients **plus one head per equation**. For example, #2857 reported 596,687 nonzero right-side entries for plan 6. Here $596687+14424=611111$. The linear bank is the first quadratic reference from [#2853](../multiset_degree_20261214/README.md). [pcc:unverified]

| List | Original | Proportional grouping | Through weight four | Twelve orders added | Final | Lower bound |
|---|---:|---:|---:|---:|---:|---:|
| 6 | 611111 | 151547 | 151547 | 117296 | 110021 | 37467 |
| 8 | 612851 | 175034 | 156526 | 121239 | 113744 | 38238 |
| deg22 | 611173 | 172322 | 150605 | 118042 | 110454 | 37920 |
| deg23 | 611478 | 154295 | 154295 | 119794 | 112638 | 37611 |
| linear | 609439 | 146460 | 146460 | 113083 | 106288 | 36876 |

The next table counts **additional independent relations** at each exact support size after first maximizing the counts at lower weights. No one-term relations occur. The [per-grid records](costs.csv) give cumulative ranks and costs. In particular, three- and four-term relations on plan 6 add no rank beyond the binomials. The two mixed starts have different behavior. [pcc:unverified]

| List | Weight 2 | Weight 3 | Weight 4 | Longer rows needed |
|---|---:|---:|---:|---:|
| 6 | 11551 | 0 | 0 | 2873 |
| 8 | 11036 | 387 | 0 | 3001 |
| deg22 | 11025 | 558 | 9 | 2832 |
| deg23 | 11503 | 0 | 0 | 2921 |
| linear | 11748 | 0 | 0 | 2676 |

## Why the graph and regularity are preserved

Use the [thirteen full grids](../multiset_frontier_20261214/README.md) over $\mathbb F_{13}$ at the first prefix admitting regularity two for each parameter and list. Let $n$ be the number of sites. The constant and the $n-1$ coordinate functions give a basis of the split algebra. The remaining $m=n(n-1)/2$ words of degree at most two are the quadratic products. Write $C=[I_n\mid B]$ for their combined coefficient matrix in this affine basis. The old relations are the columns of $\binom{-B}{I_m}$. [pcc:unverified]

A row in this report is a vector in $\ker C$ written as an equation in these words. Projection onto its quadratic part is an isomorphism onto $\mathbb F_{13}^m$, by the displayed basis. Hence $m$ valid rows with independent quadratic parts span precisely the old relation space. The row change is invertible over the base field and preserves the ideal, including its scheme structure. The new highest parts span the entire quadratic layer and no nonzero affine relation exists. Regularity as the first full homogeneous layer of the top forms remains two. The new equations can contain several quadratic terms. They need not give a direct rewrite for a single product. [pcc:unverified]

## Short relations and a lower bound

Let $r_j$ be the rank of the span of **all** relations with at most $j$ nonzero coefficients. Count each distinct monomial once per equation after collecting terms. Include constants and all quadratic terms. The following steps certify $r_1$ through $r_4$. [pcc:unverified]

1. Each zero column gives one unit relation. Among nonzero columns group proportional vectors and keep the first in each class. Relate each discarded column to its representative by a binomial. These rows are independent by their distinct discarded positions. They span all relations of support at most two. If $s$ classes survive, then $r_2=n+m-s$. [pcc:unverified]
2. Substitution of representatives, with the appropriate scale, cannot increase support. The kernel of substitution is exactly the space just removed. Therefore computing the remaining ranks on the $s$ columns and adding $r_2$ is exact. [pcc:unverified]
3. On the representatives, record single columns and all $C_i+cC_j$ with $i>j$ and $c\ne0$. Normalize each nonzero image and scale its formal coefficient vector the same way. All these images are nonzero since representatives are pairwise nonproportional. Group identical normalized images. Within each group subtract the first record from each later one, placing singletons first. [pcc:unverified]
4. Every three-term dependence can be split as a singleton equaling a rescaled pair. Every four-term dependence splits into two pairs. In either case normalization puts the two records in the same group, so their difference recovers the dependence up to nonzero scale. Differences to a common first record span every difference in that group. For triples the singleton is first, so those differences already have support at most three. This proves exactness at both thresholds without needing every pair of records in a group. [pcc:unverified]

Any basis of $m$ rows contains at most $r_j$ rows of weight at most $j$. Summing the resulting bounds on the numbers of rows of weight greater than $0,1,2,3,4$ gives
$$
 \text{total support}\ \ge\ 5m-r_1-r_2-r_3-r_4 .
$$
The construction attains all four short-row counts simultaneously. Above weight four we have upper bounds from the explicit bases. The gap to the displayed lower bound is unresolved. [pcc:unverified]

## Completing and shortening the basis

The [builder](basis.py) works on the coefficient columns alone. For the proportional baseline, take the unit and binomial rows and retain the input reduction for each remaining quadratic representative. For the next stage add the short collisions to the candidate pool. For the third stage add fundamental relations from twelve further orders of the representative columns. Assign each lifted variable the exponent triple of its first listed definition term and add exponent triples for products. Sort lexicographically using each of six coordinate permutations, both ascending and descending. The exponents determine ordering only. Elimination always uses the actual polynomial vectors, including all terms of mixed definitions. [pcc:unverified]

For each order, record the expansion of each dependent column against the independent ones seen so far. Choose rows in order of increasing support, retaining each independent quadratic projection. The discarded product positions already have pivots from the unit or proportional rows. This greedy procedure minimizes total weight within the candidate pool since, after each weight threshold, it spans every candidate through that threshold. The packed elimination reduces every byte before reuse and each unreduced sum is bounded by $12+12^2=156$. [pcc:unverified]

Finally [polish.rs](polish.rs) replaces a longer row $r$ by $r-a s$ with a different selected row $s$ and $a\ne0$. Count cancellations where $r_i/s_i=a$ on the common support and subtract the number of newly introduced positions where $s_i\ne0=r_i$. For each target take a largest strict gain and repeat sweeps until none remains. Each replacement is invertible and decreases integer support. [pcc:unverified]

The final basis is locally minimal under **any single scaled row addition**. A target of weight at most four cannot be shortened, since that would increase an already maximal lower-weight count. For longer targets, a gain requires more than half the source support to lie in the target support. The [verifier](test_relations.py) checks the exact cancellation counts for all possible improvements after this filter, including the discarded-column rows. This leaves open changes involving several sources or intermediate increases. [pcc:unverified]

## Independent checks and replay

[short.rs](short.rs) hashes complete coefficient vectors normalized at their first nonzero position. The [independent Rust check](verify.rs) sorts complete site evaluations, normalizes at the last nonzero position and uses a separate enumeration with the last representatives of each class. The Python audit recomputes the grids by direct evaluation of the symmetric resultant on sorted triples, checks independence of the affine columns and verifies all 72,120 equations pointwise and all 65 quadratic projection ranks. It checks both reference digests and compares the short ranks with those of the selected rows. The two collision implementations share the mathematical reduction to pairs. Each processes 33,133,968 weighted pairs in total, excluding singletons. [pcc:unverified]

[Relations.lean](Relations.lean) proves the threshold sum in Relations.count and Relations.bound assuming positive row weights and the four rank upper bounds on row counts. Relations.bucket proves the difference-to-representative implication under subtraction closure and the common-subtrahend identity. The [axiom receipt](lean-axioms.txt) records propext and Quot.sound for the counting results and no axioms for the bucket lemma. The linear algebra, finite enumeration and executable checks remain outside Lean. The [protocol](protocol.txt) fixes the comparison. [pcc:unverified]

Run `./replay.sh /tmp/T760-results` with a fresh destination to reproduce the [pinned outputs](outputs.sha256). The two JSON arrays correspond in order to [costs.csv](costs.csv). Each system is a list of rows and each row a list of zero-based column and nonzero coefficient pairs. Columns start with 1, then $u,v,r$, then the chosen auxiliary prefix in [published order](../multiset_frontier_20261214/plans.json) or the [linear bank](../multiset_degree_20261214/formulas.json). The quadratic columns follow in lexicographic order of nondecreasing variable index pairs. The file ordered.json holds the basis before the last descent, and rows.json holds the final equations. [pcc:unverified]

PCC-20261214-5ff67d awaits independent verification. [pcc:unverified]
