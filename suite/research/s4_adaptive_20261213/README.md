# Reusing reduced parents in the S₄ quotient

**Use the normalized echelon row of the parent obtained by removing the first available variable in u, v, r order.** With the original high-column pivots, this policy cut image setup products by **61.6%** over [#2807](../s4_symbolic_20261213/README.md). It used fewer products than the baseline and each of the three alternatives on every one of the 891 inputs. Both ordered bases stayed identical. The construction takes no solution list, target degree or target rank. [pcc:unverified]

![Field products split by phase and policy](report.svg)

## Matched results

| Policy and data | Grid steps | Elimination | Conversion | Image products | Lower / tie / higher vs original |
|---|---:|---:|---:|---:|---:|
| [Original](../s4_symbolic_20261213/results.csv.xz) | — | — | 0 | 5,006,731,974 | 0 / 891 / 0 |
| [Prune only](raw.csv.xz) | 2,230,376,223 | 2,549,528,705 | 0 | 4,779,904,928 | 751 / 140 / 0 |
| [Last parent](last.csv.xz) | 547,097,548 | 1,642,455,443 | 0 | 2,189,552,991 | 891 / 0 / 0 |
| [First parent](first.csv.xz) | 469,288,182 | 1,451,692,669 | 0 | 1,920,980,851 | 891 / 0 / 0 |
| [Reversed pivots](low.csv.xz) | 2,591,978,326 | 1,883,350,727 | 410,612,739 | 4,885,941,792 | 730 / 0 / 161 |

The baseline visits all 286 multipliers in each case. Pruning alone caches raw products and removes the last available variable to find the parent. Last and First instead cache the row at insertion, normalized after elimination against occupied higher pivots. Reversed pivots use the last parent, reverse all image coordinates during elimination and pay to reinsert the result in the original layout. No pivot row is subsequently modified. [pcc:unverified]

All policies reached degree ten on every input. They tried 248,965 multipliers and skipped 5,861. Pruning alone saved 4.53% of products. Reusing normalized rows with the same last parent more than halved this remaining work. Switching to the first parent saved another 12.27% relative to Last. High pivots remove high-degree terms before the next grid multiplication. Only degree-ten terms can produce degree-eleven grid reductions in one step. Reversing priority can leave those terms present. At mask 6142 with fourth coordinate 1 the reversed policy cost 865,843 extra products including conversion. The first-parent ranking is empirical and specific to the panel and order. [pcc:unverified]

| Policy | Image signed additions | Image inversions | Grid + image + plain products | Grid + image + graph products |
|---|---:|---:|---:|---:|
| Original | 4,984,824,137 | 228,324 | 5,434,413,034 | 5,454,346,476 |
| Prune only | 4,757,997,091 | 228,324 | 5,207,585,988 | 5,227,519,430 |
| Last parent | 2,167,645,092 | 228,324 | 2,617,232,323 | 2,637,168,347 |
| First parent | 1,899,072,600 | 228,324 | 2,348,661,200 | 2,368,602,149 |
| Reversed pivots | 4,863,079,436 | 456,648 | 5,310,491,508 | 5,322,866,642 |

The matched graph total falls by **56.6%**, including grid elimination and graph basis generation. The plain path benefits too and remains cheaper in aggregate. Each total charges the same 412,176,344 products for initial grid elimination. The graph is the fixed $z=v^2+6vr+3r^2$ of #2806. Equivalent echelon spans can have different subtraction costs even when the final relations agree. [pcc:unverified]

## Why pruning and replacement work

Let A be the 286-dimensional split grid algebra of [#2807](../s4_symbolic_20261213/README.md), Q the symmetric quartic and R(m) the normal form in A of mQ. Use increasing degree in the multiplier m and the pinned decreasing lexicographic exponent order inside each degree. The grid gives all plain monomials through degree ten as a basis. The traversal order is preserved by common multiplication. The pivot order for vectors in A can be chosen independently. [pcc:unverified]

**Pruning.** Suppose R(m) is a combination of R(i) for i earlier than m. For any monomial h, multiply the equality in A by h. The resulting combination for R(hm) uses only hi earlier than hm. For any descendant in the traversal all these earlier terms are also in range. Inductively, the computed span of earlier rows equals their true span even when some were skipped. Thus an entire divisibility cone can be skipped. Every immediate divisor of a tested nonconstant multiplier was accepted. [pcc:unverified]

**Using a reduced parent.** For an accepted m the cached echelon row has the form a R(m) + e with a nonzero and e in the true earlier span. This holds initially by normalization. For a child xm, multiplication of the cached row gives a R(xm) + xe where xe belongs to the true earlier span at xm by the same order argument. This candidate and R(xm) enlarge the earlier span identically, since each can be recovered from the other and the earlier span. Echelon subtraction uses only earlier vectors and normalization scales by a unit, preserving the claimed form. Together with pruning this proves the prefix invariant by induction for either choice of parent and pivot order. [pcc:unverified]

**Stopping.** The image through degree d+1 is the sum of the image through d and its products by u, v and r. Equality in two successive degrees therefore persists forever. A zero initial image also remains zero. Otherwise traversal can stop after degree ten because all grid multipliers are then spanned. Neither criterion needs the dimension of the result in advance. [pcc:unverified]

## Checks and accounting

The [constructor](main.rs) builds the pinned original and all four variants from the same coefficients. For each variant a separate modular subtraction loop reduces every pivot row against the original. Inclusion plus equal rank proves equality. Both ordered relation lists and both gain profiles must match byte for byte. The replay also checks the original stream against its [digest](../s4_symbolic_20261213/bases.sha256) and uses the independent [audit executable](../s4_symbolic_20261213/audit.rs) on that same stream after construction to check vanishing, leading coverage, dimensions and profiles. The audit enumerates solutions only for verification. [pcc:unverified]

Products and signed additions include every nonzero pivot term used in grid reduction and elimination, plus products for normalization. Grid steps have equal product and subtraction counts. Normalization charges one inversion per pivot and conversion charges another per pivot for reversed order. Each basis construction adds one inversion per quotient dimension. Selection, indexing, copying, modular reduction, input coefficient generation and audits are excluded. The table prices one policy at a time. The replay runs them all. These counts establish no wall-clock or end-to-end speedup. [pcc:unverified]

After the lab checkpoint gate, run `./verify.sh` to check [pins](inputs.sha256), [protocol](protocol.txt) outputs, basis stream, all policy rows and [axioms](lean-axioms.txt). Run `python3 report.py` for joins, comparisons and the chart, then `rsvg-convert -f pdf -o report.pdf report.svg` for the [PDF](report.pdf). PCC-20261214-09dc5b awaits independent verification. [pcc:unverified]

[Lean replay](https://github.com/isogeny-labs/cryptanalysis/actions/runs/49206948185/job/151377449913) checked [Adaptive.prune, replaceRow and stop](Adaptive.lean) without axioms. The first transports inductively generated linear combinations under an order-preserving shift and compatible linear operator. The second proves equivalent membership given subspace closure, an earlier correction and an invertible scaling identity. The third proves stabilization for a fixed recurrence. The polynomial instantiation, prefix induction, finite rank and operation measurements remain outside Lean. No fresh external kernel replay was run. [pcc:unverified]
