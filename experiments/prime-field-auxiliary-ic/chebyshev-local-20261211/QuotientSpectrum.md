# Spectral decomposition of the weighted quotient

Let $K$ have finite order $Q\ge5$ and let $h$ be a three-cycle
conjugate to its inverse in $H\le S_4$. Use either invariant block
subgroup $U=A_D$ or $U=B_D$ for $D\le K^\times$. Put $n=Q-1$,
$k=3(n-1)$, $m=|U|$ and $N=n^2/m$. On the $N$ quotient blocks,
write $W$ for the [weight matrix](WeightedQuotient.md), $I$ for
the identity and $J$ for the all-ones matrix.

The three coefficient matrices from the [walk formulas](WalkFormulas.md),
divided by $n^2$, give the following rational projectors.

| Mode | Projector | Scalar |
| --- | --- | --- |
| Constant | $P_0=mJ/n^2$ | $k$ |
| Plus | $P_+=(W+3I)/n-3P_0$ | $n-3$ |
| Minus | $P_-=I-P_0-P_+$ | $-3$ |

For each mode $i$ with scalar $\lambda_i$, the image of $P_i$ is
exactly the solution space of $Wv=\lambda_i v$. Every rational vector
$v$ has a unique expression as the sum of one vector in each space.
Its components are $P_0v,P_+v,P_-v$. This includes the possibility
that a space is zero, in which case its scalar has no nonzero eigenvector.

## Matrix identities

By the [quotient model](QuotientSupport.lean), reversing the block
pair preserves each weight. Thus $W$ is symmetric. The row sum and
the [two-step identity](QuotientSquare.lean) give

$$
WJ=kJ,\qquad W^2=(n-6)W+(k-6)I+6mJ.
$$

All three projectors are symmetric by construction, and their sum
is $I$. Multiplying $P_0$ by $W$ gives $kP_0$. For the plus mode,

$$
WP_+=\frac{(n-3)W+(k-6)I+6mJ}{n}-3kP_0=(n-3)P_+.
$$

Here $k-6=3(n-3)$ and $J=n^2P_0/m$. Subtracting the constant
and plus products from $W$ gives $WP_-=-3P_-$. Transposing these
identities gives the products in the reverse order.

The scalars are distinct because $n>0$ and $k=3(n-1)$. Computing
$P_i W P_j$ in the two orders gives
$(\lambda_i-\lambda_j)P_iP_j=0$. Hence $P_iP_j=0$ when $i\ne j$.
Multiplying the identity decomposition by $P_i$ gives $P_i^2=P_i$.
We obtain

$$
W=kP_0+(n-3)P_+-3P_-.
$$

## Images and uniqueness

From $WP_i=\lambda_i P_i$, every projected vector belongs to the
specified solution space. Conversely, suppose $Wv=\lambda_i v$.
Applying $P_j$ to the equation gives
$(\lambda_j-\lambda_i)P_jv=0$. Every component except $i$ vanishes.
Since the projectors sum to the identity, $P_iv=v$. This gives
the image equality. Applying $P_i$ to any proposed decomposition
recovers its $i$th summand, giving uniqueness.

For the one-block quotient the mean projector is the identity
and both other projectors vanish. None of the arguments divides
by the dimension of a solution space.

| Lean module | Main results |
| --- | --- |
| [RationalQuotient](RationalQuotient.lean) | `weight_symmetric`, `constant_product`, `rational_square` |
| [SpectralProjectors](SpectralProjectors.lean) | `projector_sum`, `root_injective`, `projector_symmetric`, `projector_eigen` |
| [ProjectorProducts](ProjectorProducts.lean) | `projector_right`, `projector_disjoint`, `projector_idempotent`, `weight_reconstruction` |
| [QuotientEigenspaces](QuotientEigenspaces.lean) | `projector_image`, `unique_walk_split` |
| [QuotientDecomposition](QuotientDecomposition.lean) | `small_spectral`, `large_spectral` |

## Independent checks

The [Rust verifier](spectral_projectors.rs) uses the matrices
[recovered from adjacency](weighted_quotient.rs). It stores
$R_i=n^2P_i$ with integer entries. It checks symmetry, both the
identity and weight decompositions, all ordered products
$R_iR_j=\delta_{ij}n^2R_i$, and $WR_i=R_iW=\lambda_iR_i$.
It also compares the scaled traces to $n^2$ times the three
coefficients $1,r,N-1-r$ from the trace formula, where
$r=3([K^\times:D]/g-1)$ and $g$ is the copy count.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed using signed 64-bit
integers with overflow checks enabled. The product count covers
15 complete matrix products per quotient. The final column counts
individual projectors whose computed traces vanish. The order-8
and order-19 controls use weight graphs, and the remaining graphs
come from basis-image incidence.

| Field order | Matrices | Product entries | Zero traces |
| ---: | ---: | ---: | ---: |
| 5 | 24 | 32760 | 24 |
| 7 | 48 | 185640 | 32 |
| 8 | 2 | 36030 | 2 |
| 9 | 32 | 524280 | 24 |
| 19 | 10 | 1882155 | 4 |
| **Total** | **116** | **2660865** | **86** |

```text
matrix_q=19 d=1 cube=false entries=104976 fibers=324 edges=8262
spectral_q=19 d=1 g=1 size=324 traces=[1, 51, 272] products=1574640 zero_spaces=0
hist_q=19 d=1 cube=false rows=324 blocks=324 zero=272 single=51 triple=0
matrix_q=19 d=1 cube=true entries=11664 fibers=36 edges=2538
spectral_q=19 d=1 g=3 size=108 traces=[1, 15, 92] products=174960 zero_spaces=0
hist_q=19 d=1 cube=true rows=324 blocks=108 zero=60 single=45 triple=2
matrix_q=19 d=2 cube=false entries=6561 fibers=81 edges=972
spectral_q=19 d=2 g=1 size=81 traces=[1, 24, 56] products=98415 zero_spaces=0
hist_q=19 d=2 cube=false rows=324 blocks=81 zero=56 single=24 triple=0
matrix_q=19 d=2 cube=true entries=729 fibers=9 edges=270
spectral_q=19 d=2 g=3 size=27 traces=[1, 6, 20] products=10935 zero_spaces=0
hist_q=19 d=2 cube=true rows=324 blocks=27 zero=6 single=18 triple=2
matrix_q=19 d=3 cube=false entries=1296 fibers=36 edges=270
spectral_q=19 d=3 g=1 size=36 traces=[1, 15, 20] products=19440 zero_spaces=0
hist_q=19 d=3 cube=false rows=324 blocks=36 zero=20 single=15 triple=0
matrix_q=19 d=3 cube=true entries=144 fibers=4 edges=66
spectral_q=19 d=3 g=3 size=12 traces=[1, 3, 8] products=2160 zero_spaces=0
hist_q=19 d=3 cube=true rows=324 blocks=12 zero=0 single=9 triple=2
matrix_q=19 d=6 cube=false entries=81 fibers=9 edges=27
spectral_q=19 d=6 g=1 size=9 traces=[1, 6, 2] products=1215 zero_spaces=0
hist_q=19 d=6 cube=false rows=324 blocks=9 zero=2 single=6 triple=0
matrix_q=19 d=6 cube=true entries=9 fibers=1 edges=3
spectral_q=19 d=6 g=3 size=3 traces=[1, 0, 2] products=135 zero_spaces=1
hist_q=19 d=6 cube=true rows=324 blocks=3 zero=0 single=0 triple=2
matrix_q=19 d=9 cube=false entries=16 fibers=4 edges=6
spectral_q=19 d=9 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=19 d=9 cube=false rows=324 blocks=4 zero=0 single=3 triple=0
matrix_q=19 d=18 cube=false entries=1 fibers=1 edges=0
spectral_q=19 d=18 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=19 d=18 cube=false rows=324 blocks=1 zero=0 single=0 triple=0
matrix_q=8 d=1 cube=false entries=2401 fibers=49 edges=441
spectral_q=8 d=1 g=1 size=49 traces=[1, 18, 30] products=36015 zero_spaces=0
hist_q=8 d=1 cube=false rows=49 blocks=49 zero=30 single=18 triple=0
matrix_q=8 d=7 cube=false entries=1 fibers=1 edges=0
spectral_q=8 d=7 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=8 d=7 cube=false rows=49 blocks=1 zero=0 single=0 triple=0
equitable_q=8 partitions=2 vertex_block_checks=2450 exceptional=0
weight_control Q=8 vertices=49 graph_autos=1764 partitions=2
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
spectral_q=5 d=1 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
spectral_q=5 d=2 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
spectral_q=5 d=4 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
spectral_q=5 d=1 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
spectral_q=5 d=2 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
spectral_q=5 d=4 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
spectral_q=5 d=1 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
spectral_q=5 d=2 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
spectral_q=5 d=4 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
spectral_q=5 d=1 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
spectral_q=5 d=2 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
spectral_q=5 d=4 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
spectral_q=5 d=1 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
spectral_q=5 d=2 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
spectral_q=5 d=4 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
spectral_q=5 d=1 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
spectral_q=5 d=2 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
spectral_q=5 d=4 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
spectral_q=5 d=1 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
spectral_q=5 d=2 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
spectral_q=5 d=4 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
spectral_q=5 d=1 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
spectral_q=5 d=2 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
spectral_q=5 d=4 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384 graph_autos=1536 translations=128 stabilizers=96 conjugations=1536 partitions=24 exceptional_parts=0
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
spectral_q=7 d=1 g=1 size=36 traces=[1, 15, 20] products=19440 zero_spaces=0
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
spectral_q=7 d=1 g=3 size=12 traces=[1, 3, 8] products=2160 zero_spaces=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
spectral_q=7 d=2 g=1 size=9 traces=[1, 6, 2] products=1215 zero_spaces=0
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
spectral_q=7 d=2 g=3 size=3 traces=[1, 0, 2] products=135 zero_spaces=1
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
spectral_q=7 d=3 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
spectral_q=7 d=6 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
spectral_q=7 d=1 g=1 size=36 traces=[1, 15, 20] products=19440 zero_spaces=0
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
spectral_q=7 d=1 g=3 size=12 traces=[1, 3, 8] products=2160 zero_spaces=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
spectral_q=7 d=2 g=1 size=9 traces=[1, 6, 2] products=1215 zero_spaces=0
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
spectral_q=7 d=2 g=3 size=3 traces=[1, 0, 2] products=135 zero_spaces=1
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
spectral_q=7 d=3 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
spectral_q=7 d=6 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
spectral_q=7 d=1 g=1 size=36 traces=[1, 15, 20] products=19440 zero_spaces=0
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
spectral_q=7 d=1 g=3 size=12 traces=[1, 3, 8] products=2160 zero_spaces=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
spectral_q=7 d=2 g=1 size=9 traces=[1, 6, 2] products=1215 zero_spaces=0
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
spectral_q=7 d=2 g=3 size=3 traces=[1, 0, 2] products=135 zero_spaces=1
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
spectral_q=7 d=3 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
spectral_q=7 d=6 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
spectral_q=7 d=1 g=1 size=36 traces=[1, 15, 20] products=19440 zero_spaces=0
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
spectral_q=7 d=1 g=3 size=12 traces=[1, 3, 8] products=2160 zero_spaces=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
spectral_q=7 d=2 g=1 size=9 traces=[1, 6, 2] products=1215 zero_spaces=0
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
spectral_q=7 d=2 g=3 size=3 traces=[1, 0, 2] products=135 zero_spaces=1
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
spectral_q=7 d=3 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
spectral_q=7 d=6 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
spectral_q=7 d=1 g=1 size=36 traces=[1, 15, 20] products=19440 zero_spaces=0
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
spectral_q=7 d=1 g=3 size=12 traces=[1, 3, 8] products=2160 zero_spaces=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
spectral_q=7 d=2 g=1 size=9 traces=[1, 6, 2] products=1215 zero_spaces=0
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
spectral_q=7 d=2 g=3 size=3 traces=[1, 0, 2] products=135 zero_spaces=1
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
spectral_q=7 d=3 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
spectral_q=7 d=6 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
spectral_q=7 d=1 g=1 size=36 traces=[1, 15, 20] products=19440 zero_spaces=0
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
spectral_q=7 d=1 g=3 size=12 traces=[1, 3, 8] products=2160 zero_spaces=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
spectral_q=7 d=2 g=1 size=9 traces=[1, 6, 2] products=1215 zero_spaces=0
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
spectral_q=7 d=2 g=3 size=3 traces=[1, 0, 2] products=135 zero_spaces=1
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
spectral_q=7 d=3 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
spectral_q=7 d=6 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
spectral_q=7 d=1 g=1 size=36 traces=[1, 15, 20] products=19440 zero_spaces=0
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
spectral_q=7 d=1 g=3 size=12 traces=[1, 3, 8] products=2160 zero_spaces=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
spectral_q=7 d=2 g=1 size=9 traces=[1, 6, 2] products=1215 zero_spaces=0
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
spectral_q=7 d=2 g=3 size=3 traces=[1, 0, 2] products=135 zero_spaces=1
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
spectral_q=7 d=3 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
spectral_q=7 d=6 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
spectral_q=7 d=1 g=1 size=36 traces=[1, 15, 20] products=19440 zero_spaces=0
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
spectral_q=7 d=1 g=3 size=12 traces=[1, 3, 8] products=2160 zero_spaces=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
spectral_q=7 d=2 g=1 size=9 traces=[1, 6, 2] products=1215 zero_spaces=0
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
spectral_q=7 d=2 g=3 size=3 traces=[1, 0, 2] products=135 zero_spaces=1
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
spectral_q=7 d=3 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
spectral_q=7 d=6 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296 graph_autos=3456 translations=288 stabilizers=96 conjugations=3456 partitions=48 exceptional_parts=16
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
spectral_q=9 d=1 g=1 size=64 traces=[1, 21, 42] products=61440 zero_spaces=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
spectral_q=9 d=2 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
spectral_q=9 d=4 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
spectral_q=9 d=8 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
spectral_q=9 d=1 g=1 size=64 traces=[1, 21, 42] products=61440 zero_spaces=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
spectral_q=9 d=2 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
spectral_q=9 d=4 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
spectral_q=9 d=8 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
spectral_q=9 d=1 g=1 size=64 traces=[1, 21, 42] products=61440 zero_spaces=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
spectral_q=9 d=2 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
spectral_q=9 d=4 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
spectral_q=9 d=8 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
spectral_q=9 d=1 g=1 size=64 traces=[1, 21, 42] products=61440 zero_spaces=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
spectral_q=9 d=2 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
spectral_q=9 d=4 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
spectral_q=9 d=8 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
spectral_q=9 d=1 g=1 size=64 traces=[1, 21, 42] products=61440 zero_spaces=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
spectral_q=9 d=2 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
spectral_q=9 d=4 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
spectral_q=9 d=8 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
spectral_q=9 d=1 g=1 size=64 traces=[1, 21, 42] products=61440 zero_spaces=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
spectral_q=9 d=2 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
spectral_q=9 d=4 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
spectral_q=9 d=8 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
spectral_q=9 d=1 g=1 size=64 traces=[1, 21, 42] products=61440 zero_spaces=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
spectral_q=9 d=2 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
spectral_q=9 d=4 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
spectral_q=9 d=8 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
spectral_q=9 d=1 g=1 size=64 traces=[1, 21, 42] products=61440 zero_spaces=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
spectral_q=9 d=2 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
spectral_q=9 d=4 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
spectral_q=9 d=8 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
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
sha256sum RationalQuotient.lean SpectralProjectors.lean ProjectorProducts.lean QuotientEigenspaces.lean QuotientDecomposition.lean spectral_projectors.rs WalkTraces.lean QuotientSquare.lean QuotientSupport.lean
rustc -O -C overflow-checks=yes --edition 2021 -D warnings spectral_projectors.rs -o "$build/spectral_projectors"
"$build/spectral_projectors"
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
    QuotientWalks TwoStepPaths QuotientSquare WalkRecurrence \
    ScalarWalkFormula WalkEntries TraceSizes WalkTraces \
    RationalQuotient SpectralProjectors ProjectorProducts QuotientEigenspaces QuotientDecomposition
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v RationalQuotient SpectralProjectors ProjectorProducts QuotientEigenspaces QuotientDecomposition
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
505dcfdea05a881e54f84d81befb8f831c7971e9412f8b86d072ac38b049850a  RationalQuotient.lean
7dcc5f15fd3b76d68c8f769899edd93027993ac2a48d6c457e0b0ac46c5c27d2  SpectralProjectors.lean
0e851e5da20f48067ccdc4f662ddd6c041aa1134938065462e93d7d02e7e38a1  ProjectorProducts.lean
7fe595661ba307502689e67f84c2e9da544be0fe5487e01c734a58f3b2898a99  QuotientEigenspaces.lean
11ca8bcb2026cc88ffc656395103c13bd6261ed6a14ca3da593e81d632ccb670  QuotientDecomposition.lean
44b59434ed43148215158ebb96a0f9612be981fdefab34cede265e2b41778ff6  spectral_projectors.rs
29f2b7657eaf72b297c89e7b3509155141f9d1cf46375de9dfe04cb27d414745  WalkTraces.lean
935a6b99793d0004f2ef4c8102a0aaf347859368f5e839d1d54c0c2bd4e62edd  QuotientSquare.lean
3813d48a04273c363c2156459b43a161cdca52d6c9a180637953d44b6c4b9e8c  QuotientSupport.lean

'ChebyshevLocal.Effective.model_symmetric' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.weight_symmetric' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.constant_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.rational_square' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projector_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.valency_rat' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.root_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projector_symmetric' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.mean_eigen' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.plus_eigen' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projector_eigen' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projector_right' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projector_disjoint' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projector_idempotent' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.weight_reconstruction' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.split_vector' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.into_walk_space' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.kill_other_space' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fix_walk_space' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projector_image' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unique_walk_split' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.spectral_decomposition' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_spectral' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_spectral' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying QuotientDecomposition
replaying QuotientEigenspaces
replaying ProjectorProducts
replaying SpectralProjectors
replaying RationalQuotient
```

</details>
