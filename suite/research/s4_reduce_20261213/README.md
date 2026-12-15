# Exact normal forms in 364 columns

On all 891 [fixed cases](../s4_symbolic_20261213/cases.csv) the [ordered reducer](main.rs) recovers the same 1,485 normal forms as literal elimination of the [pair presentation](../s4_pair_20261213/README.md). The largest elimination width drops from 1,485 to 364. Products fall by a factor of 3.59. [#2824](../s4_affine_20261213/README.md) still uses fewer products on 877 cases, including its setup. The comparison concerns finite algebras over $\mathbb F_{13}$ and counts arithmetic. It gives no timing or original solving degree estimate. [pcc:unverified]

## Which columns survive

Write $P_d$ for ordinary polynomials in $u,v,r$ through degree $d$. Sort monomials by increasing total degree, then increasing exponent triple. Pivot from the largest index down. Keep the first sorted slot pair for each exponent sum and put all other pairs after those representatives. The 805 consistency rows are exactly the differences between extra pairs and their representatives. Subtracting these differences reduces any vector to the canonical lift of its collected coefficients. Thus collecting gives a quotient isomorphism from the 1,485 columns modulo consistency to $P_{14}$, with 680 columns. All remaining input rows already use chosen pairs. [pcc:unverified]

Let $A$ be the quotient by the grid alone. The [parent grid certificate](../s4_pair_20261213/README.md#affine-rank-and-quadratic-heads) gives a basis $P_{10}$ of size 286 in $A$. Grid rows have full leading layers of sizes 78, 91, 105 and 120. Consequently all grid reductions through degree 14 are unique modulo these rows. At degree 11 only the original 78 rows are needed. A coefficient vector through degree 11 represents zero in $A$ exactly when it lies in their span. [pcc:unverified]

## Three rounds suffice

Write $H_i=Q P_i$ inside $A$ for the image of the quartic times multipliers through degree $i$. The original quartic shifts through degree seven give 120 independent classes since the initial 364-column matrix has 198 pivots including all 78 degree-eleven pivots. The first 84 independent low rows span $H_6$ by degree ordering. The other 36 low rows complete $H_7$. To see this, the quartic has ordinary degree four, so the 84 multiples through multiplier degree six never reach the top layer. Every later inserted low pivot is obtained using rows already present. The high pivots project isomorphically onto the degree-eleven layer, so the low pivots span the entire image in $A$. [pcc:unverified]

Multiply a new low pivot by one coordinate and insert the shifted row into the same echelon matrix. The product fits in $P_{11}$. Reduction modulo previous rows implements reduction in $A$ modulo their image, since the space already contains the grid kernel. We can skip shifting the first 84 pivots since all their products already belong to $H_7$. [pcc:unverified]

For each round process axes in order $u,v,r$. A newly inserted pivot records the axis that produced it. Next round it can only be multiplied by that axis or a later one. For a proof, let $W_{d,j}$ be the span of the 36 seeds times all degree-$d$ monomials in axes up to $j$, in $A$. After axis $j$ in round $d$, the accumulated space equals $H_{6+d}+W_{d,j}$. Indeed, for $d=1$ we multiply all seeds. For the induction step, the preceding round's pivots tagged through $j$ span $W_{d-1,j}$ modulo $H_{5+d}$. Multiplication by axis $j$ carries this error into $H_{6+d}$, already present at the start of round $d$. Adding the products at this axis to the earlier axes accounts for every monomial by its largest factor. This also permits discarding dependent rows. At the end of round $d$ we have $H_{7+d}$, since every multiplier of degree $7+d$ factors into degrees seven and $d$. [pcc:unverified]

Thus three rounds give $H_{10}=QA$. The three omitted multiplier classes in the emitted equations leave this image unchanged by the parent's rank-three kernel correction. This is where the finite input hypothesis enters. The reducer never queries the dimension, kernel correction, grid points or list of zeros. [pcc:unverified]

## From the low basis to every pair

Back substitution expresses the 364 columns in the free columns, all of ordinary degree at most ten. For a higher monomial choose its first nonzero coordinate, remove one copy and use the already computed representative of the parent. Multiply each basis term by the removed coordinate. Its degree is at most eleven, so the 364 forms suffice. This replacement is valid by ideal closure. Induction gives a form for all 680 monomials. Copy representatives to duplicate pairs. By the grid and quartic span arguments the kernel of this map is exactly the original row span. Free columns agree with descending literal elimination because the discarded higher layers have full pivots and the remaining low relation spaces coincide. [pcc:unverified]

The [separate checker](audit.py) multiplies all 1,482 original rows into the returned forms and checks zero. It evaluates the 1,485 pairs on independently reconstructed zeros, checks that the free square evaluation matrix is invertible and checks every returned coefficient vector by evaluation. Literal rank $1485-n$ and identity on the free columns make the kernel comparison exact. Enumeration occurs only in this audit. [pcc:unverified]

## Field costs

| All 891 inputs | Multiplications | Signed additions | Inversions |
|---|---:|---:|---:|
| Literal pairs | 22,208,786,783 | 22,077,263,973 | 531,142 |
| Unrestricted closure until stable | 6,419,258,962 | 6,388,657,115 | 272,661 |
| Ordered three rounds | 6,191,876,910 | 6,161,279,232 | 272,612 |
| #2824 setup and construction | 2,395,137,284 | 2,356,819,541 | 324,324 |
| #2824 cubic elimination | 557,652,636 | 551,741,510 | 71,734 |
| #2824 combined | 2,952,789,920 | 2,908,561,051 | 396,058 |

The [ordered counts](counts.csv.xz) improve product counts on all cases against both literal elimination and [unrestricted closure](closure.csv.xz). The 364-column stage costs 6,081,985,429 products and reconstruction costs another 109,891,481. Against #2824 there are 14 wins and 877 losses by products, with the largest excess of 4,325,683 on (6142,10). Ordered elimination uses fewer inversions in every case. [pcc:unverified]

Both pair methods start with raw coefficients. #2831 reindexes them with zero field operations. Literal insertion uses consistency, grid, then quartic rows. Structured insertion uses low quartic rows first, followed by the original grid rows. Both use the same pivot code and back substitution. The #2824 comparison adds its published per-input setup and construction to the same elimination kernel on all cubic Macaulay multiples, including lower degrees. One pass reaches the measured dimension throughout. It delivers normal forms in its own presentation, a different output size. Only the literal comparison has identical output. [pcc:unverified]

For each nonunit pivot count one inverse and one product per nonzero tail entry. For each cancellation count one product and one signed addition per nonzero pivot tail entry. The leading cancellation is implicit. Back substitution and reconstruction charge a product and signed addition for every nonzero pair of factors, including unit factors and zero destinations. Indexing, copying, fixed signs, raw coefficient generation, verification and discovery are excluded. Counts use separate cold inputs. [pcc:unverified]

## Reproduction and proof scope

After the checkpoint gate run `./replay.sh` with an optional fresh absolute output file. The replay rebuilds both input streams, checks [digests](outputs.sha256), compares literal and both filtered outputs, runs the standalone mode separately and checks all 39,355,470 coefficients. To use the standalone executable run `reduce STREAM FORMS`. The output begins with 1,485 pairs of byte indices. Each case has a byte dimension, that many little-endian 16-bit free column indices and the row-major byte matrix of forms. [pcc:unverified]

[FilteredReduction.lean](FilteredReduction.lean) proves the projection equivalence given duplicate and section relations, the telescoping step under ideal stability and the quotient criterion given evaluation completeness and independence. These are partial formalizations. The grid and quartic instantiations, ordered multiplication induction and finite checks remain outside Lean. See [axioms](lean-axioms.txt) from the pinned Lean invocation in [CI](../../../.github/workflows/s4-reduce.yml). No external kernel replay was performed. [pcc:unverified]

PCC-20261214-60823b awaits independent verification. [pcc:unverified]
