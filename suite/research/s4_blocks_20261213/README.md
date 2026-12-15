# Regularity three directly from the grid and quartic

**One fixed block of 42 auxiliary monomials works on all 891 inputs.** From the 78 plain grid polynomials and symmetric quartic, the [constructor](main.rs) copies coefficients into 810 quadratic equations. Their highest parts generate every cubic. One degree-three affine Macaulay matrix spans the full ideal slice. Construction has no access to the survivors, quartic image, quotient basis, dimension or case-dependent witness table. [pcc:unverified]

The price is substantial. The literal matrix has **37,260 rows and 17,296 columns per input**. Compared with [#2824](../s4_affine_20261213/README.md), the total number of dense positions grows about 13,960-fold. This is an input representation result. It gives no runtime improvement or solving-degree claim for the unlifted equations. [pcc:unverified]

## Recipe

Use the [same panel](../s4_symbolic_20261213/cases.csv) of width-11 grids over $\mathbb F_{13}$ with the symmetric quartic of [#2807](../s4_symbolic_20261213/README.md). The [46 entries](block.txt) of $B$ are exponent triples in $u,v,r$ in slot order. Slot zero is the constant 1. Slots 1, 2, 3 stand for $r,v,u$. The other slots are variables. Use a pair of slots to represent a plain monomial by adding their exponents. Choose the lexicographically first nondecreasing index pair for each sum. [pcc:unverified]

| Equations | Count | Construction |
|---|---:|---|
| Consistency | 626 | Equate each other pair product with the chosen product for its sum |
| Original grid | 78 | Lift each polynomial term by the chosen pair |
| Shifted grid | 91 | Lift $uG$ for each grid row, $vG$ for the 12 rows with second index 11, and $rG$ for the unmodified product |
| Shifted quartic | 15 | Lift $x^a Q$ for the slots 0, 1, 2, 5, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17 |

These equations use ordinary total degree with weight one per variable. All plain exponents through degree 12 have a pair, so there are $\binom{47}{2}-\binom{15}{3}=626$ consistency equations. Each auxiliary has a defining product of two earlier slots among them. Successive substitution therefore identifies the consistency quotient with the plain polynomial ring. The remaining equations include the original generators under substitution, and all additional rows are multiples. This proves ideal equality. [pcc:unverified]

The selected grid shifts span every degree-12 top form. The original degree-11 heads have rank 78 by [independent elimination](audit.rs). Multiplication by $u$ covers all degree-12 monomials divisible by $u$. At $u=0$ the unmodified head is $F=\prod_i(vx_i-r)$, where the $x_i$ are the eleven distinct nodes. The single derivative replacements give $vF/(vx_i-r)$. Together with $F$ these form a binary basis in degree 11 by evaluation at $(1,x_i)$ followed by independence of $F$. Multiplication by $v$ covers all remaining terms except the pure $r$ power, supplied by $rF$. The audit also checks rank 91 directly. The [quartic shift search](cover.py) branches on a still uncovered exponent, discards implied requirements and prunes by a disjoint-family lower bound. It proves 15 is minimal for this particular translate cover of degree ten. [pcc:unverified]

## One-matrix certificate

Write $P_j$ for the plain polynomials through degree $j$. With padding by the constant, the lifted columns through degree three are the unordered triples of slots. The map sending each triple to its plain monomial has the following three successive rank contributions to the affine row span. [pcc:unverified]

1. **Consistency contributes 15,966.** Connect triples by replacing two slots using one consistency row. Each edge is an allowed row or its product with a slot. The [independent component check](test_blocks.py) unions these actual column pairs. Exactly one component occurs for each of the 1,330 plain exponents through degree 18. Differences along paths therefore span the kernel, of dimension $17,296-1,330$. Every exponent through degree 12 already has a two-slot representative. [pcc:unverified]
2. **Grid rows add 1,044.** For each plain monomial of degree 11 through 18 choose an available axis factor leaving degree 11 or 12. The needed factor degrees are 0, 1, 2, 4, 5 and 6. For degrees 15 and 16 some exponent is at least four, for 17 at least five and for 18 at least six. Multiplying a lifted grid row by this one slot is permitted. By the head ranks, elimination from the highest plain degree down reduces to $P_{10}$ of dimension 286. There are 286 distinct multisets of three grid nodes, and their coefficient triples are distinct. Evaluation onto their functions is surjective by polynomial interpolation. Thus grid reduction gives exactly this dimension. [pcc:unverified]
3. **Quartic rows add $286-n$.** The 15 selected translates of $B$ cover every plain exponent through degree ten. Each corresponding multiple of $Q$ is therefore in the projected row space. In the grid function algebra, multiplication by $Q$ has rank $286-n$, where $n$ is the number of zero entries. Evaluation on the surviving points bounds the final rank from above by $17,296-n$. The sum of the three contributions reaches it. Only the audit computes $n$. [pcc:unverified]

The post-grid representatives in $P_{10}$ have pair lifts, so every cubic reduces through degree two in this same matrix. Projecting to top degree proves full homogeneous cubic span. Every supplied equation is quadratic, and 810 heads cannot span all 1,035 quadratics in 45 variables. The degree of regularity is exactly three. The rank calculation avoids materializing the dense matrix. [pcc:unverified]

## What the block minimum covers

Pad each triple to weight six with a fourth exponent. We require every padded weight-12 exponent to be a pair sum and every fiber of triples of weight-six slots to be connected by pair replacements. Triple coverage follows from pair coverage and the four pure powers, since some component of a weight-18 exponent is at least six. These symmetric conditions define the scope of the 46-entry minimum. Other representations may use fewer variables. [pcc:unverified]

All four vertices and every offset one along an edge are forced by pair coverage. Offset two is forced as well. If absent, offset three must be present to cover a pair sum at three. The triple of three offset-one entries is then isolated from the triple with offsets zero, zero and three. The same reasoning applies from the other end. Thus 28 slots are forced. [pcc:unverified]

On each triangular face this leaves three optional edge midpoints and ten interior points. A representation of a face exponent stays in the face. [Enumeration](search.rs) of all 8,192 patterns admits 3,697. For zero, one, two and three midpoints the minimum interior counts are 4, 4, 2 and 0. Taking divisor closures of all admissible top faces gives a minimum size of 64, attained by the block of monomials using at most two plain variables. Its pair coverage follows by downward closure of the top face sums. Its triple connectivity is checked directly. The [32 deletion orders](search.csv.xz) reach 47 without divisor closure. [pcc:unverified]

The [SAT search](explore.py) then finds 46. For the exclusion, [bound.py](bound.py) constructs necessary constraints for at most 45. Pair variables are conjunctions of slot choices. The formula includes pair coverage, the forced slots, face bounds and a sequential count bound. Relabeling the four coordinates permits the lexicographically first edge-midpoint pattern in each orbit. For each recorded disconnected example, choose a component of the graph on feasible factors of one triple sum. Two factors are adjacent if they can occur in one triple. Triple connectivity implies factor connectivity because a pair replacement preserves the third factor. If a vertex inside and another outside the component are both chosen, there must be a crossing triple. The other two factors of some vertex inside must therefore form a selected pair reaching outside. The clause allows even an unselected inside vertex as a source, which only weakens the requirement. Feasibility of each selected endpoint follows from full pair coverage. These cuts remain necessary for any candidate. [pcc:unverified]

The [fresh exclusion](proof.sh) uses the 21 size-45 candidates from [the search log](sat.txt). CaDiCaL 2.1.3 returned UNSAT for the 15,750-clause instance. DRAT-trim verified the proof and exported a positive-hint LRAT trace. The [second checker](lrat.py) verified 465,953 propagation steps through empty clause 71,375. [Digests](proof.sha256) pin all three regenerated files. This establishes the class minimum subject to the combinatorial encoding and finite checks. [pcc:unverified]

## Matched costs

| Across 891 inputs | #2824 direct | Input blocks |
|---|---:|---:|
| Equations | 16,768 | 721,710 |
| Post-input construction products | 2,395,137,284 | 0 |
| First-pass matrix rows | 167,138 | 33,198,660 |
| Summed matrix columns | 180,176 | 15,410,736 |
| Dense positions | 41,131,752 | 574,204,023,360 |

Both start after grid and quartic coefficient generation. The new lift reindexes terms, copies coefficients and emits fixed signs. It performs no field multiplication, addition or inversion at that boundary. The table excludes input generation, indexing, copying, serialization, discovery, verification and subsequent matrix elimination. Counting repeated use across inputs, construction writes 41,712,063 nonzero terms, down from 75,712,660 with all grid shifts and the greedy 16-shift cover. The [per-case table](results.csv.xz) joins the [parent rows](../s4_affine_20261213/direct.csv.xz) and [matrix records](../s4_affine_20261213/ranks.csv.xz) by identifier and confirms the same quotient dimensions. [pcc:unverified]

## Replay

After the checkpoint gate, run `./replay.sh` with an optional fresh absolute output path. B lists the slots. C lists two equal products as four indices. G and Q give the mask or parameter, generator index, shift slot and coefficient-index-index triples. Use the common rows and the matching G and Q sections for each input. The [original digest](initial.sha256) and [final digest](stream.sha256) bind the streams. A [separate translator](reference.py) derives the final stream from the first and compares bytes. The Rust audit substitutes every row, checks every shift, ranks both grid head layers, evaluates grid rows on all grid points and compares quartics to an independent scalar resultant. [pcc:unverified]

Run `./proof.sh /tmp/new-block-proof` with CaDiCaL 2.1.3 and DRAT-trim to regenerate and verify the exclusion locally. CI checks the formula digest and positive witness. It does not rerun SAT proof generation. [MonomialBlocks.lean](MonomialBlocks.lean) proves equality along legal walks, existence of the axis shift and the rank sandwich under the stated dimension inequalities. The polynomial instantiation, SAT encoding and finite data checks remain outside Lean. The [axiom report](lean-axioms.txt) lists no axioms for collapse, and propext, Classical.choice and Quot.sound across the other declarations. No external kernel replay was run. PCC-20261214-6b6390 awaits independent verification. [pcc:unverified]
