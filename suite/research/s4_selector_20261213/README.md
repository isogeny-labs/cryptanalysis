# Choosing the smallest quadratic graph from the pivots

On the 891 fixed width-11 S₄ inputs over $\mathbb F_{13}$, the pivot pattern alone selects the **minimum number of quadratic coordinates** needed to attain the [#2811 cutoff](../s4_fourth_20261213/README.md). The constructor builds just one presentation. Keep the first $k$ entries of

$$ (v^2+6vr+3r^2,\ u^2,\ r^2,\ uv). $$

Here $u,v,r$ are the elementary symmetric coordinates. Each coordinate has weight one. The minimum ranges over arbitrary polynomials of degree at most two in the original three variables. The rule was developed on this panel. Its success on new inputs is open. [pcc:unverified]

| $k$ | Cutoff 2 | Cutoff 3 | Cutoff 4 | Inputs |
|---:|---:|---:|---:|---:|
| 0 | 4 | 0 | 0 | 4 |
| 1 | 0 | 40 | 371 | 411 |
| 2 | 0 | 0 | 339 | 339 |
| 3 | 0 | 50 | 76 | 126 |
| 4 | 0 | 11 | 0 | 11 |

![Minimum number of extra coordinates by cutoff](report.svg)

## How to select before constructing relations

Use the [#2808 first-parent image](../s4_adaptive_20261213/README.md) of multiplication by the quartic $Q$ on the split grid algebra $A$. The 286 columns are the plain monomials through degree ten in increasing degree order. The quotient $A/QA$ is the function algebra on the surviving triples since multiplication acts componentwise. Write $n$ for its dimension. [pcc:unverified]

For any column prefix, the intersection of its span with $QA$ has as basis exactly the echelon rows with highest pivot in the prefix. Indeed, the largest pivot in any nonzero combination survives. Thus counting nonpivots through degree $i$ gives the plain rank $H(i)$, with $H(i)=0$ for negative $i$. The first degree $D$ with zero gain is one above the least degree giving full rank. Once a layer adds nothing, multiplication by each generator preserves the preceding space. The cutoff here is this first zero gain for the degree-compatible bases, without a claim about solver degree on other generators. [pcc:unverified]

Substitution into degree $j$ costs at most $2j$ plain degrees. Target the smallest possible interpolation degree $j=\lfloor D/2\rfloor$, hence cutoff $j+1$. Choose the first $k$ such that

$$B_k(j)=\sum_{i=0}^k\binom{k}{i}H(j-i)\ \ge n.$$

To see why this excludes every smaller graph, let $V_d$ be the space through degree $d$ before adding one coordinate $q$, with $V_d=0$ for negative degrees. The new degree-$d$ space is the image of

$$\bigoplus_{i=0}^d V_{d-i}\longrightarrow A/QA,\qquad (a_i)\mapsto\sum_i q^i a_i.$$

For each $1\le i<d$, insert $c_i\in V_{d-i-1}$ in slot $i$ and $-qc_i$ in slot $i-1$. These kernel vectors are well defined since $q$ has degree at most two in the old coordinates. Together these maps are injective by examining the highest occupied slot. Subtracting their dimensions leaves at most $\dim V_d+\dim V_{d-1}$. Iteration gives $B_k$ by Pascal's identity. The actual selected prefix attains full rank in every [audited case](results.csv.xz), providing the other half of minimality. This last step needs verification because the inequality alone is only necessary. [pcc:unverified]

For example, mask 2047 at parameter 0 has $n=30$ and $H(3)+H(2)=20+10$. One coordinate works. At parameter 10 on masks 6142, 7934 and 8174, the cubic layer loses one dimension. The bound falls to $19+10=29$ for the same $n=30$. Two coordinates give gains 1, 5, 13, 11, 0 in each case. [pcc:unverified]

## Matched arithmetic

| Policy | Relations | Raw columns | Modulo graph heads | Products | Signed additions | Inversions |
|---|---:|---:|---:|---:|---:|---:|
| Plain | 13,571 | 72,584 | 72,584 | 15,504,005 | 15,132,977 | 26,502 |
| Selected | 26,442 | 91,604 | 64,404 | 47,679,847 | 47,266,277 | 26,502 |
| Always four | 43,375 | 271,644 | 170,348 | 66,574,922 | 66,223,506 | 26,502 |

Columns include the first zero layer. Head counts use the [graph Hilbert series](../s4_fourth_20261213/README.md). Selection scans 286 slots per input and uses $n+(k+1)j$ integer additions for the histogram, cumulative ranks and bound updates, totaling 33,365. It uses no field operations. The table covers presentation construction after the shared image. Coefficient generation, indexing, loop bookkeeping, copies, modular reductions and verification are excluded. [pcc:unverified]

| Including shared setup | Products | Signed additions | Inversions |
|---|---:|---:|---:|
| Plain | 2,348,661,200 | 2,310,583,333 | 324,324 |
| Selected | 2,380,837,042 | 2,342,716,633 | 324,324 |
| Always four | 2,399,732,117 | 2,361,673,862 | 324,324 |

Against four, selection saves products on 880 inputs and ties on 11. Against plain, it spends more on 887 and ties on four. The shared setup reduces the aggregate product saving against four from 28.4% to 0.79%. No timing inference follows. [pcc:unverified]

## Replay and proof scope

After the checkpoint gate run `./verify.sh`, optionally passing a new absolute output path for the relation stream. Each R term contains a coefficient followed by seven exponents in plain then prefix order. Unused exponents are zero. The [constructor](main.rs) receives only the identifiers and coefficient routines. The separate [audit](audit.rs) reconstructs survivors, computes both ranks on unpruned evaluation matrices, checks the binomial bounds, evaluates every relation and verifies leading coverage and standard tails. Coverage of the zero layer bounds the quotient dimension by $n$, and vanishing gives a surjection onto all $n$ functions. This certifies the ideal. [pcc:unverified]

Run `python3 report.py` to check previous profile and cost joins and regenerate the chart. Run `rsvg-convert -f pdf -o report.pdf report.svg` for the [PDF](report.pdf). See the [protocol](protocol.txt) and [stream digest](bases.sha256). PCC-20261214-388330 awaits independent verification. [pcc:unverified]

[Selector.lean](Selector.lean) checks the rank recurrence implication, minimality given the exclusions, and prefix dimension arithmetic. The pivot argument, kernel construction and finite computations remain outside Lean. The [axiom log](lean-axioms.txt) lists propext and Quot.sound. No external kernel replay was run. [pcc:unverified]
