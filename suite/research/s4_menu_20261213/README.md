# Two squares attain the single-quadratic optimum for S₄

Choose **one** of $z=v^2$ and $z=r^2$ on each of the 891 inputs from [#2804](../s4_graph_20261213/README.md). The first attains the optimum on 859 inputs. The second covers the remaining 32. Both work on 731. This is the only covering pair among the nine previous choices. A single quadratic outside that list might still suffice. [pcc:unverified]

![Cutoff distribution split by optimal choices](report.svg)

## Why the last three cases must stop at five

Take masks **6142, 7934, 8174** at $t=10$. Each has 30 survivors over $\mathbb F_{13}$. In the plain coordinates $u,v,r$ their evaluation matrices through degree three have rank 19 with 20 columns. For each mask the [certificate](cubics.txt) gives a nonzero vanishing cubic $H$ in this order [pcc:unverified]

$$1,r,v,u,r^2,vr,v^2,ur,uv,u^2,r^3,vr^2,v^2r,v^3,ur^2,uvr,uv^2,u^2r,u^2v,u^3.$$

For **every** polynomial $q(u,v,r)$ of degree at most two, let $G=z-q$. The 35 columns through degree three have at least six independent relations

$$G,\ uG,\ vG,\ rG,\ zG,\ H.$$

Indeed write a dependence as $(a+bz)G+cH=0$ for affine $a$ in the plain variables and scalars $b,c$. Reading the coefficients of $z^2$ and $z$ forces $b=0$ and then $a=0$. Now $cH=0$ forces $c=0$. Thus rank is at most 29. Full interpolation requires degree at least four. Both squares give gains **1, 4, 9, 15, 1, 0**, attaining the cutoff 5 on all three masks. This argument covers the entire family without a projective search. [pcc:unverified]

More generally every independent plain relation through degree $j$ costs an additional dimension beyond the graph multiples. The two spaces intersect trivially by substitution of $q$ for $z$. For a nonzero quadratic part, writing $h_j$ for the plain rank gives the upper bound [pcc:unverified]

$$\operatorname{rank} W_j \le \sum_{i=1}^{j+1} i^2 - \left(\binom{j+3}{3}-h_j\right).$$

## Panel certificate

Use the same split grid with $a=b=1$ and elementary symmetric coordinates as in #2804. For plain cutoff $D$ and $n$ survivors, the earlier substitution and dimension arguments give the lower bound

$$1+\max\left(\lfloor D/2\rfloor,\min\{j:\sum_{i=1}^{j+1}i^2\ge n\}\right).$$

Raise 4 to 5 on the three certified masks. On every input at least one square meets the resulting bound. By the [triangular construction](../s4_graph_20261213/README.md#attaining-the-cutoff) this first zero gain is attainable by a generating set for the graph ideal. The optimum concerns known survivor sets and equivalent presentations. Simply adjoining $G$ to the original equations gives no such guarantee. [pcc:unverified]

The [Rust test](main.rs) reconstructs the survivors from the resultant. It evaluates substituted powers directly and pivots on survivor rows in increasing column degree, reversing the matrix orientation used in #2804. Every prefix rank equals its pivot count. Both complete profiles match on all 891 inputs. Back substitution gives each cubic, checked again by a separate explicit monomial list. A scan of all nine singletons and 36 pairs against the pinned table gives just the pair of forms 2 and 3. Selection used that table after the previous experiment. [pcc:unverified]

## Cost of checking ranks

| Evaluations retained | Raw columns | After graph quotient | Products | Subtractions | Inversions |
|---|---:|---:|---:|---:|---:|
| v² alone | 85,607 | 63,848 | 53,847,067 | 38,334,201 | 26,502 |
| r² alone | 94,882 | 69,238 | 64,436,076 | 45,442,798 | 26,502 |
| Winner preferring v² on ties | 83,990 | 62,781 | 53,377,148 | 38,079,466 | 26,502 |
| Winner preferring r² on ties | 83,990 | 62,781 | 53,117,902 | 37,830,592 | 26,502 |
| Both | 180,489 | 133,086 | 118,283,143 | 83,776,999 | 53,004 |

The winner rows assume the selection is given. Replaying the rejected v² checks as well adds 938,229 products for 32 inputs. Trying r² first adds 24,967,709 for 128 rejected checks. These totals use the recorded cutoff for each matrix, including the zero-gain layer. The quotient column is a dimension comparison. Elimination uses the raw matrix. [pcc:unverified]

For each survivor, direct evaluation of degree $k$ costs $5k\binom{k+3}{3}/4$ products across its monomials by symmetry of the four exponents and double weight of $z$. The test checks this against exponent sums. A pivot with suffix width $w$ and $m$ nonzero entries below it costs one inversion by lookup, $(1+m)w$ products and $mw$ subtractions. Independent suffix totals check loop counters. Costs exclude obtaining survivors and cutoffs, cubic extraction, menu search, indexing and modular reduction. They measure verification only. [pcc:unverified]

## Evidence and limits

After the lab checkpoint gate run `./verify.sh` to reproduce the [1,782 rows](results.csv.xz), cubics and [axiom log](lean-axioms.txt) from the [pins](inputs.sha256). Run `python3 report.py` for joins, totals and chart, then `rsvg-convert -f pdf -o report.pdf report.svg` for the [PDF](report.pdf). See the [protocol](protocol.txt). PCC-20261214-425428 awaits independent verification. [pcc:unverified]

[Lean replay](https://github.com/isogeny-labs/cryptanalysis/actions/runs/49204718981/job/151370191592) checked [Menu.independent and Menu.defect](Menu.lean). The first derives trivial dependence given the three coefficient equations, zero laws, nonzero cubic and no zero divisors. The second derives rank below 30 given rank-nullity and six kernel dimensions. The coefficient expansion, polynomial ring instantiation, dimension bridge, interpolation theorem and finite computations remain outside Lean. The axiom audit lists propext and Quot.sound. No fresh external kernel replay was run. [pcc:unverified]
