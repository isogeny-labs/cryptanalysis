# One quadratic attains all 891 S₄ cutoffs

Over $\mathbb F_{13}$ use the same auxiliary coordinate on every input

$$\boxed{z=v^2+6vr+3r^2}.$$

It reaches all [891 single-quadratic optima](../s4_menu_20261213/README.md), including the three cubic obstructions. The optimal cutoffs 2, 3, 4 and 5 occur on 4, 40, 432 and 415 inputs respectively. All six one-term and 180 two-term normalized forms fail somewhere. **Three terms are minimal in the original elementary symmetric coordinates.** Changing coordinates changes this statement. Completing the square gives $(v+3r)^2+7r^2$. [pcc:unverified]

![Costs for the universal form and the previous square choices](report.svg)

## Scope and proof

Keep the split width-11 grids, fourth coordinates, resultant with $a=b=1$ and survivor sets of [#2804](../s4_graph_20261213/README.md). All variables have ordinary degree one. For a survivor set $S$, let $V_i$ be the restrictions of plain polynomials through degree $i$. Graph polynomials through degree $j$ evaluate to

$$W_j(q)=\sum_{k=0}^j q^k V_{j-k}.$$

For each recorded optimum $D$ from #2805 we check $\dim W_{D-1}=|S|$. The separate full profile check confirms the first zero gain at $D$. Thus the same graph coordinate attains every lower bound, by the [triangular basis construction](../s4_graph_20261213/README.md#attaining-the-cutoff). The result concerns attainable regularity of equivalent presentations. Finding their relations still uses known survivors. Merely appending the graph equation does not imply this cutoff. [pcc:unverified]

Replacing $q$ by $a q+\ell$, with nonzero $a$ and affine $\ell$, preserves all these spaces. Both $z\mapsto az+\ell$ and its inverse $z\mapsto a^{-1}(z-\ell)$ preserve degree bounds. Purely affine lifts leave the plain filtration unchanged, which misses the target already at mask 2047 and fourth coordinate 1. Normalize the first nonzero quadratic coefficient to 1 in the order $u^2,v^2,r^2,uv,ur,vr$. There are $\sum_{i=0}^5 13^i=402234$ possibilities. [pcc:unverified]

## Search certificate

[Protocol](protocol.txt) and [input hashes](inputs.sha256) precede the experiment. The [Rust test](main.rs) lists distinct normalized forms by support size then lexicographically. It orders inputs by increasing slack $\sum_{i=1}^{D}i^2-|S|$, then $D$, mask and fourth coordinate. It inserts monomial columns by increasing exponent of $z$, stopping at full rank or exhaustion. Every failed form is independently checked on its first counterexample by survivor-row elimination with a separate quadratic expansion. A second enumeration verifies coverage of every support of size one and two. [pcc:unverified]

The winner was candidate **1,272**. Its predecessors comprised 6 single terms, 180 pairs and 1,085 triples. There were 6,241 candidate-input checks in the primary search, 1,271 independent failure checks and 891 full winner profiles. Just 37 inputs account for all first failures. Mask 2047 with fourth coordinate 0 rejected 752 candidates. The search stopped at success, so uniqueness is open. [pcc:unverified]

The [search log](search.txt.xz) records each MISS with zero-based index, coefficient vector, mask, fourth coordinate, rank through degree $D-1$ and survivor count. WIN lists the winning index, vector and primary check count. REJECT aggregates by input. The [winner table](results.csv.xz) gives the profiles, sizes and field operations through the cutoff. [pcc:unverified]

## Cost of verifying the recorded degrees

| Policy | Matrices | Raw columns | Graph quotient | Products | Signed additions | Inversions |
|---|---:|---:|---:|---:|---:|---:|
| Universal | 891 | 83,990 | 62,781 | 50,916,726 | 38,179,250 | 26,502 |
| Known winner, v² on ties | 891 | 83,990 | 62,781 | 50,790,228 | 38,105,968 | 26,502 |
| Try v² first | 923 | 87,462 | 65,333 | 51,663,517 | 38,657,798 | 27,068 |
| Known winner, r² on ties | 891 | 83,990 | 62,781 | 50,530,982 | 37,857,094 | 26,502 |
| Try r² first | 1,019 | 109,274 | 79,770 | 74,253,246 | 55,667,125 | 31,733 |
| Both squares | 1,782 | 180,489 | 133,086 | 112,418,228 | 83,830,003 | 53,004 |

Cache one graph value per survivor. The universal expansion costs five products and three signed additions including accumulation from zero. Each square costs one of each. In the old square evaluator each power of $z$ consumed an extra multiplication per exponent. The sum of those exponents through degree $d$ equals $\binom{d+4}{5}$ by symmetry or counting powers above each threshold. Thus [report.py](report.py) subtracts that many products per survivor from #2805 and charges the cache once. Elimination uses identical columns and pivot order for each square before and after this adjustment. The universal check counts products in the evaluation loop and verifies the sum independently. [pcc:unverified]

Trying v² first includes 32 rejected matrices. The universal form saves 746,791 products in that comparison and costs 126,498 more products than keeping only the winners with v² on ties. Raw columns include the zero-gain layer. Quotient counts remove only graph multiples and are reported for comparison. Elimination uses raw columns. All policies assume the recorded degrees and known survivors. Costs exclude discovery, search, certificate checks, memory operations and modular reductions. No end-to-end speedup follows. [pcc:unverified]

## Replay and limits

After the lab checkpoint gate run `./verify.sh` to check the pinned inputs, search log, winner table and [axiom log](lean-axioms.txt). Run `python3 report.py` and `rsvg-convert -f pdf -o report.pdf report.svg` for the totals, chart and [PDF](report.pdf). PCC-20261214-951b46 awaits independent verification. [pcc:unverified]

[Lean replay](https://github.com/isogeny-labs/cryptanalysis/actions/runs/49205475547/job/151372658740) checked [Universal.threshold, inverse and classes](Universal.lean) without axioms. They prove threshold equality given both filtered implications and threshold characterizations, the inverse identity given cancellation laws, and the arithmetic class total. The polynomial substitutions, enumeration bijection, finite matrix computations and prior interpolation bridge remain outside Lean. No fresh external kernel replay was run. [pcc:unverified]
