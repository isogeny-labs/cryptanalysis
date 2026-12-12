# Distribution of external neighbor counts

Let $K$ be a finite field of order $Q\ge5$, and let $h$ be a
three-cycle conjugate to its inverse in $H\le S_4$. Choose a subgroup
$D\le K^\times$ of order $d$ and index $L$. We count quotient classes
of the [whole-join graph](EquitableBlocks.md) for a fixed vertex $x$.

The weights of each vertex form a product-one triple of units.
The subgroup $A_D$ consists of such triples with entries in $D$.
In $B_D$ all entries agree modulo $D$. Write $U$ for the chosen
subgroup and set $g=1$ for $A_D$ or $g=\gcd(L,3)$ for $B_D$.

## Distribution for every source

There are $L^2/g$ blocks. The block of $x$ contains $3(d-1)$ neighbors
of $x$. Each other block occurs in exactly one row below.

| Neighbors of $x$ in a target block | Number of external blocks |
| ---: | ---: |
| $3d$ | $g-1$ |
| $d$ | $3(L-g)$ |
| $0$ | $L^2/g-g-3(L-g)$ |

The source block is excluded by class equality, even if its count
also occurs elsewhere. For $L=1$ all three entries in the right
column vanish. For $L=g=3$ the two external blocks both have $3d$
neighbors. The proof uses no strict lower bound on $L-g$.

## Why the exceptional blocks occur together

Let $S$ be the projection of $U$ onto its first coordinate. For $A_D$
this is $D$. For $B_D$ it is the subgroup of units $t$ with $t^3\in D$.
By the [slice argument](BlockSlices.lean), each element of $S$ has
$d$ preimages. The [block order](BlockOrders.lean) is $gd^2$,
so $|S|=gd$. Dividing the number of vertices $(Ld)^2$ by $gd^2$
gives the total number of blocks.

We have $U\le A_S$, and the latter subgroup has order $(gd)^2$.
Consequently each coset of $A_S$ consists of $g$ blocks of $U$.
For a different block represented by $y$, the external degree is
$d$ times the number of coordinates in which $w_i(x)/w_i(y)\in S$.
All three tests succeed exactly when $x$ and $y$ belong to the same
coset of $A_S$. This identifies the $g-1$ exceptional targets and
explains why they form a group of $g$ blocks with the source.

## Counting the remaining blocks

Two successful coordinate tests imply the third since the ratios
multiply to one. Every target outside the coarse coset contributes
either $d$ or zero. If $m$ contribute $d$, summing over all targets
counts every neighbor of $x$ once. Hence

$$
3(Ld-1)=3(d-1)+3d(g-1)+dm.
$$

Since $d>0$, this gives $m=3(L-g)$. Removing the whole coarse coset
and these $m$ blocks from the total gives the zero count.

The Lean proof sums over the quotient `TargetBlock`. The equivalence
`targetFiber` identifies a fiber of the quotient map restricted to
a vertex predicate with the vertices in that class satisfying the
predicate. Applying this to adjacency gives the row sum, and applying
it to a coarse coset counts the blocks it contains. The lemma
`external_card` identifies each indicator sum with the cardinality
of a filtered set of actual quotient classes.

| Lean module | Main results |
| --- | --- |
| [BlockRowSums](BlockRowSums.lean) | `target_sum`, `row_sum` |
| [CoarseTargets](CoarseTargets.lean) | `projection_order`, `target_order`, `coarse_count` |
| [RowIndicators](RowIndicators.lean) | `coarse_external`, `outside_coarse`, `row_indicators` |
| [BlockHistograms](BlockHistograms.lean) | `external_card`, `row_histogram`, `small_histogram`, `large_histogram` |

## Independent checks

The [Rust verifier](block_histograms.rs) extends the
[adjacency checks](equitable_blocks.rs). It obtains each histogram
from graph adjacency and partition labels, excluding the source
block before binning. For each source it collects the exceptional
targets together with the source block. It checks that the distinct
sets obtained this way have size $g$, cover the quotient, and have
total cardinality equal to the number of blocks.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed on 7,498 rows
across 116 graph–partition pairs. The counts below aggregate
all graphs at each order. The first four orders reuse the recovered
partitions from the equitability checks. The order-19 control uses
a direct weight graph and partitions by coordinate powers, dividing
each triple by its first coordinate before taking powers for $B_D$.
Coincident partitions are counted once.

| Field order | Graph source | Graphs | Partitions | Source rows |
| ---: | --- | ---: | ---: | ---: |
| 5 | Basis-image incidence | 8 | 24 | 384 |
| 7 | Basis-image incidence | 8 | 48 | 1728 |
| 8 | Weights | 1 | 2 | 98 |
| 9 | Basis-image incidence | 8 | 32 | 2048 |
| 19 | Weights | 1 | 10 | 3240 |

[pcc:unverified] At $Q=19$ with $d=2$ we have $L=9$. For $B_D$
there are 27 blocks, with 6 external blocks of degree zero,
18 of degree two, and 2 of degree six. The source block contributes
3 neighbors. The row sum is $3+18\cdot2+2\cdot6=51$.

```text
hist_q=19 d=1 cube=false rows=324 blocks=324 zero=272 single=51 triple=0
hist_q=19 d=1 cube=true rows=324 blocks=108 zero=60 single=45 triple=2
hist_q=19 d=2 cube=false rows=324 blocks=81 zero=56 single=24 triple=0
hist_q=19 d=2 cube=true rows=324 blocks=27 zero=6 single=18 triple=2
hist_q=19 d=3 cube=false rows=324 blocks=36 zero=20 single=15 triple=0
hist_q=19 d=3 cube=true rows=324 blocks=12 zero=0 single=9 triple=2
hist_q=19 d=6 cube=false rows=324 blocks=9 zero=2 single=6 triple=0
hist_q=19 d=6 cube=true rows=324 blocks=3 zero=0 single=0 triple=2
hist_q=19 d=9 cube=false rows=324 blocks=4 zero=0 single=3 triple=0
hist_q=19 d=18 cube=false rows=324 blocks=1 zero=0 single=0 triple=0
hist_q=8 d=1 cube=false rows=49 blocks=49 zero=30 single=18 triple=0
hist_q=8 d=7 cube=false rows=49 blocks=1 zero=0 single=0 triple=0
equitable_q=8 partitions=2 vertex_block_checks=2450 exceptional=0
weight_control Q=8 vertices=49 graph_autos=1764 partitions=2
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384 graph_autos=1536 translations=128 stabilizers=96 conjugations=1536 partitions=24 exceptional_parts=0
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296 graph_autos=3456 translations=288 stabilizers=96 conjugations=3456 partitions=48 exceptional_parts=16
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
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
sha256sum BlockRowSums.lean CoarseTargets.lean RowIndicators.lean BlockHistograms.lean block_histograms.rs BlockOrders.lean BlockDegrees.lean EquitableBlocks.lean
rustc -O --edition 2021 -D warnings block_histograms.rs -o "$build/block_histograms"
"$build/block_histograms"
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
    BlockRowSums CoarseTargets RowIndicators BlockHistograms
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v BlockRowSums CoarseTargets RowIndicators BlockHistograms
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
ffb4e0ecd901a7025548cf917f4b563cf228e080d63d2840e5bb104660147a15  BlockRowSums.lean
a58062d6c5edf07db42cd6f71263e4d33a1a5606145c297f14a4287018e3dbd7  CoarseTargets.lean
b2d62f7af9dbe286800d005bf21b2b7237182775414ddf9c8af45646796425d1  RowIndicators.lean
ee3d98bd6553622113dd191bdc33d342d481925b6bc85e1685ce82b7c4325242  BlockHistograms.lean
933cc707a5c0d3c8cbba4ddf76352ca7e660ae5cbca164d697337484554a7fe6  block_histograms.rs
b57150fffefd24888671e532bddef10c61742eb0799207fd9f7eb577543512c2  BlockOrders.lean
798f6d763217ed39dbbd9af278c5ac2be7fb3c765df8ec83486b07756c5abc16  BlockDegrees.lean
b9004de3c202dab5ee690d9976a8b1a300deb13cfcefad8bb3e0673954b36f46  EquitableBlocks.lean

'ChebyshevLocal.Effective.target_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.target_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.row_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.coarse_le' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projection_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unit_index' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.target_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.coarse_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.coarse_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.all_hits' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.coarse_external' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.outside_coarse' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.row_indicators' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.external_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.row_histogram' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_histogram' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_histogram' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying BlockHistograms
replaying RowIndicators
replaying CoarseTargets
replaying BlockRowSums
```

</details>
