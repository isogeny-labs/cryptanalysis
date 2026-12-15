# How many quadratic coordinates does each S₄ input need?

**All 891 minima are certified.** Four pivot flags and the quotient dimension select the graph, with six more flags checked on six inputs. The result uses 17,166 equations through degree two, down from 52,281 in [#2818](../s4_nine_20261213/README.md). The extra equation savings come with 40 unavoidable increases from regularity two to three at the minimum size. [pcc:unverified]

![Minimum coordinate counts for the 891 cases](report.svg)

The fixed panel consists of width-11 algebras over $\mathbb F_{13}$. We keep $u,v,r$, the elementary symmetric coordinates, and add triangular functions quadratic in earlier coordinates. Each variable has weight one. We seek the fewest new coordinates admitting equations of degree at most two for the entire vanishing ideal, with degree of regularity at most three. As in [#2817](../s4_macaulay_20261213/README.md), this requires the highest homogeneous parts of the equations to generate every cubic. This is a statement about the constructed presentations. The solving degree on the original equations remains open. [pcc:unverified]

## Lower bounds from the whole set and its subsets

Write $n$ for the number of survivors and $H(j)$ for the plain rank through degree $j$. Let $a=H(1)$, including constants. With $k$ new coordinates the lifted affine span has dimension $R\le a-1+k$. Use the full space of linear and quadratic relations, which can only increase homogeneous ranks. Eliminate all linear relations. In $R$ variables set

$$W(R)=(R+1)(R+2)/2,\qquad T(R)=R(R+1)(R+2)/6.$$

Full cubic span implies interpolation through degree two by reducing higher monomials. Hence there are $q=W(R)-n$ independent quadratic heads after elimination. Their $Rq$ linear multiples must span all $T(R)$ cubics, giving

$$3n\le (R+1)(R+2)\le (a+k)(a+k+1).$$

We also require $H(2)+ka+\binom{k}{2}\ge n$ by the [triangular rank recurrence](../s4_cascade_20261213/README.md). On this panel the latter changes only (8119,3) and (8119,6). They have $n=6$ and $H(2)=5$, ruling out zero auxiliaries despite sufficient product count. The first implementation omitted this check in the constructor and stopped at (8119,3). The corrected constructor checks this branch explicitly. [pcc:unverified]

**Restriction principle.** Take any subset of $t$ survivors lying in a plain affine space of dimension $d$. Its lifted affine span has dimension $s\le d+k$. Restriction to that span is surjective on linear forms modulo constants and thus on homogeneous polynomials of every degree. Passing to highest parts commutes with the linear part of the affine substitution, with a zero image allowed when degree drops. Full cubic span upstairs would therefore imply full cubic span on the subset. In particular

$$3t\le (d+k+1)(d+k+2).$$

The [independent audit](audit.rs) reconstructs the largest relevant flats from spanning tuples. In [ranks.csv.xz](ranks.csv.xz), indices are zero-based positions in the lexicographically sorted survivor list. Each of the twelve witnesses violates the subset bound at its first candidate count $k_0$. [pcc:unverified]

| Inputs | $n$ | $k_0$ | Restriction | Minimum $k$ | Cubic loss at $k_0$ | Forced syzygies |
|---:|---:|---:|---|---:|---:|---:|
| 4 | 8 | 1 | 5 on a line | 2 | 2 | 10 |
| 2 | 12 | 2 | 11 in a plane | 3 | 4 | 14 |
| 2 | 13 | 2 | 12 in a plane | 3 | 8 | 13 |
| 4 | 14 | 2 | 12 in a plane | 3 | 8 | 8 |

For the last two columns assume degree-two interpolation at $k_0$. It forces $s=d+k_0$ since $W(s-1)<t$ at that maximum. At most $s(W(s)-t)$ cubic products are available there. Thus at least $L=T(s)-s(W(s)-t)$ cubic dimensions are missing upstairs too. At full lifted linear dimension $R=a-1+k_0$, rank-nullity forces at least $R(W(R)-n)+L-T(R)$ linear syzygies. These syzygy bounds are conditional on that full linear dimension. The exclusions themselves hold even with extra linear dependencies. The eight plane cases explain **all eight product-count exceptions in #2817**. The measured losses and syzygies there equal both bounds. [pcc:unverified]

## Explicit witnesses

Each row gives its own list, with $A,B,C,D,E,F$ naming the first six new entries from left to right within that row. Coefficients are modulo 13. [pcc:unverified]

| $k$ | Inputs | New coordinates |
|---:|---:|---|
| 0 | 4 | Empty |
| 1 | 36 | $u^2$ |
| 2 | 4 | $u^2+uv, v^2-2uA$ |
| 3 | 103 | $u^2-4ur, v^2-Ar, r^2+6BA$ |
| 4 | 190 | $u^2+7vr,v^2,r^2,A^2$ |
| 5 | 142 | $u^2,v^2,r^2,A^2+9uv,B^2+8vA$ |
| 6 | 124 | $u^2,v^2,r^2,A^2,B^2,C^2+uv$ |
| 7 | 212 | $u^2,v^2,r^2,A^2,B^2,C^2+uv,AB$ |
| 8 | 62 | $u^2,v^2,r^2,A^2+8AC,B^2+4Du,C^2-2vA,D^2-rA,E^2+7CD$ |
| 9 | 14 | $u^2,v^2,r^2,A^2,B^2,C^2,AB,BC,A(C+u)$ |

The [initial screen](initial.csv) tried up to 48 seeds per input. Code 999 marks a miss. The [probe](probe.txt) located flats by directions and normals. The [shared search](shared.txt) found one seed per adjusted count. For four, seed seven uses $v^2-r^2,r^2+3A^2,8A^2$ after $A$, related to the displayed entries by an invertible linear transformation. [Short variants](short.txt) supplied the graphs at five through seven. After [64 further misses](eight.txt) at eight, [seed 14](deep.txt) supplied a sparser alternative to the shared seed. These later screens record the first failed input per rejected candidate, followed by the rank deficits. Search failure proves no lower bound. All decisions were developed on this panel. [pcc:unverified]

The [constructor](main.rs) uses only coefficients and identifiers. It obtains $n$ as quotient codimension and $a$ by counting nonpivots through degree one, as in [#2813](../s4_selector_20261213/README.md). Starting at $a-1$ it looks up the least dimension passing the cubic count. If no auxiliary is required it checks the plain quadratic rank. The panel-specific increment applies at $n=8$ with preliminary count one, or at preliminary count two. The audit checks the interpolation inequality at every relevant budget, supplies a geometric exclusion wherever an increment was used, independently evaluates every relation, and computes full homogeneous Macaulay ranks in the original variables. The cubic span is full and the remaining quotient dimension equals the survivor count. Vanishing then certifies ideal equality as in #2818. This closes every gap. [pcc:unverified]

## Matched costs

| Policy | Equations | Presentation products | Signed additions | Inversions |
|---|---:|---:|---:|---:|
| #2817 with cubics | 42,650 | 246,797,066 | 245,573,983 | 42,154 |
| #2818 uniform nine | 52,281 | 170,580,768 | 169,981,802 | 26,502 |
| Minimum per input | 17,166 | 79,790,380 | 79,177,394 | 26,502 |

The minimum systems contain eight linear equations and 17,158 quadratics. Across degree two they use 43,700 raw columns and 39,027 modulo the defining graph heads. Each list has independent quadratic heads by its distinct square or pair terms. Four inputs have regularity two and 887 have three. Against both baselines, all 40 regressions satisfy $a+k<n$, so no graph of that size can interpolate through degree one. [pcc:unverified]

| Including shared setup | Products | Signed additions | Inversions |
|---|---:|---:|---:|
| #2817 | 2,579,954,261 | 2,541,024,339 | 339,976 |
| #2818 | 2,503,737,963 | 2,465,432,158 | 324,324 |
| Minimum per input | 2,412,947,575 | 2,374,627,750 | 324,324 |

Selection uses 3,600 flag inspections, 3,558 increments counting nonpivots, six partial-count additions and 4,659 dimension increments with no field operations. Products fall on 815 cases against #2818 and rise on all 62 eight-coordinate cases. Fourteen tie. Relative to #2817 products fall on 870 inputs and rise on 21. Counts include recursive grid steps, corrections including unit factors, pivot normalization and elimination. They exclude discovery, coefficient generation, indexing, copies, modular reductions and audit under the same parent conventions. No timing inference follows. [pcc:unverified]

## Replay and proof scope

After the checkpoint gate run `./verify.sh`, optionally giving a new absolute output path for the [complete stream](systems.sha256). Each R term has its coefficient followed by twelve exponents, plain variables first, unused slots zero. See the [protocol](protocol.txt), [pins](inputs.sha256) and [results](results.csv.xz). Run `python3 report.py` to check joins and regenerate the chart, then `rsvg-convert -f pdf -o report.pdf report.svg` for the [PDF](report.pdf). PCC-20261214-ea34bc awaits independent verification. [pcc:unverified]

[Qmin.lean](Qmin.lean) verifies the capacity inequality from the dimension and product bounds, propagation of full rank given the codimension inequality and the syzygy lower bound from rank-nullity and loss. The geometric restriction proof, polynomial instantiation and finite calculations remain outside Lean. The [axiom audit](lean-axioms.txt) lists propext and Quot.sound. No external kernel replay was run. [pcc:unverified]
