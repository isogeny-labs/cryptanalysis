# Three quadratic coordinates suffice for cutoff four

For the 891 width-11 inputs over $\mathbb F_{13}$, take the elementary symmetric coordinates $u,v,r$ and add

$$z=v^2+6vr+3r^2,\qquad w=u^2,\qquad y=r^2.$$

**This fixed triple attains the lowest possible cutoff on each input among all three quadratic graph coordinates in the plain variables.** It eliminates the remaining 76 degree-five cases from [#2809](../s4_double_20261213/README.md). Another 50 move from four to three. Four now have cutoff two, 90 have three and 797 have four. These are attainable cutoffs for the generated presentations. Appending the graph equations alone does not establish these degrees. [pcc:unverified]

![Paired cutoff distribution with two and three coordinates](report.svg)

The description also simplifies by a linear change of variables. Put $s=v+3r$ and replace $z$ by $z-7y=s^2$. The graph then adjoins the three squares of $u,s,r$. This invertible filtered substitution preserves the interpolation degrees. The operation counts below use the original coordinates. [pcc:unverified]

## Optimality even when all three forms vary

Let $D$ be the [plain cutoff](../s4_symbolic_20261213/results.csv.xz), one plus the least interpolation degree on the surviving set. Substituting three quadratics in a polynomial through degree $j$ gives plain degree at most $2j$. Thus every such graph has cutoff at least $1+\lfloor D/2\rfloor$. The [panel check](report.py) verifies equality for 880 inputs. [pcc:unverified]

On the other 11 inputs, $D=5$ and the survivor counts are 26, 29 or 30. There are 28 monomials through degree two in six variables. The three graph equations are linearly independent because each contains its own auxiliary variable. Hence rank is at most 25 and cutoff is at least four. The constructed triple attains four on all 11. [pcc:unverified]

Three coordinates are also necessary for a uniform cutoff of at most four in this family. With two coordinates there are 56 columns through degree three. If the homogeneous quadratic parts are independent, the two graph equations are coprime since each is monic linear in a different auxiliary variable. Their six affine multiples apiece are independent because a nonzero common multiple has degree at least four. This leaves at most 44 dimensions. If the quadratic parts are dependent, an affine change eliminates a coordinate and even the raw four-variable count is only 35. Exactly 76 inputs have more than 44 survivors. [pcc:unverified]

## Exhaustive extension search

Keep $z,w$ fixed. Affine parts, multiples of either previous form and scaling by a unit can be absorbed into the new variable. The zero class preserves the old filtration. The remaining forms have coefficients in $r^2,uv,ur,vr$ order with first nonzero coefficient 1. This gives $13^3+13^2+13+1=2380$ classes. [pcc:unverified]

Write $A_j$ for the old filtered space, $H(j)$ for its dimension, and $P(j)$ for the plain rank. Adding $y=q$ gives $\sum_{i=0}^j q^i A_{j-i}$ of rank at most $\min(P(2j),H(j)+H(j-1))$ by the [triangular overlap argument](../s4_double_20261213/README.md#rank-bound-with-two-graph-coordinates). The zero space is used at negative indices. The bound and the old cutoff settle 765 inputs by inclusion. On the 126 remaining inputs the [search](search.rs) projects new columns onto the annihilator of the old columns and checks whether they span all missing dimensions. Row operations on an identity block yield the annihilator basis. The search uses known solutions only for discovery. [pcc:unverified]

All **2,380** nonzero classes bring the 76 hardest cases to four. **578** also reach three on every eligible smaller case. Of these, 1, 13, 145 and 419 have support sizes one through four respectively. The sole normalized singleton winner is $r^2$. The [search table](search.csv.xz) gives counts of misses at targets three and four. In the hex failure mask, bit zero is the first eligible row in the #2809 order and bit one the next. The [protocol](protocol.txt) specifies selection. [pcc:unverified]

## Extra syzygies among graph heads

The two old heads give $R[u]/(u^2)$ where $R=K[v,r]/(v^2+6vr+3r^2)$ and $K=\mathbb F_{13}$. This is a domain before adjoining $u$ because the binary quadratic has nonsquare discriminant 11. Write the new head $B+uL$ in this ring. For $B\ne0$, multiplication takes $(x,y)$ to $(Bx,By+Lx)$ and is injective. Thus 2,366 classes give a regular sequence. Including the three free auxiliary variables the head quotient has Hilbert series $(1+x)^3/(1-x)^3$. Its cumulative count through $d$ is $\sum_{i=0}^3\binom{3}{i}\binom{d-i+3}{3}$, omitting negative degrees. [pcc:unverified]

The other 14 classes have $B=0$ and nonzero linear $L$. The relation $u(uL)=L u^2$ supplies an extra linear syzygy. The plain part of the head quotient is $R\oplus u(R/(L))$. Setting $L=0$ restricts the irreducible binary quadratic to a nonzero multiple of a square in one variable. Thus the series including free variables is $((1+x)/(1-x)+x(1+x))/(1-x)^3$. None of these 14 achieves every target. The actual rank tests apply also in this exceptional case. [pcc:unverified]

## Symbolic verification and costs

The [constructor](main.rs) takes only the grid identifiers, coefficient routines and fixed forms. It builds the [first-parent quotient](../s4_adaptive_20261213/README.md), then both bases by tagged elimination through first zero gain. Multiplication by $y$ uses two grid steps by $r$. The [separate audit](audit.rs) reconstructs the survivor sets and checks every equation, standard tail, leading coverage and degree gain by unpruned survivor-row elimination. Vanishing and the standard count equal to the survivor count certify equality of ideals by interpolation and division. Both graphs project bijectively onto the original solutions. The old profiles, costs and setup must match #2809. [pcc:unverified]

| Presentation | Relations | Raw columns | Head quotient | Products | Signed additions | Inversions |
|---|---:|---:|---:|---:|---:|---:|
| Two coordinates | 27,398 | 118,622 | 78,467 | 43,256,624 | 42,885,031 | 26,502 |
| Three coordinates | 34,924 | 175,042 | 108,583 | 62,041,786 | 61,640,415 | 26,502 |

All 126 improved inputs use fewer columns through the cutoff and **more products**. On the 76 cases going from five to four, raw columns fall from 252 to 210 and quotient columns from 146 to 129. On the 50 moving from four to three the corresponding drops are 126 to 84 and 85 to 63. Both counts rise on the 765 ties. The third coordinate reduces products on only 35 inputs. [pcc:unverified]

Shared setup costs 2,333,157,195 products, 2,295,450,356 signed additions and 297,822 inversions. Charging setup once per strategy gives 2,376,413,819 products for two coordinates and 2,395,198,981 for three. Counts include grid reductions, pivot scaling, graph combinations and elimination. They exclude coefficient generation, search, indexing, copies, modular reductions and audit. No wall-clock speedup follows. [pcc:unverified]

## Replay

After the lab checkpoint gate run `./verify.sh`. Supply a new absolute output path to export the bases. Each summary row precedes its two-coordinate then three-coordinate R lines, with each term listing a coefficient and six exponents in $u,v,r,z,w,y$ order. The old basis uses zero final exponents. The replay checks the [pins](inputs.sha256), [basis digest](bases.sha256), [summary rows](results.csv.xz), search table and [axioms](lean-axioms.txt). Run `python3 report.py` for joins and figure, then `rsvg-convert -f pdf -o report.pdf report.svg` for the [PDF](report.pdf). PCC-20261214-90fb16 awaits independent verification. [pcc:unverified]

The [Lean replay](https://github.com/isogeny-labs/cryptanalysis/actions/runs/49208570087/job/151382647109) checks [TripleGraph.regular and TripleGraph.exceptional](TripleGraph.lean) without axioms. They show trivial kernel under the stated domain and zero laws, and the nonzero annihilator in the exceptional case. The ring identification, Hilbert series, interpolation arguments and finite computations remain outside Lean. No fresh external kernel replay was run. [pcc:unverified]
