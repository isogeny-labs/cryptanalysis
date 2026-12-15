# A degree-by-degree section for the 57-slot lift

**Every input uses over 100 times fewer products than the dense lift in [#2835](../s4_widepair_20261213/README.md).** The matched comparison with the same sparse emitter applied to the original block gives a factor of 13.71 over the panel. All 182 inputs retain 57 slots, 1,643 quadratic generators, 1,653 columns and degree of regularity two over $\mathbb F_{13}$. [pcc:unverified]

## What changes

Keep the 23 low monomial slots and choose the other 34 as homogeneous polynomials. The [new block](block.txt) contains 96 terms including the constant, down from 295. Its pair expansion separates by total degree. This makes the inverse sparse and reduces the number of contributions to each lifted equation. Coefficients and auxiliary coordinates change. The ordinary quotient, free ordinary monomials and underlying grid and quartic inputs stay fixed. [pcc:unverified]

| Degree | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Slots | 1 | 3 | 6 | 4 | 9 | 4 | 5 | 8 | 17 |

**The high-degree allocation is forced under these restrictions.** Write $a,b,c,d$ for the numbers of homogeneous slots of degrees 8,7,6,5. With the low 23 fixed, their sum is 34. Comparing the available unordered pairs to the ternary monomial counts in degrees 16 down to 13 requires [pcc:unverified]

$$\binom{a+1}{2}\ge153,\quad ab\ge136,\quad ac+\binom{b+1}{2}\ge120,\quad ad+bc\ge105.$$

Enumeration gives only $(17,8,5,4)$. In particular the top two layers must have no pair dependencies. Counting alone cannot establish existence. The [search](discover.py) tries six-term combinations of products of low monomials. Seed 6 gives a full-rank [starting block](seed.txt). The [pruning pass](prune.py) visits high slots backwards and removes a term if all 17 pair ranks and interpolation on the 13 full grids survive. Restriction from the full grid then gives interpolation on all twelve-node grids. No minimum support claim is made. [pcc:unverified]

## Why the equations are equivalent

Index the rows of $A$ by unordered slot pairs and its columns by ordinary monomials through degree 16. A pair of degrees $i,j$ contributes only to degree $i+j$. Hence after grouping indices, $A$ is block diagonal with rectangular blocks. Each has full column rank. The [emitter](main.rs) scans columns of $A^T$ in pair order, finding an invertible row submatrix $L$ of $A$. Its pivot operations combine rows only within one degree, since a pivot column is supported on that degree. The selected pairs include the first 57 affine pairs by independence of the slots. [pcc:unverified]

The section $S$ places $L^{-1}$ in the selected pair columns and zero elsewhere. It satisfies $SA=I$. Every unselected pair minus the lift of its expansion gives one kernel row. The 684 such rows have an identity minor on the unselected columns. Together they therefore span the whole pair kernel. Each auxiliary slot is a sum of products of two earlier slots by construction. Those triangular definitions belong to this kernel, so the kernel rows generate the graph ideal. [pcc:unverified]

Lift each of the 959 retained ordinary rows $r$ by $rS$, then add the first kernel row. Its unselected term guarantees degree exactly two. Substitution recovers $r$ and elimination of the auxiliaries gives precisely the original ideal. The [parent kernel correction](../s4_widepair_20261213/README.md#grid-and-quartic-rank) still applies because these ordinary rows have not changed. With quotient dimension $n$ the affine rank is $684+(969-n)=1653-n$. Interpolation means projection to the homogeneous quadratic part loses exactly $57-n$ dimensions. Thus the quadratic head rank is 1,596. [pcc:unverified]

## Matched arithmetic

| All 182 emissions, excluding fixed setup | Products | Signed additions | Inversions | Nonzero entries |
|---|---:|---:|---:|---:|
| Original dense dot convention | 163,884,375,018 | 164,003,759,010 | 0 | 177,432,240 |
| Original block, sparse | 19,564,041,625 | 19,564,390,701 | 0 | 177,432,240 |
| Homogeneous block, sparse | 1,426,909,300 | 1,427,258,376 | 0 | 70,054,051 |

| Fixed setup | Products | Signed additions | Inversions | Section nonzeros | Kernel nonzeros |
|---|---:|---:|---:|---:|---:|
| Original dense template | 1,320,431,372 | 1,318,147,610 | 871 | 553,340 | 197,676 |
| Original block, sparse | 242,528,029 | 242,118,713 | 871 | 553,340 | 197,676 |
| Homogeneous block, sparse | 1,038,002 | 1,017,048 | 835 | 46,488 | 8,105 |

The [original](orig.log.xz) and [new](new.log.xz) records include each cold emission. Products, additions and output nonzeros decrease in every matched case. Inversions tie at zero during emission. New multiplication counts range from 7,650,078 on (4095,0) to 8,545,280 on (8191,1). Even the smallest matched ratio exceeds 13. Including setup once, the new panel costs 1,427,947,302 products, 1,428,275,424 signed additions and 835 inversions. Rebuilding setup for each input gives 1,615,825,664 products, 1,612,361,112 additions and 151,970 inversions. [pcc:unverified]

The dense conventions come from #2835. Both sparse variants use exactly the same Rust loops. For a plain row, products equal the sum of section row support sizes over its nonzero coefficients. Charge one signed addition for each such product and two additions for the fixed correction. Include units and zero destinations. Setup charges slot convolution, pivot inversion and nonzero normalization and elimination entries. Signs, copies, scans, indexing, raw input generation, output writes, discovery and checking are excluded. These are field counts. The binary matrices still use dense storage, so file sizes are identical. No wall-clock speedup is claimed. [pcc:unverified]

## Reproduction

In this directory after the checkpoint gate, run `./emit.sh 8191 7 /tmp/one-homogeneous` with a fresh output path. A mask selects 12 or 13 of the 13 nodes. The parameter is in 0 through 12. The [single-input adapter](one.rs) builds ordinary grid and quartic rows directly. Construction reads no dimensions, evaluation points or quotient tables. The output directory contains the slot definitions, setup and emission counts, template and matrix. [pcc:unverified]

Read `matrix.bin` as row-major bytes of shape (1643,1653), with residues 0 through 12. Columns are unordered slot pairs in lexicographic order beginning at (0,0). Slot 0 is the constant. The rows are 684 kernel relations, then retained grid and quartic lifts in #2835 order. The template starts with 969 little-endian unsigned 16-bit pair indices followed by the section and kernel as row-major byte arrays with 1,653 columns. [pcc:unverified]

Run `./replay.sh` for the panel. The [external verifier](verify.py) reconstructs the expansions, checks the original template against the parent digests, verifies the inverse and graph kernel, ranks the grid heads and retained quartic evaluations, and checks each emitted coefficient by dense multiplication. It verifies all ordinary and pair forms against evaluation, including basis independence, and recomputes each sparse emission count. [Setup accounting](check_setup.py) uses dense elimination to count supports independently. The full-grid example must also match its panel bytes. See the [digests](outputs.sha256). [pcc:unverified]

To repeat discovery use `exp compute -- python3 -B discover.py /tmp/start.txt` and `exp compute -- python3 -B prune.py /tmp/pruned.txt` with fresh paths. The finite search used evaluation for selection. The certificates do not depend on repeating discovery. [pcc:unverified]

[Homogeneous.lean](Homogeneous.lean) checks the finite allocation enumeration, derives the profile from its inequalities, and proves a layer identity given locality and a quotient implication given coverage and kernel inclusion. The particular polynomial maps, rank calculations and locality proof remain external. See the [axiom report](lean-axioms.txt) and [CI invocation](../../../.github/workflows/s4-homogeneous.yml). No separate kernel replay was run. [pcc:unverified]

PCC-20261214-541a62 awaits independent verification. [pcc:unverified]
