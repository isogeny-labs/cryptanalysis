# The weighted quotient graph

Fix a finite field $K$ of order $Q\ge5$ and a three-cycle $h$ conjugate
in $H\le S_4$ to its inverse. Let $D\le K^\times$ have order $d$ and
index $L$. The [distribution theorem](BlockHistograms.md) counts
the occurrences of each weight in a row. Here we locate every entry.

Write $U$ for the block subgroup in the product-one triples of units.
The two cases use the following parameters.

| $U$ | Description | $S$ | $g$ |
| --- | --- | --- | --- |
| $A_D$ | All entries in $D$ | $D$ | $1$ |
| $B_D$ | All entries congruent modulo $D$ | $\{t:t^3\in D\}$ | $\gcd(L,3)$ |

Let $C=K^\times/S$ and let $T$ consist of triples in $C^3$ with
product one. Reduction of the weights in each coordinate defines a
canonical map from the blocks onto $T$. Each fiber has size $g$.
Choosing labels in the fibers identifies the quotient with
$T\times\{0,\ldots,g-1\}$.

## The matrix

The entry from a source block to a target block counts neighbors of
a single source vertex in that target. [Equitability](EquitableBlocks.md)
makes the choice of source vertex immaterial. For a source $(a,i)$
and target $(b,j)$ the entry is given by the following table.

| Condition | Weight |
| --- | ---: |
| Same block | $3(d-1)$ |
| $a=b$ and $i\ne j$ | $3d$ |
| $a\ne b$ and the triples agree in a position | $d$ |
| No positions agree | $0$ |

Discard the diagonal and retain every positive entry as an edge.
On $T$ the first two coordinates determine the last by
$(u,v)\mapsto(uv)^{-1}$. This gives a Latin square, since fixing
either input gives a bijection in the other. Its graph joins
distinct triples that agree in a position. The simple support graph
replaces each triple by a clique of size $g$ and each edge by all
edges between the two corresponding cliques.

This includes a single copy per triple and the case of just one
triple. In the latter case the support is a clique, possibly a
single isolated vertex. A positive diagonal weight still represents
neighbors inside the block and does not create a loop.

## Proof

Every element of $U$ has coordinates in $S$. Thus taking a different
representative leaves the residue triple unchanged. Conversely,
given a residue triple, lift its first two entries to units $u,v$
and take $(uv)^{-1}$ as the third lift. The chart from vertices to
product-one triples is bijective, so this constructs a preimage.

Two blocks project to the same triple exactly when their representatives
lie in one coset of $A_S$. By the [coarse count](CoarseTargets.lean),
each such coset contains $g$ blocks of $U$. Equivalently $|S|=gd$,
the coarse coset has size $(gd)^2$, and each block has size $gd^2$.
The Lean equivalence first identifies each block with its image and
its element of the corresponding fiber. It then numbers the fiber.
The numbering is arbitrary, and the weight formula depends only on
equality of labels within a fiber.

For distinct blocks, the weight equals $d$ times the number of matching
residue positions. Equality of two positions forces the third by the
product constraint. Hence different triples agree in at most one
position. For the same block each coordinate contributes $d-1$
neighbors. This gives the matrix, and positivity of $d$ gives the
support description.

| Lean module | Main results |
| --- | --- |
| [ResidueTriples](ResidueTriples.lean) | `blockProjection`, `same_projection`, `block_projection_onto` |
| [QuotientCopies](QuotientCopies.lean) | `projection_card`, `copyChart`, `copy_first`, `weight_representatives` |
| [ResidueMatching](ResidueMatching.lean) | `share_test`, `hit_different`, `copy_weight` |
| [QuotientSupport](QuotientSupport.lean) | `support_chart`, `small_model`, `large_model` |

## Independent checks

The [Rust verifier](weighted_quotient.rs) extends the
[row checks](block_histograms.rs). It builds the matrix by scanning
adjacency at each vertex and comparing the complete rows for all
members of each block. Separately, it names each coset of $S$ by
its least field representative and enumerates the product-one triples
from all ordered pairs of these representatives. It checks that the
triple is constant on each block, every triple occurs, and the
fibers coincide as sets with the groups reconstructed from exceptional
weights. Finally it checks every ordered entry, symmetry, and the
support relation with the diagonal excluded.

[pcc:unverified] Rust 1.78.0 and 1.100.1 produced identical output.
The order-8 and order-19 controls use direct weight graphs. The other
orders use basis-image incidence. Entries and fibers are totals
across all matrices. Edges are unordered and counted once per graph.

| Field order | Matrices | Entries | Fibers | Support edges |
| ---: | ---: | ---: | ---: | ---: |
| 5 | 24 | 2184 | 168 | 624 |
| 7 | 48 | 12376 | 440 | 2976 |
| 8 | 2 | 2402 | 50 | 441 |
| 9 | 32 | 34952 | 680 | 6000 |
| 19 | 10 | 125477 | 505 | 12414 |
| **Total** | **116** | **177391** | **1843** | **22455** |

[pcc:unverified] For example, at $Q=19$ with $d=2$ and $U=B_D$,
the residue group has order 3. Its 9 triples give 27 blocks.
Each block has 2 neighbors in its own clique and 18 in the other
cliques combined, so the support has $27\cdot20/2=270$ edges.

```text
matrix_q=19 d=1 cube=false entries=104976 fibers=324 edges=8262
hist_q=19 d=1 cube=false rows=324 blocks=324 zero=272 single=51 triple=0
matrix_q=19 d=1 cube=true entries=11664 fibers=36 edges=2538
hist_q=19 d=1 cube=true rows=324 blocks=108 zero=60 single=45 triple=2
matrix_q=19 d=2 cube=false entries=6561 fibers=81 edges=972
hist_q=19 d=2 cube=false rows=324 blocks=81 zero=56 single=24 triple=0
matrix_q=19 d=2 cube=true entries=729 fibers=9 edges=270
hist_q=19 d=2 cube=true rows=324 blocks=27 zero=6 single=18 triple=2
matrix_q=19 d=3 cube=false entries=1296 fibers=36 edges=270
hist_q=19 d=3 cube=false rows=324 blocks=36 zero=20 single=15 triple=0
matrix_q=19 d=3 cube=true entries=144 fibers=4 edges=66
hist_q=19 d=3 cube=true rows=324 blocks=12 zero=0 single=9 triple=2
matrix_q=19 d=6 cube=false entries=81 fibers=9 edges=27
hist_q=19 d=6 cube=false rows=324 blocks=9 zero=2 single=6 triple=0
matrix_q=19 d=6 cube=true entries=9 fibers=1 edges=3
hist_q=19 d=6 cube=true rows=324 blocks=3 zero=0 single=0 triple=2
matrix_q=19 d=9 cube=false entries=16 fibers=4 edges=6
hist_q=19 d=9 cube=false rows=324 blocks=4 zero=0 single=3 triple=0
matrix_q=19 d=18 cube=false entries=1 fibers=1 edges=0
hist_q=19 d=18 cube=false rows=324 blocks=1 zero=0 single=0 triple=0
matrix_q=8 d=1 cube=false entries=2401 fibers=49 edges=441
hist_q=8 d=1 cube=false rows=49 blocks=49 zero=30 single=18 triple=0
matrix_q=8 d=7 cube=false entries=1 fibers=1 edges=0
hist_q=8 d=7 cube=false rows=49 blocks=1 zero=0 single=0 triple=0
equitable_q=8 partitions=2 vertex_block_checks=2450 exceptional=0
weight_control Q=8 vertices=49 graph_autos=1764 partitions=2
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384 graph_autos=1536 translations=128 stabilizers=96 conjugations=1536 partitions=24 exceptional_parts=0
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296 graph_autos=3456 translations=288 stabilizers=96 conjugations=3456 partitions=48 exceptional_parts=16
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096 central=1280 products=7680 normalizers=512 commutators=2949120 twists=49152 pairs=3072 intermediate=8192 flags=10752 point_pairs=10752 line_pairs=10752 complements=1536 autos=12288 images=3072 kernels=2048 ambient=196608 stable=1920 classes=80 conjugates=8192 checks=3145728 same_only=10752 same_extra=5376 different_only=18432 different_extra=6144 triple_checks=333312 joint=10752 pairwise_only=3584 line_extensions=53760 exceptional=512 projections=8 singletons=0 lines=192 sign_cliques=128 max_triangles=3072 largest=192 candidates=192 false_hits=0 directions=24 line_tests=4608 block_line=3072 graph_autos=12288 translations=512 stabilizers=192 conjugations=12288 partitions=32 exceptional_parts=0
```

## Reproduction

[pcc:unverified] Set `MATHLIB_PROJECT` to the absolute path of the
[pinned Lake project](README.md#reproduction) with Lean 4.35.0 and
Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`. The recorded run
used cached imports for earlier work and a fresh build directory for
all new modules. From the repository root, the following commands
rebuild the full local import chain and replay the new modules.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum ResidueTriples.lean QuotientCopies.lean ResidueMatching.lean QuotientSupport.lean weighted_quotient.rs BlockDegrees.lean CoarseTargets.lean RowIndicators.lean
rustc -O --edition 2021 -D warnings weighted_quotient.rs -o "$build/weighted_quotient"
"$build/weighted_quotient"
cd "$MATHLIB_PROJECT"
lake build Mathlib.GroupTheory.SemidirectProduct Mathlib.GroupTheory.SpecificGroups.Dihedral Mathlib.GroupTheory.IndexNormal
export LEAN_PATH="$build"
for module in LocalDimension Sharpness DualModel Sparse Layers Higher MiddleRank Spectrum \
    PairCounts SingularCounts TriangleCounts RankCounts Couplings WeightCounts LocalTotals DimensionCounts \
    SquareOperator ThirdRoots PlaneCounts JointRanks ProductSwap SupportSwap SupportCounts \
    DiagonalAction DiagonalInvariants FullOrbits PairFibers OrbitSizes OrbitHistogram \
    VariablePerms LabelStabilizers CombinedClasses PermutationCounts \
    EdgeRelabel SupportGraphs InversionClasses TwoProducts GraphFibers AllOrbitCounts \
    JointStabilizers LabelledSupports OuterSizes ReciprocalSizes JointSizeLaw \
    TupleKernel SharpOrbits ExtremalDiamonds ExtremalCounts \
    CyclePositions WeightedSolutions WeightedCounts EdgeFixedCounts \
    CycleSupport ExactCycleCounts CycleEnumerator EdgeEnumerator \
    WeightedBurnside BurnsideCounts BurnsidePolynomial \
    DiagonalPermutations ScaleFibers ScalePolynomials \
    FixedFullLabels FixedFullCounts VertexCycleTable \
    StableMasks MaskRatios MaskPolynomial \
    MaskTerms CycleRows FivePolynomials \
    EvenClasses EvenBurnside EvenPolynomial \
    OddRelabelling OrbitSplitting SplitPolynomial \
    OddMatchings SplitProducts DirectSplit \
    SplitLabelCounts SplitMaskCounts SplitVectors \
    EvenVectorSizes ParityStabilizers EvenSizeLaw \
    EvenSharp EvenKernel EvenExtremeCounts \
    KleinGroup KleinBurnside KleinPolynomial KleinRotation KleinSplitting \
    KleinMasks KleinProducts DirectKlein KleinMaskCounts KleinVectors \
    KleinReflection DirectRefinement TwoKleinClasses RefinementCounts \
    KleinFixedPoints KleinLocalCounts JointMultiplicityCounts KleinFixedHistograms \
    MatchingGroup MatchingClasses MatchingFibers MatchingPolynomial \
    MatchingLifts DirectMatching MatchingMaskCounts MatchingVectors \
    KleinWidth MatchingSizes SubgroupStabilizers \
    SubgroupKernel MatchingSharp MatchingExtrema \
    DistributionMasks VectorDistributions ClassDistributions \
    SpectrumCodes SpectrumMass SpectrumOccupancy SpectrumCounts \
    SizeCoincidences SizeCounts SizeFixers SizeProjections \
    NormalizeTuples TransformFibers EffectiveStabilizers \
    EffectiveGroup EffectiveDiagonal EffectiveConjugation EffectiveSplit \
    EffectiveCenter CentralScales BinaryCenter CenterOrders \
    SquareFibers SquareParameters SquareCounts InvolutionCounts \
    DiagonalConjugacy FixedDiagonals DiagonalOrbitSizes DiagonalOrbitCounts DiagonalClassTotals InvolutionClasses \
    UnitSquareClasses LiftForms DoubleForms TransportForms FiberForms \
    CentralizerLabels CentralizerOrbits ProjectedConjugacy ConjugacyCriterion ProjectionFibers VertexTransversals ProjectionCounts \
    KernelSigns VertexWords KernelWords SignTransversals DiagonalClassCounts ClassDecomposition AllInvolutionClasses \
    ConjugacySizes ProjectedSizes VertexClassSizes WordClassSizes InvolutionCentralizers \
    InvolutionHistogram KernelHistogram ProjectionHistogram ProjectionRows HistogramFormulas HistogramCollisions \
    CubeCriterion CubeTransport CubeNormalForms CubeConjugacy CubeClassSizes CubeClassCounts CubeTotals CubeElements \
    CubeColors ColorCycles ColorOrbits ColorCounts ThreeDecomposition ThreeElementCounts ThreeProfiles \
    ThreeInversion CyclicGenerators GeneratorPairs AlternatingCycles InversionAverage RealThreeClasses InversionTotals \
    StrongInversion StrongCycles FourCycleWords StrongObstruction FourPatterns WeakNormalForm StrongTotals \
    VertexReversers ReverserSigns SectionInverters SectionOrbits LiftInverters InverterOrbits InverterCounts \
    DihedralLift SixStructure SixReflections SixExhaustion SixFusion SixCounts \
    SubgroupConjugation SixFamily SixIntersections SixNormalizers SixGlobalCounts SixFullGroup \
    SixCentralizer InnerSixAction SixDirectProduct SixCenterStructure SixCenterCounts \
    RotationNormalizer RotationCommutators NormalizerTower NormalizerClasses NormalizerMultiplicities \
    CentralTwos CentralTwists TwistFiber CentralJoin PairJoin WholeFiberJoin \
    JoinQuotient IntervalFactors IntervalProducts IntervalLines IntervalSix IntervalPairs IntervalTwelve FiberInterval \
    FanoLayers FanoMeets FanoJoins FanoLines FanoPencils FanoDirections FanoPlane \
    FanoPairAction FanoExtensions FanoAutomorphisms FanoRestriction FanoKernel FanoKlein FanoAmbient \
    IntervalSquares IntervalCentralizers IntervalCentralProduct IntervalOrbits IntervalTotals \
    JoinMeetSquares JoinMeetInverters JoinMeetCoset SharedDiagonals JoinMeetSigns JoinMeetOrders \
    LiftPairs LiftRatios LiftSwaps LiftAdjacency LiftNeighbors LiftDegrees LiftJoins \
    TripleAxes TripleInverters TripleOrders NeighborCrossings NeighborLines NeighborCounts SmallJoinGraphs \
    TriangleLines TriangleFrames TriangleRatios TriangleCriterion TriangleSigns TriangleThree ExtensionCounts SmallExtensions \
    JoinCliques MaximalJoins MaximalLines SignCliques CliqueNumbers MaximumJoins \
    FrameOrdering TriangleLabels RigidCounts SignBlockCounts CoordinateLineCounts CliqueTotals CliqueTies \
    LineIntersections LineSigns IntrinsicLines JoinGraphMaps DirectionMaps WeightActions \
    ProductTriples CompatibleLines JoinParameters JoinAutomorphisms \
    TripleAction SplitAction JoinComplements JoinStabilizer \
    TripleBlocks BlockBounds BlockResidue VertexBlocks InvariantPartitions \
    BlockOrders BlockDivisibility PartitionSizes SizeSpectrum PrimitiveJoins \
    JoinRelations SizeArithmetic SizeClosure LatticeSizes \
    FiniteRefinements ClassCompatibility ClassIntersections \
    QuotientTuples TupleFibers TupleImageCount TupleSurjection \
    PrimeAllocations CoprimeSquares BinaryProjection ComplementPairs \
    CoordinatePowers AllocationCriteria CartesianFamilies CartesianCounts \
    LabelKernels RelabelFamilies FamilyStabilizers UnlabeledFamilies \
    LabelAction LabelFixedPoints LabelBurnside \
    BlockSlices BlockNeighbors BlockDegrees ExternalCounts EquitableBlocks \
    BlockRowSums CoarseTargets RowIndicators BlockHistograms \
    ResidueTriples QuotientCopies ResidueMatching QuotientSupport
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v ResidueTriples QuotientCopies ResidueMatching QuotientSupport
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
6a6ea5c2d898e336d8ecae7d114c3f8993adf55a66bcf91a6a9595b2b0eaed7b  ResidueTriples.lean
750d61a4c8e04cdadfb35b5464064cffba1240a4bf45ea3b27d6a2c15c6ccd0d  QuotientCopies.lean
b6823deac0b4272161e380647c706a362a2763d7c5a59d52b3e7bce82b4ceb3f  ResidueMatching.lean
3813d48a04273c363c2156459b43a161cdca52d6c9a180637953d44b6c4b9e8c  QuotientSupport.lean
dfd3b7df3a3dfd5563da4176b95f504d08b5fbfac1452d765b0ff6324da68967  weighted_quotient.rs
798f6d763217ed39dbbd9af278c5ac2be7fb3c765df8ec83486b07756c5abc16  BlockDegrees.lean
a58062d6c5edf07db42cd6f71263e4d33a1a5606145c297f14a4287018e3dbd7  CoarseTargets.lean
b2d62f7af9dbe286800d005bf21b2b7237182775414ddf9c8af45646796425d1  RowIndicators.lean

'ChebyshevLocal.Effective.residue_equal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projection_out' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.same_projection' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.residue_onto' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.block_projection_onto' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projection_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.copy_first' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.weight_representatives' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.share_test' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.hit_positive' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.hit_different' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.copy_weight' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.copy_edge_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.model_edge' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.support_chart' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_model' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_model' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_model' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying QuotientSupport
replaying ResidueMatching
replaying QuotientCopies
replaying ResidueTriples
```

</details>
