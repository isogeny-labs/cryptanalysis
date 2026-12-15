# Minimum triangular graphs for cutoff at most three

On each of the 891 fixed width-11 S₄ algebras over $\mathbb F_{13}$, the dimension and **ten pivot flags** select the minimum number of quadratic coordinates for interpolation through degree two. One depth-two formula per count suffices. The lower bound allows arbitrary nesting. Only 45 inputs require all seven coordinates from the [uniform bound](../s4_nested_20261213/README.md). [pcc:unverified]

![Distribution of minimum counts across the panel](report.svg)

## Selection and proof

Let $H(d)$ be the plain rank through total degree $d$ in elementary symmetric variables $u,v,r$. Use the [#2808 quotient image](../s4_adaptive_20261213/README.md). Its codimension gives the function algebra dimension $n$. Count nonpivots in the first four and first ten columns to read $a=H(1)$ and $b=H(2)$. The highest pivot of a nonzero combination survives, so a prefix intersects the image exactly in the span of the rows pivoting there. Choose the smallest $k$ with

$$B_k=b+ka+\binom{k}{2}\ge n.$$

Indeed, suppose the current ranks through degrees one and two are $L,R$. Adjoin a quadratic function $q$ in the current coordinates, all weighted one. Linear rank increases by at most one. The new quadratic space is the sum of the old quadratic space, $q$ times the old linear space and the span of $q^2$. If $q$ is nonzero the first two spaces share $q$ since constants are included. The last span adds at most one, so the new rank is at most $R+L$. The same inequality holds trivially for zero. Iterating gives $B_k$. Smaller counts are therefore impossible for any triangular graph. [pcc:unverified]

For one auxiliary substitution also forces $H(4)\ge n$ to attain the target. This check never strengthens the count here. The original [protocol](protocol.txt) and [search](search.rs) include it. After observing redundancy, we removed it from the constructor and retained both checks in the audit. Plain rank defects raise the minimum on 50 inputs relative to using $a=4,b=10$. For example, mask 7615 at parameter 2 has $n=12,a=3,b=6$. Its first two bounds are 6 and 9, and the third is 13. [pcc:unverified]

## Witnesses

The table lists every extra coordinate in order. Letters $A,B,C$ refer to the first, second and third entries in the same row when used by later entries. Coefficients are reduced modulo 13. The last row appends a term to the six-coordinate list. [pcc:unverified]

| $k$ | Inputs | Seed | Coordinates |
|---:|---:|---:|---|
| 0 | 4 | 0 | Empty |
| 1 | 40 | 0 | $v^2+6vr+3r^2$ |
| 2 | 118 | 211 | $u^2+8uv+6r^2,\ A^2+10uA+4uv$ |
| 3 | 188 | 64 | $u^2+2vr,\ 3A^2+3uA+6u^2,\ rA+8A^2+uA+5uv$ |
| 4 | 165 | 0 | $u^2,v^2,\ 12A^2+3B^2,\ B^2+2A^2+AB$ |
| 5 | 257 | 50 | $u^2,v^2,\ A^2+2rB+3AB,\ 8B^2+6vB,\ 3AB+12rA$ |
| 6 | 74 | 0 | $u^2,v^2,r^2,\ A^2+3B^2+11AB,\ 3B^2+vC,\ C^2+vC+uA$ |
| 7 | 45 | 0 | First six as above, then $7AB+10AC$ |

The [screen log](screen.txt) records the first dependent row of each rejected seed using zero-based case and row indices. Candidates were selected on this panel. The [constructor](main.rs) uses combined coefficients and receives no survivors, search tables or target profiles. The [audit](audit.rs) re-creates the original unsimplified forms from seeds, reconstructs survivors and recomputes every plain and extended rank by unpruned evaluation. It checks all exclusions, vanishing, leading coverage, standard tails and equality of standard count with $n$. Coverage at the first empty layer bounds the quotient by $n$ and full evaluation gives the opposite inequality. Thus each generated basis describes the entire ideal. Actual attainment closes every gap in the bound on this panel. [pcc:unverified]

## The price of minimizing coordinate count

The resulting cutoffs are two on four inputs and three on 887. Relative to [#2813](../s4_selector_20261213/README.md) all 786 cutoff-four inputs improve, with no regressions. Against [#2814](../s4_nested_20261213/README.md) the [35 listed cases](regressions.csv) rise from two to three. Every one has $a+k<n$, so even an optimal triangular graph of the selected size cannot interpolate through degree one. The individual lower bounds for cutoff two range from two through six auxiliaries. [pcc:unverified]

| Policy | Relations | Raw columns | Modulo graph heads | Products | Signed additions | Inversions |
|---|---:|---:|---:|---:|---:|---:|
| #2813 | 26,442 | 91,604 | 64,404 | 47,679,847 | 47,266,277 | 26,502 |
| #2814 | 75,102 | 246,246 | 180,369 | 426,022,318 | 425,420,757 | 26,502 |
| Minimum | 53,700 | 115,195 | 84,881 | 236,044,208 | 235,514,475 | 26,502 |

Columns include the zero layer. The audit ranks all variable multiples of the homogeneous graph heads. For each $k$ they have rank $k(k+3)$, which also implies independence of the $k$ heads. Subtract $k$ columns through degree two and an additional $k(k+3)$ through degree three. Selection takes ten flag inspections and $b+2k$ integer rank additions per case, 15,772 additions in total, with no field operations. The corresponding totals were 33,365 for #2813 and zero for #2814. [pcc:unverified]

| Including shared setup | Products | Signed additions | Inversions |
|---|---:|---:|---:|
| #2813 | 2,380,837,042 | 2,342,716,633 | 324,324 |
| #2814 | 2,759,179,513 | 2,720,871,113 | 324,324 |
| Minimum | 2,569,201,403 | 2,530,964,831 | 324,324 |

Products fall on 855 inputs and rise on 36 versus #2814. The aggregate saving is 44.6% after setup and 6.9% including it. Relative to #2813 products increase on 887 inputs and tie on four. Counts cover grid reductions, nonzero term accumulation including unit factors for sums, pivot scaling and elimination. They exclude input coefficient generation, discovery, indexing, copies, modular reductions, bookkeeping and verification. These are arithmetic counts and filtered cutoffs for the generated bases. No runtime or solver degree conclusion follows. [pcc:unverified]

## Replay

After the checkpoint gate run `./verify.sh`, optionally passing a new absolute filename to retain [the full stream](bases.sha256). Each R term lists a coefficient and ten exponents in plain then witness order with unused slots zero. Run `python3 report.py` to join [profiles](results.csv.xz), regenerate the chart and export regressions. Run `rsvg-convert -f pdf -o report.pdf report.svg` to recreate the [PDF](report.pdf). See [input pins](inputs.sha256). PCC-20261214-588323 awaits independent verification. [pcc:unverified]

[Cascade.lean](Cascade.lean) verifies the iterated upper bound from the two rank-step inequalities and minimality under those inequalities, the substitution bound, smaller-size exclusions and full rank. The vector-space argument, pivot interpretation and finite data remain outside Lean. The [axiom log](lean-axioms.txt) lists propext and Quot.sound. No external kernel replay was run. [pcc:unverified]
