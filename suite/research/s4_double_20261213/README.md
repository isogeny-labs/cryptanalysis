# A second quadratic lowers 339 S₄ cutoffs

**Choose $w=u^2$ for the lower aggregate construction cost of the two tested winners.** Keep $z=v^2+6vr+3r^2$. Either $w=u^2$ or $w=uv$ attains the minimum cutoff on every input among extensions of this fixed graph by one quadratic in $u,v,r$. Each moves 339 cases from 5 to 4 and leaves the other 552 unchanged. No input needs a per-case choice. [pcc:unverified]

![Distribution of cutoffs for one and two graph coordinates](report.svg)

**Every cutoff reduction costs extra products.** On the 339 improved inputs the presentation phase uses 17,763,234 products for $z$ alone, 22,044,353 with $u^2$ and 26,415,230 with $uv$. Raw columns tie at 126 per case because moving from degree five in four variables to degree four in five preserves the binomial count. After removing graph multiples the count drops from 91 to 85. The other 552 cases each gain columns. [pcc:unverified]

| Presentation | Relations | Raw columns | Graph quotient | Products | Signed additions | Inversions |
|---|---:|---:|---:|---:|---:|---:|
| One coordinate | 20,318 | 83,990 | 62,781 | 35,444,954 | 35,037,977 | 26,502 |
| Add uv | 28,376 | 118,622 | 78,467 | 51,165,380 | 50,768,815 | 26,502 |
| Add u² | 27,398 | 118,622 | 78,467 | 43,256,624 | 42,885,031 | 26,502 |

The shared grid and image setup costs 2,333,157,195 products, 2,295,450,356 signed additions and 297,822 inversions. Including setup once per strategy gives **2,368,602,149** products with one coordinate, **2,384,322,575** adding $uv$, and **2,376,413,819** adding $u^2$. The square costs less than the mixed term on 786 inputs and more on 105. It beats one coordinate on 102 inputs, all ties in cutoff. The mixed term beats one coordinate only once. [pcc:unverified]

Counts use the [#2808 conventions](../s4_adaptive_20261213/README.md) and include grid steps, image reduction, pivot scaling, graph combinations and tagged elimination. Inverse lookup counts once per pivot. The one-coordinate costs match that earlier panel. Input coefficient generation, discovery, indexing, copies, modular reductions and audit are excluded. No end-to-end speedup follows. [pcc:unverified]

## Rank bound with two graph coordinates

Work on each of the 891 width-11 inputs from [#2807](../s4_symbolic_20261213/README.md) over $K=\mathbb F_{13}$. Use elementary symmetric coordinates $u,v,r$ and the fixed $z=v^2+6vr+3r^2$. Write $A_j$ for the space of functions on the surviving triples represented through ordinary degree $j$ in $u,v,r,z$, and $H(j)$ for its dimension. Let $P(j)$ be the corresponding plain rank in $u,v,r$. Negative indices give zero. For any additional quadratic $w=q(u,v,r)$, the new space is

$$B_j=\sum_{i=0}^j q^i A_{j-i},\qquad
\dim B_j\le\min\{P(2j), H(j)+H(j-1)\}.$$

The first bound follows by substitution. For the second, map tuples of coefficients $a_i\in A_{j-i}$ to their sum evaluated at $w=q$. The domain already incorporates all prior relations. For each $1\le i\le j-1$ and $c_i\in A_{j-i-1}$, place $c_i$ in slot $i$ and $-qc_i$ in slot $i-1$. The latter fits since $q$ has degree at most two. These tuples map to zero. Their combined map is injective by the highest nonzero slot, even if multiplication by $q$ has a kernel. Thus the kernel has dimension at least $H(j-2)+\cdots+H(0)$. Subtracting gives the asserted bound. [pcc:unverified]

The cutoff is one plus the first degree interpolating every function, using the [filtered triangular basis argument](../s4_graph_20261213/README.md#attaining-the-cutoff). Hence the first degree for which both rank bounds reach the survivor count gives a lower bound after adding one. A graph extension preserves every old function through each degree, so a case where this lower bound equals the old cutoff is already settled. For the remaining cases a rank test in degree three suffices. [pcc:unverified]

## Discovery and construction

Affine parts, multiples of the existing $z$ and nonzero scaling can be absorbed by invertible filtered changes of $w$. Eliminate the coefficient of $v^2$ and normalize the first nonzero remaining coefficient in the order $u^2,r^2,uv,ur,vr$. The zero class leaves the original filtration unchanged. The [search](search.rs) orders the 30,941 projective choices by support then lexicographically. It finished after the five singletons. On the 339 eligible inputs the choices $vr,ur,r^2$ each miss eight, including mask 6655 with fourth coordinate 0. Both $uv$ and $u^2$ miss none. [Search log](search.txt) and [protocol](protocol.txt). [pcc:unverified]

The search uses known survivors. The separate [constructor](main.rs) receives the mask, fourth coordinate and two fixed choices. It builds the grid quotient and the image of multiplication by the resultant with the first-parent method of [#2808](../s4_adaptive_20261213/README.md). The [preparation script](prepare.sh) extracts the pinned routine without its comparison driver. All three bases share the same matrix. A step by $w$ multiplies by $u$ and then by $v$ or $u$ in the grid algebra. Each traversal stops at its own first zero gain with no supplied rank or degree. Projection onto $u,v,r$ is bijective on solutions because both auxiliary values are uniquely specified. [pcc:unverified]

The [independent audit](audit.rs) rebuilds survivors and evaluates every equation, using $(v+3r)^2+7r^2$ for $z$. It checks monic leads, standard tails, coverage and dimension. It also recomputes every degree gain by elimination on survivor rows with all monomials, including skipped multiples. Vanishing gives inclusion in the desired ideal and the standard monomial count bounds quotient dimension by the number of survivors. Interpolation gives the reverse bound, proving equality. [pcc:unverified]

## Counting monomials

For either winner the two graph heads are coprime. The first contains no factor $u$ or $v$ and the second is $uv$ or $u^2$. Their principal ideals intersect in the product ideal. With $C(j)=\binom{j+5}{5}$ for nonnegative $j$ and zero otherwise, the cumulative graph quotient count is

$$C(j)-2C(j-2)+C(j-4).$$

This counts the overlap once. The independent report uses the cumulative coefficients of $(1+x)^2/(1-x)^3$. The one-coordinate comparison uses $(1+x)/(1-x)^3$. These are ambient counts through the cutoff including its zero-gain layer. The builder skips multiples of known leads. [pcc:unverified]

## Replay and scope

After the lab checkpoint gate run `./verify.sh` or supply an absolute path to a new file to export the complete basis stream. The [input pins](inputs.sha256), [stream digest](bases.sha256), [891 summary rows](results.csv.xz), [search log](search.txt) and [Lean axiom log](lean-axioms.txt) are checked. Each CSV record precedes R lines for the one-coordinate, $uv$ and $u^2$ bases in that order. The counts are o_rows, t_rows and s_rows. Each term lists its coefficient then exponents in $u,v,r,z$ and, when present, $w$. Run `python3 report.py` for joins and totals, then `rsvg-convert -f pdf -o report.pdf report.svg` for the [PDF](report.pdf). PCC-20261214-ba4e8f awaits independent verification. [pcc:unverified]

The [Lean run](https://github.com/isogeny-labs/cryptanalysis/actions/runs/49207750445/job/151380010160) checks [DoubleGraph.triangular and DoubleGraph.bound](DoubleGraph.lean). The former proves triviality of a finite sequence with terminal zero and zero triangular differences given zero preservation and subtraction of zero. The latter derives the rank inequality from rank-nullity and the correction count. The coefficient-space instantiation, dimension formulas, symbolic algorithm and finite checks remain outside Lean. The axiom log lists propext and Quot.sound. No fresh external kernel replay was run. [pcc:unverified]
