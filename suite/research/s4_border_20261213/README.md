# Quartic division and ordered border shifts

**The uncached reducer beats the aggregate #2824 multiplication count by 4.55%.** It also uses 4.12% fewer signed additions and 31.10% fewer inversions. The benefit varies by input. Product counts improve in 357 cases and regress in 534. With scaled-row reuse, products improve on all 891 cases and additions still regress on 534. These are field-operation counts for the [fixed finite panel](../s4_symbolic_20261213/cases.csv) over $\mathbb F_{13}$. No timing or memory-use improvement is inferred. [pcc:unverified]

| Schedule | Products | Signed additions | Inversions |
|---|---:|---:|---:|
| [#2824](../s4_affine_20261213/README.md) with setup and cubic elimination | 2,952,789,920 | 2,908,561,051 | 396,058 |
| [#2832](../s4_reduce_20261213/README.md) ordered closure | 6,191,876,910 | 6,161,279,232 | 272,612 |
| Labelled shifts, lazy division, short substitution | 3,362,043,081 | 3,325,870,025 | 272,899 |
| Labelled shifts, early division, full substitution | 3,376,595,779 | 3,346,892,358 | 272,899 |
| Early division and short substitution, uncached | 2,818,496,280 | 2,788,792,859 | 272,899 |
| Early division and short substitution, cached | 192,699,936 | 2,788,792,859 | 272,899 |

All four new schedules reproduce the same 1,485 pair forms as #2832 per input. The #2824 baseline is the [parent's measured cubic comparison](../s4_reduce_20261213/counts.csv.xz) and returns a different-sized representation. Only the uncached rows above use its per-update arithmetic convention. The cached row counts the products actually materialized by the [new implementation](main.rs). #2824 was not retrofitted with this cache. [pcc:unverified]

The [counts](counts.csv.xz) show that both early division and short substitution save products on every input relative to their respective controls. The worst uncached excess over #2824 occurs on (6142,10) with 660,720 extra products and 673,506 extra additions. Inversions improve against #2824 throughout. Relative to #2832 inversions improve on 540 inputs, tie on 55 and regress on 296. [pcc:unverified]

There are 45, 55 and 54–66 attempted shifts in the three rounds. This gives 145,217 visits across the panel. The first round alone drops from 108 to 45 visits per input. The code consumes the [pair stream](../s4_pair_20261213/README.md) and the case identifiers. The free basis and stopping index are derived during elimination without input dimensions or point data. [pcc:unverified]

[Setup](setup.csv.xz) includes the initial 84 quartic rows, 78 grid rows and 36 degree-seven seeds. These costs are included above. The cached schedule spends 119,501,995 products during setup. Its uncached counterpart spends 1,050,692,996 products. Both use 1,030,895,228 signed additions and 161,723 inversions in setup. Lazy division spends 1,183,821,065 products, 1,159,225,184 additions and 161,723 inversions in setup. Conversion of the raw coefficients to the pair stream uses no field operations. [pcc:unverified]

## Why the smaller set of shifts works

Use the [parent's](../s4_reduce_20261213/README.md) ordinary degree order with ascending exponent triples inside each layer. In the grid quotient $A$, let $H_d$ be the image of the quartic $Q$ times all multipliers of degree at most $d$. The low degree representatives through degree ten are unique modulo the grid. Its 78 rows at degree eleven eliminate the whole top layer. [pcc:unverified]

First insert the 84 multiples of $Q$ through multiplier degree six. Each leading exponent is the leading exponent of $Q$ plus the multiplier exponent. These pivots are distinct and already ordered. Before inserting a grid row, iterate through these pivots in descending order and clear every divisible column. A pivot changes only smaller columns, so one pass is sufficient. This is division through degree ten. Degree-eleven heads stay intact. Every subtraction uses an existing relation and preserves row span. Apply the same division to subsequent rows. The control called lazy defers division to ordinary echelon insertion. [pcc:unverified]

After grid insertion, take the 36 multipliers of degree seven in ascending lexicographic order. Their low pivots are independent modulo $H_6$ on this panel, checked at insertion. Tag each by its first nonzero coordinate, numbering $u,v,r$ as 0,1,2. Tags appear in descending order. For each of the next three rounds, process axes 2,1,0. Multiply a preceding pivot by axis $j$ only when its tag is at least $j$. Give a new independent pivot tag $j$. [pcc:unverified]

For the invariant, let $B_{d,j}$ denote the span in $A$ of the degree-$d$ multiples using only coordinates numbered at least $j$. After processing tag $j$ the current space equals $H_{d-1}+B_{d,j}$. For $d=7$ this follows from the seed order and triangular insertion. For $d>7$, write $x_j$ for the current coordinate. Splitting by the least occupied coordinate gives

$$B_{d,j}= B_{d,j+1}+x_j B_{d-1,j},\qquad B_{d,3}=0.$$

The previous pivots tagged at least $j$ span $B_{d-1,j}$ modulo $H_{d-2}$. Multiplying the error by $x_j$ puts it in $H_{d-1}$, already present. This proves the invariant in both directions. Each product fits in ordinary degree eleven. Dependent rows need no descendants. In degree eight at most 45 shifts are visited, in degree nine at most 55, and in degree ten at most 66. These are the monomial counts because appending the least coordinate gives a unique path. [pcc:unverified]

The last space is $H_{10}=QA$. The omitted three multiplier classes in the input leave the same image by [the parent kernel certificate](../s4_pair_20261213/README.md). Together with the full grid layers and the duplicate-pair identities this proves agreement with the full row quotient on this panel. [pcc:unverified]

## Stopping back substitution

Let $F$ be the free monomials, computed by elimination. Back substitute only up to the greatest column of the products $x_j f$ for $f$ in $F$. This includes all free columns, since multiplying increases degree. For any later monomial remove one coordinate, use the earlier representative of its parent, then apply the already known products of the free monomials with that coordinate. Ideal closure makes the result a representative. Independence of $F$ makes it unique. The [test](test_border.py) compares the full-substitution control with the [first run](full.csv.xz). The program compares all resulting forms and the free basis before expanding to the 1,485 pair columns. [pcc:unverified]

## Counting scaled rows

For a nonzero multiplier $c$ in $\mathbb F_{13}$ store the tail scaled by $\min(c,13-c)$ on first use, unless the factor is one. A later cancellation can use either sign. This needs at most five additional scaled copies per pivot or per normal form used as a source. Products to create each copy are counted, including unit entries. Cached updates still pay one signed addition per nonzero source entry. The uncached implementation charges every such update one multiplication and one addition, including unit factors, exactly as in #2832. Both charge an inversion and all tail products on nonunit normalization. Copying, sign selection, indexing, raw coefficient generation, verification and discovery are excluded. No scaled rows are shared across inputs. [pcc:unverified]

## Verification and limits

After the checkpoint gate, run `./replay.sh` with an optional fresh absolute output path. It rebuilds and checks the #2831 input digest and uses the pinned #2832 reader. The standalone Rust invocation is `reduce STREAM FORMS`. Only the optional third argument `compare` runs the controls. Byte comparison checks the standalone run against the comparison run, and the [output digest](outputs.sha256) matches #2832 across all 39,355,470 coefficients, indices and dimensions. [pcc:unverified]

The [external auditor](../s4_reduce_20261213/audit.py) reconstructs the evaluation set separately, checks basis independence, evaluates all forms and verifies that every original row maps to zero. The first implementation left cancelled quartic heads in the working array during the second pass. The lazy control disagreed on (2047,0). Explicit clearing fixed it. The Rust tests check this cancellation and all signed factors. [pcc:unverified]

[OrderedBorder.lean](OrderedBorder.lean) proves the prefix shift implication assuming a decomposition and linearity, the least-coordinate factor split and the signed range and reconstruction. The full induction on quotient spaces, substitution algorithm and numerical checks remain outside Lean. The [axiom report](lean-axioms.txt) is checked by [CI](../../../.github/workflows/s4-border.yml). No external kernel replay was performed. [pcc:unverified]

PCC-20261214-2b2f96 awaits independent verification. [pcc:unverified]
