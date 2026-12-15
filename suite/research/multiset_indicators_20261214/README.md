# Indicator coordinates on fully known grids

On thirteen full $\mathbb F_{13}$ summation grids, direct quadratic rules with indicator coordinates use **19,037 terms**, down from 128,924 for the best triangular costs in [#2859](../multiset_rewrites_20261214/README.md). Allowing arbitrary quadratic equations on the winning frames takes the total to **18,589**. A lower bound of **16,418** applies even when the auxiliary functions are arbitrary. This leaves at most 2,171 terms between the construction and the optimum under the fixed dimension and coordinate requirements below. [pcc:unverified]

**The construction requires the sites.** The same elementary coordinates $u,v,r$ are retained, but each grid gets its own auxiliary functions. This is a way to represent an already split algebra. It gives no speedup claim for finding sites or solving the original polynomial system. All systems here have regularity two. [pcc:unverified]

## What was optimized

Each column below sums thirteen grids, with 14,424 equations in all. Every nonzero term counts, including heads and constants. See [costs.csv](costs.csv) for the per-grid minima. The two #2859 comparisons take the best of its five lists separately on each grid, using the pinned [parent table](../multiset_rewrites_20261214/costs.csv). [pcc:unverified]

| Coordinates | Equation class | Terms |
|---|---|---:|
| #2859 | Triangular with up to two products | 128924 |
| #2859 | Independent with up to two products | 128916 |
| Indicators | One product per row, all frames | 19037 |
| Indicators | Unrestricted, all direct winners | 18589 |
| Arbitrary completions | Lower bound | 16418 |

The direct search considers every affine frame. The unrestricted search considers every basis **on each direct winner** and takes the best tied frame on each grid. An omitted frame with worse direct cost might improve the unrestricted result. For example at $t=0$, omit sites 2, 10, 14 and 32 in zero-based parent order. The 1,590 short rules cost 1,774 terms. The remaining six rules cost 241 directly or $28+28+32+38+43+44=213$ with independent equations. [pcc:unverified]

## Why the representation works

Let $P$ consist of the $n$ distinct elementary triples on one grid. Choose a set $F$ of four sites on which the matrix with columns $1,u,v,r$ is invertible. For each $p\in P\setminus F$, append the function $d_p(x)=[x=p]$. The resulting $n$ affine monomials are independent by restricting first to $F$ and then to its complement. More explicitly, interpolate any function $h$ by its unique affine form $L_h$ on $F$. Then [pcc:unverified]

$$h=L_h+\sum_{p\notin F}(h(p)-L_h(p))d_p.$$

The $m=n(n-1)/2$ products of the $n-1$ variables reduce by this formula. For any variable $f$, the rule $fd_p=f(p)d_p$ is immediate. In particular $d_p^2=d_p$ and $d_p d_q=0$ for distinct sites. Only $u^2,uv,ur,v^2,vr,r^2$ need interpolation. For $a=n-4$, the cost of the other $m-6$ rules is [pcc:unverified]

$$B=m-6+a+\sum_{p\notin F}|\mathrm{supp}(p)|.$$

Reduction decreases degree until only affine terms remain. Evaluation onto the functions on $P$ is surjective and the quotient has dimension at most $n$, so it is exactly that function algebra. Its graph projects bijectively to $P$ and elimination recovers the vanishing ideal there. A change of auxiliary functions between two affine bases fixing $1,u,v,r$ is invertible affine. The entire degree-two layer occurs as leading forms and there are no affine relations. This proves regularity two in the same leading-form convention as the parent. [pcc:unverified]

## Exact unrestricted cost on a fixed frame

In any independent basis of the $m$ vanishing equations of degree at most two, choose six rows whose projections to the six elementary products are independent. Replace all other products in these rows by their short right sides. This never raises weight, since each replacement produces at most one term. The new rows are determined by their projections by affine independence. The remaining $m-6$ original rows cost at least $B$ in total. Indeed, the only possible one-term equations are zero products, and all such products occur among the short rules. Independence allows each at most once. All other rows cost at least two. Conversely adjoining those short rules to any six independent residual rows gives a basis by block elimination. Thus the optimum is exactly $B$ plus the optimum on six coordinates. [pcc:unverified]

[frames.rs](frames.rs) visits the $(13^6-1)/12=402234$ nonzero directions up to scaling and takes independent rows by increasing weight. [check.cpp](check.cpp) instead enumerates combinations in the returned basis ordered by nondecreasing weight $w_i$. Normalize the last nonzero coefficient to one. For every last index $i$ the verifier checks that every such combination costs at least $w_i$. Consequently all rows cheaper than $w_i$ lie in the preceding $i-1$ dimensional span, indexing from one. The $i$th cheapest row in any basis costs at least $w_i$. These simultaneous lower bounds prove optimality, including at ties. [pcc:unverified]

## A lower bound independent of the indicators

Keep $u,v,r$ and any $a=n-4$ functions completing the affine basis. For $f=u,v,r$, let $z_f$ count its zeros on $P$. Multiplication by $f$ in the function algebra has kernel dimension $z_f$, since its kernel consists of functions supported on the zero set. Thus at least $(a-z_f)_+=\max(0,a-z_f)$ products of $f$ with the independent auxiliary functions are nonzero. All $a$ auxiliary squares are nonzero, and direct evaluation checks all six elementary products are nonzero as functions on each grid. These are disjoint sets of monomials. [pcc:unverified]

At most one independent singleton row is possible per identically zero product. Every other row costs at least two, which gives [pcc:unverified]

$$\mathrm{cost}\ \ge\ m+6+a+\sum_{f\in\{u,v,r\}}(a-z_f)_+.$$

This holds for any independent quadratic equation basis with the indicated completion, with no restriction on how many products occur per equation. It is a bound on support for fixed variables and dimension. [Indicators.lean](Indicators.lean) proves the multiplication and disjointness identities and the support inequality conditional on the singleton capacity. The kernel argument, frame search and optimality checks are outside Lean. [pcc:unverified]

## Construction and audit costs

Run `./replay.sh` in this directory. [sites.py](sites.py) reproduces the pinned parent enumeration on 455 sorted triples per parameter, 5,915 resultant tests altogether. [test_indicators.py](test_indicators.py) checks the same sites independently by Sylvester determinants. The search tests 3,064,265 four-subsets, with 2,754,183 invertible frames, and computes six residuals on all sites for each valid frame. For the 18 tied or unique winners, the search scores 7,240,212 projective directions in all. The independent checker scores frames by cofactors and a table of the $13^4$ affine forms per grid, then checks the same number of directions using the basis combinations. These are enumeration counts. They exclude no grids and give no wall-clock comparison with #2859. [pcc:unverified]

In [proof.txt](proof.txt) a G record gives the parameter, grid size, valid frame count, minimum direct weight and number of ties. Each F record gives the four omitted indices, $B$, then six groups consisting of a weight and six coefficients in the elementary product order above. Interpolation recovers the entire affine right side. The Python check reconstructs those coefficients, checks all short products pointwise, verifies independence and compares both costs with the pinned references. [pcc:unverified]

PCC-20261214-b0df31 awaits independent verification. [pcc:unverified]
