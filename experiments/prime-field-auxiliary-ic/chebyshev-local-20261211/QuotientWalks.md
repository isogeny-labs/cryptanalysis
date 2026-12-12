# Walks on the weighted quotient

Let $K$ have finite order $Q\ge5$ and let $h$ be a three-cycle
conjugate to its inverse in $H\le S_4$. Set $n=Q-1$ and $k=3(n-1)$.
Fix either invariant block subgroup $U=A_D$ or $U=B_D$ and put
$m=|U|$. Let $W$ be the [weighted quotient](WeightedQuotient.md).
The entry $W_{ab}$ counts neighbors in block $b$ of a single vertex
in block $a$. Write $I$ for the identity and $J$ for the all-ones
matrix on the blocks.

## Walk interpretation

For every $t\ge0$ and every vertex $x$ in $a$, the entry $(W^t)_{ab}$
counts walks of length $t$ in the original graph from $x$ to any
vertex in $b$. Vertices and edges may repeat. The starting vertex is
fixed, so there is no factor of $m$ at the source.

The type `EndingWalk` has one empty walk if the source belongs to the
target block and none otherwise. A longer walk consists of a choice
of the first neighbor and a walk from that neighbor. Grouping all
first neighbors by their blocks and using equitability gives

$$
(W^{t+1})_{ab}=\sum_c W_{ac}(W^t)_{cb}.
$$

The Lean definition `walkPower` uses this entrywise multiplication
with $W^0=I$. In particular the diagonal of $W$ is retained, since a
step within one block is still an edge of the original graph.

## Two steps

Let $A$ denote adjacency in the original graph. The number of
two-step walks from $x$ to $y$ is the number of possible intermediate
vertices. For $x=y$ this is $k$. For different vertices, the
[common-neighbor theorem](NeighborCounts.lean) gives $n$ for an
adjacent pair and six for a nonadjacent pair. Writing $\delta$ for
the equality indicator gives a single identity in natural numbers,

$$
(A^2)_{xy}+6A_{xy}+6\delta_{xy}
=k\delta_{xy}+nA_{xy}+6.
$$

Fix $x$ in $a$ and sum over all $y$ in $b$. The lemma `exchangeSteps`
interchanges the choices of endpoint and intermediate vertex, so
the two-step sum becomes $(W^2)_{ab}$. The equality indicator sums
to the block equality indicator, adjacency sums to $W_{ab}$, and
the constant sums to $6m$. Thus

$$
W^2+6W+6I=kI+nW+6mJ.
$$

## Recurrence

The row sum is $k$, so $WJ=kJ$. Multiplying the previous identity
on the left by $W^t$ yields, for every $t\ge0$,

$$
W^{t+2}+6W^{t+1}+6W^t
=kW^t+nW^{t+1}+6mk^tJ.
$$

The proof inducts on $t$ and uses only addition and multiplication
for the recurrence. It covers small fields where $n<6$, singleton
blocks, and the partition with just one block. In that last case
$W$ has a single entry $k$, and the total number of walks of
length $t$ from any given vertex is $k^t$.

| Lean module | Main results |
| --- | --- |
| [QuotientWalks](QuotientWalks.lean) | `EndingWalk`, `sum_by_block`, `walk_count` |
| [TwoStepPaths](TwoStepPaths.lean) | `two_step_vertex`, `exchangeSteps`, `two_step_sum` |
| [QuotientSquare](QuotientSquare.lean) | `member_edges`, `member_delta`, `quotient_square` |
| [WalkRecurrence](WalkRecurrence.lean) | `walk_recurrence`, `small_walk_law`, `large_walk_law` |

## Independent checks

The [Rust verifier](quotient_walks.rs) extends the
[quotient matrix checks](weighted_quotient.rs). From each individual
source it propagates integer counts along original graph edges and
groups the endpoints by block. In a separate computation it propagates
counts using rows of the weighted matrix. At every length the complete
vectors must agree, and their sum must equal $k^t$. The recurrence is
checked entry by entry against these computed powers.

[pcc:unverified] Rust 1.78.0 and 1.100.1 produced identical output.
Each source and target block contributes seven comparisons for
lengths 0 through 6, and five recurrence checks starting at
$t=0,\ldots,4$. The largest valency tested is 51. The intermediate
integer quantities fit in unsigned 64-bit arithmetic. The order-8
and order-19 controls use direct weight graphs, while the remaining
orders use basis-image incidence.

| Field order | Matrices | Power comparisons | Recurrence checks |
| ---: | ---: | ---: | ---: |
| 5 | 24 | 18816 | 13440 |
| 7 | 48 | 131040 | 93600 |
| 8 | 2 | 17150 | 12250 |
| 9 | 32 | 304640 | 217600 |
| 19 | 10 | 1372140 | 980100 |
| **Total** | **116** | **1843786** | **1316990** |

```text
matrix_q=19 d=1 cube=false entries=104976 fibers=324 edges=8262
walk_q=19 m=1 blocks=324 powers=734832 recurrences=524880
hist_q=19 d=1 cube=false rows=324 blocks=324 zero=272 single=51 triple=0
matrix_q=19 d=1 cube=true entries=11664 fibers=36 edges=2538
walk_q=19 m=3 blocks=108 powers=244944 recurrences=174960
hist_q=19 d=1 cube=true rows=324 blocks=108 zero=60 single=45 triple=2
matrix_q=19 d=2 cube=false entries=6561 fibers=81 edges=972
walk_q=19 m=4 blocks=81 powers=183708 recurrences=131220
hist_q=19 d=2 cube=false rows=324 blocks=81 zero=56 single=24 triple=0
matrix_q=19 d=2 cube=true entries=729 fibers=9 edges=270
walk_q=19 m=12 blocks=27 powers=61236 recurrences=43740
hist_q=19 d=2 cube=true rows=324 blocks=27 zero=6 single=18 triple=2
matrix_q=19 d=3 cube=false entries=1296 fibers=36 edges=270
walk_q=19 m=9 blocks=36 powers=81648 recurrences=58320
hist_q=19 d=3 cube=false rows=324 blocks=36 zero=20 single=15 triple=0
matrix_q=19 d=3 cube=true entries=144 fibers=4 edges=66
walk_q=19 m=27 blocks=12 powers=27216 recurrences=19440
hist_q=19 d=3 cube=true rows=324 blocks=12 zero=0 single=9 triple=2
matrix_q=19 d=6 cube=false entries=81 fibers=9 edges=27
walk_q=19 m=36 blocks=9 powers=20412 recurrences=14580
hist_q=19 d=6 cube=false rows=324 blocks=9 zero=2 single=6 triple=0
matrix_q=19 d=6 cube=true entries=9 fibers=1 edges=3
walk_q=19 m=108 blocks=3 powers=6804 recurrences=4860
hist_q=19 d=6 cube=true rows=324 blocks=3 zero=0 single=0 triple=2
matrix_q=19 d=9 cube=false entries=16 fibers=4 edges=6
walk_q=19 m=81 blocks=4 powers=9072 recurrences=6480
hist_q=19 d=9 cube=false rows=324 blocks=4 zero=0 single=3 triple=0
matrix_q=19 d=18 cube=false entries=1 fibers=1 edges=0
walk_q=19 m=324 blocks=1 powers=2268 recurrences=1620
hist_q=19 d=18 cube=false rows=324 blocks=1 zero=0 single=0 triple=0
matrix_q=8 d=1 cube=false entries=2401 fibers=49 edges=441
walk_q=8 m=1 blocks=49 powers=16807 recurrences=12005
hist_q=8 d=1 cube=false rows=49 blocks=49 zero=30 single=18 triple=0
matrix_q=8 d=7 cube=false entries=1 fibers=1 edges=0
walk_q=8 m=49 blocks=1 powers=343 recurrences=245
hist_q=8 d=7 cube=false rows=49 blocks=1 zero=0 single=0 triple=0
equitable_q=8 partitions=2 vertex_block_checks=2450 exceptional=0
weight_control Q=8 vertices=49 graph_autos=1764 partitions=2
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
walk_q=5 m=1 blocks=16 powers=1792 recurrences=1280
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
walk_q=5 m=4 blocks=4 powers=448 recurrences=320
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
walk_q=5 m=16 blocks=1 powers=112 recurrences=80
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
walk_q=5 m=1 blocks=16 powers=1792 recurrences=1280
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
walk_q=5 m=4 blocks=4 powers=448 recurrences=320
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
walk_q=5 m=16 blocks=1 powers=112 recurrences=80
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
walk_q=5 m=1 blocks=16 powers=1792 recurrences=1280
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
walk_q=5 m=4 blocks=4 powers=448 recurrences=320
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
walk_q=5 m=16 blocks=1 powers=112 recurrences=80
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
walk_q=5 m=1 blocks=16 powers=1792 recurrences=1280
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
walk_q=5 m=4 blocks=4 powers=448 recurrences=320
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
walk_q=5 m=16 blocks=1 powers=112 recurrences=80
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
walk_q=5 m=1 blocks=16 powers=1792 recurrences=1280
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
walk_q=5 m=4 blocks=4 powers=448 recurrences=320
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
walk_q=5 m=16 blocks=1 powers=112 recurrences=80
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
walk_q=5 m=1 blocks=16 powers=1792 recurrences=1280
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
walk_q=5 m=4 blocks=4 powers=448 recurrences=320
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
walk_q=5 m=16 blocks=1 powers=112 recurrences=80
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
walk_q=5 m=1 blocks=16 powers=1792 recurrences=1280
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
walk_q=5 m=4 blocks=4 powers=448 recurrences=320
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
walk_q=5 m=16 blocks=1 powers=112 recurrences=80
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
walk_q=5 m=1 blocks=16 powers=1792 recurrences=1280
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
walk_q=5 m=4 blocks=4 powers=448 recurrences=320
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
walk_q=5 m=16 blocks=1 powers=112 recurrences=80
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384 graph_autos=1536 translations=128 stabilizers=96 conjugations=1536 partitions=24 exceptional_parts=0
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
walk_q=7 m=1 blocks=36 powers=9072 recurrences=6480
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
walk_q=7 m=3 blocks=12 powers=3024 recurrences=2160
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
walk_q=7 m=4 blocks=9 powers=2268 recurrences=1620
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
walk_q=7 m=12 blocks=3 powers=756 recurrences=540
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
walk_q=7 m=9 blocks=4 powers=1008 recurrences=720
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
walk_q=7 m=36 blocks=1 powers=252 recurrences=180
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
walk_q=7 m=1 blocks=36 powers=9072 recurrences=6480
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
walk_q=7 m=3 blocks=12 powers=3024 recurrences=2160
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
walk_q=7 m=4 blocks=9 powers=2268 recurrences=1620
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
walk_q=7 m=12 blocks=3 powers=756 recurrences=540
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
walk_q=7 m=9 blocks=4 powers=1008 recurrences=720
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
walk_q=7 m=36 blocks=1 powers=252 recurrences=180
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
walk_q=7 m=1 blocks=36 powers=9072 recurrences=6480
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
walk_q=7 m=3 blocks=12 powers=3024 recurrences=2160
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
walk_q=7 m=4 blocks=9 powers=2268 recurrences=1620
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
walk_q=7 m=12 blocks=3 powers=756 recurrences=540
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
walk_q=7 m=9 blocks=4 powers=1008 recurrences=720
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
walk_q=7 m=36 blocks=1 powers=252 recurrences=180
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
walk_q=7 m=1 blocks=36 powers=9072 recurrences=6480
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
walk_q=7 m=3 blocks=12 powers=3024 recurrences=2160
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
walk_q=7 m=4 blocks=9 powers=2268 recurrences=1620
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
walk_q=7 m=12 blocks=3 powers=756 recurrences=540
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
walk_q=7 m=9 blocks=4 powers=1008 recurrences=720
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
walk_q=7 m=36 blocks=1 powers=252 recurrences=180
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
walk_q=7 m=1 blocks=36 powers=9072 recurrences=6480
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
walk_q=7 m=3 blocks=12 powers=3024 recurrences=2160
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
walk_q=7 m=4 blocks=9 powers=2268 recurrences=1620
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
walk_q=7 m=12 blocks=3 powers=756 recurrences=540
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
walk_q=7 m=9 blocks=4 powers=1008 recurrences=720
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
walk_q=7 m=36 blocks=1 powers=252 recurrences=180
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
walk_q=7 m=1 blocks=36 powers=9072 recurrences=6480
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
walk_q=7 m=3 blocks=12 powers=3024 recurrences=2160
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
walk_q=7 m=4 blocks=9 powers=2268 recurrences=1620
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
walk_q=7 m=12 blocks=3 powers=756 recurrences=540
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
walk_q=7 m=9 blocks=4 powers=1008 recurrences=720
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
walk_q=7 m=36 blocks=1 powers=252 recurrences=180
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
walk_q=7 m=1 blocks=36 powers=9072 recurrences=6480
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
walk_q=7 m=3 blocks=12 powers=3024 recurrences=2160
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
walk_q=7 m=4 blocks=9 powers=2268 recurrences=1620
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
walk_q=7 m=12 blocks=3 powers=756 recurrences=540
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
walk_q=7 m=9 blocks=4 powers=1008 recurrences=720
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
walk_q=7 m=36 blocks=1 powers=252 recurrences=180
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
walk_q=7 m=1 blocks=36 powers=9072 recurrences=6480
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
walk_q=7 m=3 blocks=12 powers=3024 recurrences=2160
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
walk_q=7 m=4 blocks=9 powers=2268 recurrences=1620
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
walk_q=7 m=12 blocks=3 powers=756 recurrences=540
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
walk_q=7 m=9 blocks=4 powers=1008 recurrences=720
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
walk_q=7 m=36 blocks=1 powers=252 recurrences=180
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296 graph_autos=3456 translations=288 stabilizers=96 conjugations=3456 partitions=48 exceptional_parts=16
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
walk_q=9 m=1 blocks=64 powers=28672 recurrences=20480
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
walk_q=9 m=4 blocks=16 powers=7168 recurrences=5120
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
walk_q=9 m=16 blocks=4 powers=1792 recurrences=1280
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
walk_q=9 m=64 blocks=1 powers=448 recurrences=320
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
walk_q=9 m=1 blocks=64 powers=28672 recurrences=20480
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
walk_q=9 m=4 blocks=16 powers=7168 recurrences=5120
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
walk_q=9 m=16 blocks=4 powers=1792 recurrences=1280
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
walk_q=9 m=64 blocks=1 powers=448 recurrences=320
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
walk_q=9 m=1 blocks=64 powers=28672 recurrences=20480
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
walk_q=9 m=4 blocks=16 powers=7168 recurrences=5120
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
walk_q=9 m=16 blocks=4 powers=1792 recurrences=1280
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
walk_q=9 m=64 blocks=1 powers=448 recurrences=320
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
walk_q=9 m=1 blocks=64 powers=28672 recurrences=20480
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
walk_q=9 m=4 blocks=16 powers=7168 recurrences=5120
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
walk_q=9 m=16 blocks=4 powers=1792 recurrences=1280
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
walk_q=9 m=64 blocks=1 powers=448 recurrences=320
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
walk_q=9 m=1 blocks=64 powers=28672 recurrences=20480
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
walk_q=9 m=4 blocks=16 powers=7168 recurrences=5120
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
walk_q=9 m=16 blocks=4 powers=1792 recurrences=1280
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
walk_q=9 m=64 blocks=1 powers=448 recurrences=320
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
walk_q=9 m=1 blocks=64 powers=28672 recurrences=20480
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
walk_q=9 m=4 blocks=16 powers=7168 recurrences=5120
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
walk_q=9 m=16 blocks=4 powers=1792 recurrences=1280
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
walk_q=9 m=64 blocks=1 powers=448 recurrences=320
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
walk_q=9 m=1 blocks=64 powers=28672 recurrences=20480
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
walk_q=9 m=4 blocks=16 powers=7168 recurrences=5120
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
walk_q=9 m=16 blocks=4 powers=1792 recurrences=1280
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
walk_q=9 m=64 blocks=1 powers=448 recurrences=320
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
walk_q=9 m=1 blocks=64 powers=28672 recurrences=20480
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
walk_q=9 m=4 blocks=16 powers=7168 recurrences=5120
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
walk_q=9 m=16 blocks=4 powers=1792 recurrences=1280
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
walk_q=9 m=64 blocks=1 powers=448 recurrences=320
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
sha256sum QuotientWalks.lean TwoStepPaths.lean QuotientSquare.lean WalkRecurrence.lean quotient_walks.rs NeighborCounts.lean BlockRowSums.lean QuotientCopies.lean
rustc -O --edition 2021 -D warnings quotient_walks.rs -o "$build/quotient_walks"
"$build/quotient_walks"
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
    ResidueTriples QuotientCopies ResidueMatching QuotientSupport \
    QuotientWalks TwoStepPaths QuotientSquare WalkRecurrence
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v QuotientWalks TwoStepPaths QuotientSquare WalkRecurrence
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
f6193e0f6242392848348daffcf971979b2a46f88ac94c8c1fc50e6645055de0  QuotientWalks.lean
f4581211445a00ce5a9b22957c6f8f58cede8bc0784324e987d62e84f97abd38  TwoStepPaths.lean
935a6b99793d0004f2ef4c8102a0aaf347859368f5e839d1d54c0c2bd4e62edd  QuotientSquare.lean
614f59dd39eb532525f5061e71f0b2c6145881b65f1dc3bcc9d6e6b961f3a35c  WalkRecurrence.lean
142b31441223728ea2e8c9e694d8c5745e9f4c035b7a62df3e3a8ad01b4aa335  quotient_walks.rs
9f3fb2c5f79da2fa4ad942e70794e7bcfe6fb6449f0b66f42fef8e2b533c26dd  NeighborCounts.lean
ffb4e0ecd901a7025548cf917f4b563cf228e080d63d2840e5bb104660147a15  BlockRowSums.lean
750d61a4c8e04cdadfb35b5464064cffba1240a4bf45ea3b27d6a2c15c6ccd0d  QuotientCopies.lean

'ChebyshevLocal.Effective.walkPower_one' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sum_by_block' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.walk_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.reverse_join' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.middle_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.two_step_vertex' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.two_step_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.member_edges' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.member_delta' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_square' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.weight_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.weighted_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.walk_recurrence' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_walk_law' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_walk_law' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying WalkRecurrence
replaying QuotientSquare
replaying TwoStepPaths
replaying QuotientWalks
```

</details>
