# Nine auxiliaries remove every cubic generator

A single depth-two graph gives equations of degree at most two with **degree of regularity at most three on all 891 inputs**. Nine is the minimum uniform auxiliary count for this target. Use the fixed width-11 S₄ panel over $\mathbb F_{13}$ and retain its three elementary symmetric coordinates $u,v,r$. Adjoin

$$A=u^2,\qquad B=v^2,\qquad C=r^2,$$

then use these six coordinates in order

$$A^2,\quad B^2,\quad C^2,\quad AB,\quad BC,\quad A(C+u).$$

The [constructor](main.rs) computes the linear and quadratic relations of the graph on the surviving triples. These include all consequences needed for the result. The nine defining equations alone do not specify the surviving set. The exact regularity remains two on 44 inputs and three on 847, matching [#2817](../s4_macaulay_20261213/README.md) individually. Its 35,139 cubic generators disappear. Total equations increase from 42,650 to 52,281. [pcc:unverified]

## Uniform lower bound

Take any presentation by equations of degree at most two, retaining three original variables and adding $k$ coordinates. Suppose it describes the 54-dimensional algebra at mask 7671 or 8123 and parameter zero. Eliminate the span of linear heads by a linear change of variables in the homogeneous ring, leaving $r\le 3+k$ variables. Let $q$ be the rank of the quadratic heads in that quotient. We use [degree of regularity in the sense of Definition 1.4](https://opencryptology.org/2021/1611/versions/20240114T061328Z.pdf#page=6), the first degree in which the ideal of the generators' highest parts fills the homogeneous layer. [pcc:unverified]

If this happens by degree three, the quadratic heads multiplied by linear forms must fill the cubic space in the remaining variables. The homogeneous quotient then has dimension $1+r+\binom{r+1}{2}-q$. This bounds the affine dimension from above since further leading relations can only reduce the associated graded dimension. Thus

$$54+q\le\binom{r+2}{2},\qquad \binom{r+2}{3}\le rq.$$

The first inequality forces $r>0$. Combining gives $54\le (r+1)(r+2)/3$, impossible for $r\le11$. Even at eleven there are at most 24 quadratic heads and 264 products for 286 cubic monomials. Hence $k\ge9$ regardless of graph depth. At twelve the inequalities give $31\le q\le37$. On each largest input the witness has $q=37$, with 444 multiples spanning all 364 cubic monomials and 80 independent linear syzygies. [pcc:unverified]

## Discovery and the final correction

The [screen](search.rs) reconstructs the finite sets and starts with the two largest. It retains a maximal set of independent coordinate functions modulo constants, then uses tagged evaluation to recover every independent quadratic head on those variables. It tests degree-two interpolation and full cubic span by sparse-support products in the reduced ring. The first seed passes. Its last six coordinates are

$$A^2+3B,\quad B^2-2uB,\quad C^2+2vB,\quad AB+vr,\quad BC+vr,\quad A(C+u).$$

We then tested subsets of the six corrections by increasing count, breaking ties by increasing bit mask. With all corrections removed, mask 7999 at parameter zero still interpolates through degree two but the cubic rank misses by one. Retaining only the last correction, bit mask 32, succeeds everywhere. The [log](screen.txt) gives the first failing zero-based case index, input mask, parameter, interpolation deficit and cubic deficit for each rejection. This establishes sparsity only within the tested subset family. Both discovery and verification use the same fixed panel. [pcc:unverified]

## Why the equations generate

The [symbolic pass](prepare.sh) uses the pinned #2808 quotient image from identifiers and coefficients. It processes only degrees zero through two, keeping the linear and quadratic dependencies from tagged elimination. No solution list or target profile reaches the constructor. The 91 raw columns through degree two have 82 classes modulo the nine graph heads, independent by their distinct square and pair terms in the first six slots. This counts graph heads only. [pcc:unverified]

The [independent audit](audit.rs) builds both graphs directly from the surviving triples and evaluates every equation. It ranks all 91 unpruned evaluation columns and computes homogeneous Macaulay ranks in all twelve variables using the pinned [full-ring check](../s4_macaulay_20261213/audit.rs). The cubic rank is 364 for all 1,782 systems. At each degree through three, the matrix codimension equals the observed gain and the number of newly added equations equals the rank increment over lower multiples. Thus the generators are minimal for degree-compatible generation on each fixed graph. [pcc:unverified]

Indeed the generated affine ideal lies in the vanishing ideal. The quotient by the highest parts has dimension equal to the sum of those gains, the full survivor count. This bounds the generated affine quotient dimension above, while evaluation onto all survivor functions bounds it below by the same number. Equality proves the ideals agree. The first full Macaulay layer gives the exact regularity. These results do not establish a solving degree for the original generators. [pcc:unverified]

## Matched size and arithmetic

| Presentation | Linear | Quadratic | Cubic | Products | Signed additions | Inversions |
|---|---:|---:|---:|---:|---:|---:|
| #2817 | 8 | 7,503 | 35,139 | 246,797,066 | 245,573,983 | 42,154 |
| Seed | 234 | 52,059 | 0 | 172,801,532 | 172,201,396 | 26,502 |
| Simple | 235 | 52,046 | 0 | 170,580,768 | 169,981,802 | 26,502 |

![Presentation products against algebra dimension](report.svg)

| Including shared setup | Products | Signed additions | Inversions |
|---|---:|---:|---:|
| #2817 | 2,579,954,261 | 2,541,024,339 | 339,976 |
| Seed | 2,505,958,727 | 2,467,651,752 | 324,324 |
| Simple | 2,503,737,963 | 2,465,432,158 | 324,324 |

The simple graph saves 30.9% of presentation products and 2.95% overall against #2817. It saves products on 395 cases and spends more on 496. It beats the seed on 849. Each policy is priced separately with one setup. #2817 includes generation and cubic extraction. The new pass stops after degree two and uses no cubic extraction. Counts include grid reductions, one product and signed addition per nonzero correction entry even with a unit factor, normalization and elimination. Monomials use successive grid steps. The two terms of $A(C+u)$ share the step by $A$. Input coefficient generation, discovery, indexing, copies, modular reductions and verification are excluded. No timing claim follows. [pcc:unverified]

## Replay and proof scope

After the checkpoint gate run `./verify.sh`, optionally passing a new absolute filename for the [complete stream](systems.sha256). The seed and simple rows alternate per input. R terms consist of a coefficient and twelve exponents in the displayed order starting with $u,v,r$. See [protocol](protocol.txt), [input hashes](inputs.sha256), [profiles and costs](results.csv.xz) and [ranks](ranks.csv.xz). Run `python3 report.py` for joins and chart generation, then `rsvg-convert -f pdf -o report.pdf report.svg` for the [PDF](report.pdf). PCC-20261214-2d559f awaits independent verification. [pcc:unverified]

[Nine.lean](Nine.lean) proves the lower bound given the variable, length and cubic product inequalities, and the allowable rank interval and excess at twelve variables. The algebraic bridge, construction and finite calculations remain outside Lean. The [axiom audit](lean-axioms.txt) lists propext, Classical.choice and Quot.sound. No external kernel replay was run. [pcc:unverified]
