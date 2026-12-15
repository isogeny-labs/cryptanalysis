# Eigenspace dimensions of the weighted quotient

Let $K$ have finite order $Q\ge5$, with a three-cycle $h$ conjugate to
its inverse in $H\le S_4$. Put $n=Q-1$ and $k=3(n-1)$. Choose
$D\le K^\times$ of order $d$ and index $L=n/d$. For $U=A_D$ put
$g=1$, and for $U=B_D$ put $g=\gcd(L,3)$. Each block has size
$m=gd^2$. The [quotient matrix](WeightedQuotient.md) $W$ has order
$N=n^2/m$. Write $q=L/g$, so $N=gq^2$.

## Dimensions and vanishing

For each rational scalar $\lambda$ below, take the solution space
of $Wv=\lambda v$ over $\mathbb Q$. The [spectral projectors](QuotientSpectrum.md)
give the following exact dimensions.

| Scalar | Projector trace and dimension | When the space is zero |
| --- | ---: | --- |
| $k$ | $1$ | Never |
| $n-3$ | $r=3(q-1)$ | $q=1$ |
| $-3$ | $N-1-r$ | $g=1$ and $q\in\{1,2\}$ |

Thus a scalar listed in the decomposition need not occur as an
eigenvalue. For a one-block partition both nonconstant spaces
vanish. When $q=1$ and $g=3$, only the plus space vanishes.
When $q=2$ and $g=1$, only the minus space vanishes.

## Trace calculation

Let $J$ be the all-ones matrix. Its trace is $N$, and every diagonal
entry of $W$ is $3(d-1)$. The constant projector $P_0=mJ/n^2$ has
trace $Nm/n^2=1$. The plus projector has trace

$$
\operatorname{tr}(P_+)
=\frac{\operatorname{tr}(W)+3N}{n}-3\operatorname{tr}(P_0)
=\frac{3Nd}{n}-3=3(q-1),
$$

where $Nd=nq$. Subtract both traces from $N$ to obtain
$\operatorname{tr}(P_-)$.

The Lean submodule `walkSpace` is the kernel of $W-\lambda I$.
For each projector, the [image and fixed-vector properties](QuotientEigenspaces.lean)
supply the two hypotheses of Mathlib's `LinearMap.IsProj`.
The trace of that endomorphism equals the dimension of the submodule,
and the trace in the coordinate basis equals the matrix trace.

For the last row, factor the dimension as

$$
N-1-r=(g-1)q^2+(q-1)(q-2).
$$

Both terms are nonnegative for positive integers $q,g$.
The first vanishes exactly when $g=1$. The second vanishes exactly
at the two smallest possible indices. The Lean proof checks these
indices directly and uses a strict quadratic bound for larger ones.

| Lean module | Main results |
| --- | --- |
| [WalkSpaceDimension](WalkSpaceDimension.lean) | `walk_is_projection`, `walkSpace_finrank` |
| [ProjectorTraces](ProjectorTraces.lean) | `mean_trace`, `plus_trace`, `minus_trace` |
| [WalkMultiplicities](WalkMultiplicities.lean) | `constant_dimension`, `plus_dimension`, `minus_dimension`, `plus_space_zero`, `minus_space_zero` |
| [QuotientDimensions](QuotientDimensions.lean) | `small_dimensions`, `large_dimensions` |

## Independent rank certificates

[pcc:unverified] The [Rust verifier](eigenspace_ranks.rs) extends the
[projector product tests](spectral_projectors.rs). For each scalar
it constructs the integer matrices $A=W-\lambda I$ and $B=n^2P$.
It verifies $AB=0$ by exact multiplication. Thus the image of $B$
lies in the kernel of $A$ over the rationals, giving the upper bound
$\operatorname{rank}A+\operatorname{rank}B\le N$.

[pcc:unverified] Separately, Gaussian elimination modulo 101 gives
lower bounds $a,b$ for the two rational ranks. Each nonzero minor
modulo the prime is a nonzero integer minor. The verifier requires
$a+b=N$, forcing both lower bounds to be exact. Neither bound
uses the predicted dimensions. Only after this equality holds does
the verifier compare $b$ and $N-a$ to the trace formula. Each
`rank_q` line prints the three pairs $(a,b)$ in table order.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed on 348 complementary
pairs, certifying 696 rational ranks. The exact products use signed
64-bit arithmetic with overflow checks. The order-8 and order-19
controls use direct weight graphs. The others use basis-image incidence.

| Field order | Matrices | Rank pairs | Zero plus spaces | Zero minus spaces |
| ---: | ---: | ---: | ---: | ---: |
| 5 | 24 | 72 | 8 | 16 |
| 7 | 48 | 144 | 16 | 16 |
| 8 | 2 | 6 | 1 | 1 |
| 9 | 32 | 96 | 8 | 16 |
| 19 | 10 | 30 | 2 | 2 |
| **Total** | **116** | **348** | **35** | **51** |

[pcc:unverified] For $Q=19$, $d=2$ and $U=B_D$ the matrix has
order 27. The rank pairs are $(26,1)$, $(21,6)$ and $(7,20)$.
The dimensions sum to 27.

```text
matrix_q=19 d=1 cube=false entries=104976 fibers=324 edges=8262
rank_q=19 d=1 g=1 size=324 pairs=[(323, 1), (273, 51), (52, 272)]
spectral_q=19 d=1 g=1 size=324 traces=[1, 51, 272] products=1574640 zero_spaces=0
hist_q=19 d=1 cube=false rows=324 blocks=324 zero=272 single=51 triple=0
matrix_q=19 d=1 cube=true entries=11664 fibers=36 edges=2538
rank_q=19 d=1 g=3 size=108 pairs=[(107, 1), (93, 15), (16, 92)]
spectral_q=19 d=1 g=3 size=108 traces=[1, 15, 92] products=174960 zero_spaces=0
hist_q=19 d=1 cube=true rows=324 blocks=108 zero=60 single=45 triple=2
matrix_q=19 d=2 cube=false entries=6561 fibers=81 edges=972
rank_q=19 d=2 g=1 size=81 pairs=[(80, 1), (57, 24), (25, 56)]
spectral_q=19 d=2 g=1 size=81 traces=[1, 24, 56] products=98415 zero_spaces=0
hist_q=19 d=2 cube=false rows=324 blocks=81 zero=56 single=24 triple=0
matrix_q=19 d=2 cube=true entries=729 fibers=9 edges=270
rank_q=19 d=2 g=3 size=27 pairs=[(26, 1), (21, 6), (7, 20)]
spectral_q=19 d=2 g=3 size=27 traces=[1, 6, 20] products=10935 zero_spaces=0
hist_q=19 d=2 cube=true rows=324 blocks=27 zero=6 single=18 triple=2
matrix_q=19 d=3 cube=false entries=1296 fibers=36 edges=270
rank_q=19 d=3 g=1 size=36 pairs=[(35, 1), (21, 15), (16, 20)]
spectral_q=19 d=3 g=1 size=36 traces=[1, 15, 20] products=19440 zero_spaces=0
hist_q=19 d=3 cube=false rows=324 blocks=36 zero=20 single=15 triple=0
matrix_q=19 d=3 cube=true entries=144 fibers=4 edges=66
rank_q=19 d=3 g=3 size=12 pairs=[(11, 1), (9, 3), (4, 8)]
spectral_q=19 d=3 g=3 size=12 traces=[1, 3, 8] products=2160 zero_spaces=0
hist_q=19 d=3 cube=true rows=324 blocks=12 zero=0 single=9 triple=2
matrix_q=19 d=6 cube=false entries=81 fibers=9 edges=27
rank_q=19 d=6 g=1 size=9 pairs=[(8, 1), (3, 6), (7, 2)]
spectral_q=19 d=6 g=1 size=9 traces=[1, 6, 2] products=1215 zero_spaces=0
hist_q=19 d=6 cube=false rows=324 blocks=9 zero=2 single=6 triple=0
matrix_q=19 d=6 cube=true entries=9 fibers=1 edges=3
rank_q=19 d=6 g=3 size=3 pairs=[(2, 1), (3, 0), (1, 2)]
spectral_q=19 d=6 g=3 size=3 traces=[1, 0, 2] products=135 zero_spaces=1
hist_q=19 d=6 cube=true rows=324 blocks=3 zero=0 single=0 triple=2
matrix_q=19 d=9 cube=false entries=16 fibers=4 edges=6
rank_q=19 d=9 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=19 d=9 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=19 d=9 cube=false rows=324 blocks=4 zero=0 single=3 triple=0
matrix_q=19 d=18 cube=false entries=1 fibers=1 edges=0
rank_q=19 d=18 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=19 d=18 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=19 d=18 cube=false rows=324 blocks=1 zero=0 single=0 triple=0
matrix_q=8 d=1 cube=false entries=2401 fibers=49 edges=441
rank_q=8 d=1 g=1 size=49 pairs=[(48, 1), (31, 18), (19, 30)]
spectral_q=8 d=1 g=1 size=49 traces=[1, 18, 30] products=36015 zero_spaces=0
hist_q=8 d=1 cube=false rows=49 blocks=49 zero=30 single=18 triple=0
matrix_q=8 d=7 cube=false entries=1 fibers=1 edges=0
rank_q=8 d=7 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=8 d=7 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=8 d=7 cube=false rows=49 blocks=1 zero=0 single=0 triple=0
equitable_q=8 partitions=2 vertex_block_checks=2450 exceptional=0
weight_control Q=8 vertices=49 graph_autos=1764 partitions=2
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
rank_q=5 d=1 g=1 size=16 pairs=[(15, 1), (7, 9), (10, 6)]
spectral_q=5 d=1 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
rank_q=5 d=2 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=5 d=2 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
rank_q=5 d=4 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=5 d=4 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
rank_q=5 d=1 g=1 size=16 pairs=[(15, 1), (7, 9), (10, 6)]
spectral_q=5 d=1 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
rank_q=5 d=2 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=5 d=2 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
rank_q=5 d=4 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=5 d=4 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
rank_q=5 d=1 g=1 size=16 pairs=[(15, 1), (7, 9), (10, 6)]
spectral_q=5 d=1 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
rank_q=5 d=2 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=5 d=2 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
rank_q=5 d=4 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=5 d=4 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
rank_q=5 d=1 g=1 size=16 pairs=[(15, 1), (7, 9), (10, 6)]
spectral_q=5 d=1 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
rank_q=5 d=2 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=5 d=2 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
rank_q=5 d=4 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=5 d=4 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
rank_q=5 d=1 g=1 size=16 pairs=[(15, 1), (7, 9), (10, 6)]
spectral_q=5 d=1 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
rank_q=5 d=2 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=5 d=2 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
rank_q=5 d=4 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=5 d=4 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
rank_q=5 d=1 g=1 size=16 pairs=[(15, 1), (7, 9), (10, 6)]
spectral_q=5 d=1 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
rank_q=5 d=2 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=5 d=2 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
rank_q=5 d=4 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=5 d=4 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
rank_q=5 d=1 g=1 size=16 pairs=[(15, 1), (7, 9), (10, 6)]
spectral_q=5 d=1 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
rank_q=5 d=2 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=5 d=2 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
rank_q=5 d=4 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=5 d=4 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
rank_q=5 d=1 g=1 size=16 pairs=[(15, 1), (7, 9), (10, 6)]
spectral_q=5 d=1 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
rank_q=5 d=2 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=5 d=2 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
rank_q=5 d=4 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=5 d=4 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384 graph_autos=1536 translations=128 stabilizers=96 conjugations=1536 partitions=24 exceptional_parts=0
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
rank_q=7 d=1 g=1 size=36 pairs=[(35, 1), (21, 15), (16, 20)]
spectral_q=7 d=1 g=1 size=36 traces=[1, 15, 20] products=19440 zero_spaces=0
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
rank_q=7 d=1 g=3 size=12 pairs=[(11, 1), (9, 3), (4, 8)]
spectral_q=7 d=1 g=3 size=12 traces=[1, 3, 8] products=2160 zero_spaces=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
rank_q=7 d=2 g=1 size=9 pairs=[(8, 1), (3, 6), (7, 2)]
spectral_q=7 d=2 g=1 size=9 traces=[1, 6, 2] products=1215 zero_spaces=0
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
rank_q=7 d=2 g=3 size=3 pairs=[(2, 1), (3, 0), (1, 2)]
spectral_q=7 d=2 g=3 size=3 traces=[1, 0, 2] products=135 zero_spaces=1
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
rank_q=7 d=3 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=7 d=3 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
rank_q=7 d=6 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=7 d=6 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
rank_q=7 d=1 g=1 size=36 pairs=[(35, 1), (21, 15), (16, 20)]
spectral_q=7 d=1 g=1 size=36 traces=[1, 15, 20] products=19440 zero_spaces=0
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
rank_q=7 d=1 g=3 size=12 pairs=[(11, 1), (9, 3), (4, 8)]
spectral_q=7 d=1 g=3 size=12 traces=[1, 3, 8] products=2160 zero_spaces=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
rank_q=7 d=2 g=1 size=9 pairs=[(8, 1), (3, 6), (7, 2)]
spectral_q=7 d=2 g=1 size=9 traces=[1, 6, 2] products=1215 zero_spaces=0
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
rank_q=7 d=2 g=3 size=3 pairs=[(2, 1), (3, 0), (1, 2)]
spectral_q=7 d=2 g=3 size=3 traces=[1, 0, 2] products=135 zero_spaces=1
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
rank_q=7 d=3 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=7 d=3 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
rank_q=7 d=6 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=7 d=6 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
rank_q=7 d=1 g=1 size=36 pairs=[(35, 1), (21, 15), (16, 20)]
spectral_q=7 d=1 g=1 size=36 traces=[1, 15, 20] products=19440 zero_spaces=0
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
rank_q=7 d=1 g=3 size=12 pairs=[(11, 1), (9, 3), (4, 8)]
spectral_q=7 d=1 g=3 size=12 traces=[1, 3, 8] products=2160 zero_spaces=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
rank_q=7 d=2 g=1 size=9 pairs=[(8, 1), (3, 6), (7, 2)]
spectral_q=7 d=2 g=1 size=9 traces=[1, 6, 2] products=1215 zero_spaces=0
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
rank_q=7 d=2 g=3 size=3 pairs=[(2, 1), (3, 0), (1, 2)]
spectral_q=7 d=2 g=3 size=3 traces=[1, 0, 2] products=135 zero_spaces=1
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
rank_q=7 d=3 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=7 d=3 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
rank_q=7 d=6 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=7 d=6 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
rank_q=7 d=1 g=1 size=36 pairs=[(35, 1), (21, 15), (16, 20)]
spectral_q=7 d=1 g=1 size=36 traces=[1, 15, 20] products=19440 zero_spaces=0
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
rank_q=7 d=1 g=3 size=12 pairs=[(11, 1), (9, 3), (4, 8)]
spectral_q=7 d=1 g=3 size=12 traces=[1, 3, 8] products=2160 zero_spaces=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
rank_q=7 d=2 g=1 size=9 pairs=[(8, 1), (3, 6), (7, 2)]
spectral_q=7 d=2 g=1 size=9 traces=[1, 6, 2] products=1215 zero_spaces=0
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
rank_q=7 d=2 g=3 size=3 pairs=[(2, 1), (3, 0), (1, 2)]
spectral_q=7 d=2 g=3 size=3 traces=[1, 0, 2] products=135 zero_spaces=1
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
rank_q=7 d=3 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=7 d=3 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
rank_q=7 d=6 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=7 d=6 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
rank_q=7 d=1 g=1 size=36 pairs=[(35, 1), (21, 15), (16, 20)]
spectral_q=7 d=1 g=1 size=36 traces=[1, 15, 20] products=19440 zero_spaces=0
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
rank_q=7 d=1 g=3 size=12 pairs=[(11, 1), (9, 3), (4, 8)]
spectral_q=7 d=1 g=3 size=12 traces=[1, 3, 8] products=2160 zero_spaces=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
rank_q=7 d=2 g=1 size=9 pairs=[(8, 1), (3, 6), (7, 2)]
spectral_q=7 d=2 g=1 size=9 traces=[1, 6, 2] products=1215 zero_spaces=0
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
rank_q=7 d=2 g=3 size=3 pairs=[(2, 1), (3, 0), (1, 2)]
spectral_q=7 d=2 g=3 size=3 traces=[1, 0, 2] products=135 zero_spaces=1
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
rank_q=7 d=3 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=7 d=3 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
rank_q=7 d=6 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=7 d=6 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
rank_q=7 d=1 g=1 size=36 pairs=[(35, 1), (21, 15), (16, 20)]
spectral_q=7 d=1 g=1 size=36 traces=[1, 15, 20] products=19440 zero_spaces=0
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
rank_q=7 d=1 g=3 size=12 pairs=[(11, 1), (9, 3), (4, 8)]
spectral_q=7 d=1 g=3 size=12 traces=[1, 3, 8] products=2160 zero_spaces=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
rank_q=7 d=2 g=1 size=9 pairs=[(8, 1), (3, 6), (7, 2)]
spectral_q=7 d=2 g=1 size=9 traces=[1, 6, 2] products=1215 zero_spaces=0
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
rank_q=7 d=2 g=3 size=3 pairs=[(2, 1), (3, 0), (1, 2)]
spectral_q=7 d=2 g=3 size=3 traces=[1, 0, 2] products=135 zero_spaces=1
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
rank_q=7 d=3 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=7 d=3 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
rank_q=7 d=6 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=7 d=6 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
rank_q=7 d=1 g=1 size=36 pairs=[(35, 1), (21, 15), (16, 20)]
spectral_q=7 d=1 g=1 size=36 traces=[1, 15, 20] products=19440 zero_spaces=0
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
rank_q=7 d=1 g=3 size=12 pairs=[(11, 1), (9, 3), (4, 8)]
spectral_q=7 d=1 g=3 size=12 traces=[1, 3, 8] products=2160 zero_spaces=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
rank_q=7 d=2 g=1 size=9 pairs=[(8, 1), (3, 6), (7, 2)]
spectral_q=7 d=2 g=1 size=9 traces=[1, 6, 2] products=1215 zero_spaces=0
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
rank_q=7 d=2 g=3 size=3 pairs=[(2, 1), (3, 0), (1, 2)]
spectral_q=7 d=2 g=3 size=3 traces=[1, 0, 2] products=135 zero_spaces=1
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
rank_q=7 d=3 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=7 d=3 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
rank_q=7 d=6 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=7 d=6 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
rank_q=7 d=1 g=1 size=36 pairs=[(35, 1), (21, 15), (16, 20)]
spectral_q=7 d=1 g=1 size=36 traces=[1, 15, 20] products=19440 zero_spaces=0
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
rank_q=7 d=1 g=3 size=12 pairs=[(11, 1), (9, 3), (4, 8)]
spectral_q=7 d=1 g=3 size=12 traces=[1, 3, 8] products=2160 zero_spaces=0
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
rank_q=7 d=2 g=1 size=9 pairs=[(8, 1), (3, 6), (7, 2)]
spectral_q=7 d=2 g=1 size=9 traces=[1, 6, 2] products=1215 zero_spaces=0
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
rank_q=7 d=2 g=3 size=3 pairs=[(2, 1), (3, 0), (1, 2)]
spectral_q=7 d=2 g=3 size=3 traces=[1, 0, 2] products=135 zero_spaces=1
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
rank_q=7 d=3 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=7 d=3 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
rank_q=7 d=6 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=7 d=6 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296 graph_autos=3456 translations=288 stabilizers=96 conjugations=3456 partitions=48 exceptional_parts=16
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
rank_q=9 d=1 g=1 size=64 pairs=[(63, 1), (43, 21), (22, 42)]
spectral_q=9 d=1 g=1 size=64 traces=[1, 21, 42] products=61440 zero_spaces=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
rank_q=9 d=2 g=1 size=16 pairs=[(15, 1), (7, 9), (10, 6)]
spectral_q=9 d=2 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
rank_q=9 d=4 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=9 d=4 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
rank_q=9 d=8 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=9 d=8 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
rank_q=9 d=1 g=1 size=64 pairs=[(63, 1), (43, 21), (22, 42)]
spectral_q=9 d=1 g=1 size=64 traces=[1, 21, 42] products=61440 zero_spaces=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
rank_q=9 d=2 g=1 size=16 pairs=[(15, 1), (7, 9), (10, 6)]
spectral_q=9 d=2 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
rank_q=9 d=4 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=9 d=4 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
rank_q=9 d=8 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=9 d=8 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
rank_q=9 d=1 g=1 size=64 pairs=[(63, 1), (43, 21), (22, 42)]
spectral_q=9 d=1 g=1 size=64 traces=[1, 21, 42] products=61440 zero_spaces=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
rank_q=9 d=2 g=1 size=16 pairs=[(15, 1), (7, 9), (10, 6)]
spectral_q=9 d=2 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
rank_q=9 d=4 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=9 d=4 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
rank_q=9 d=8 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=9 d=8 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
rank_q=9 d=1 g=1 size=64 pairs=[(63, 1), (43, 21), (22, 42)]
spectral_q=9 d=1 g=1 size=64 traces=[1, 21, 42] products=61440 zero_spaces=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
rank_q=9 d=2 g=1 size=16 pairs=[(15, 1), (7, 9), (10, 6)]
spectral_q=9 d=2 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
rank_q=9 d=4 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=9 d=4 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
rank_q=9 d=8 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=9 d=8 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
rank_q=9 d=1 g=1 size=64 pairs=[(63, 1), (43, 21), (22, 42)]
spectral_q=9 d=1 g=1 size=64 traces=[1, 21, 42] products=61440 zero_spaces=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
rank_q=9 d=2 g=1 size=16 pairs=[(15, 1), (7, 9), (10, 6)]
spectral_q=9 d=2 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
rank_q=9 d=4 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=9 d=4 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
rank_q=9 d=8 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=9 d=8 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
rank_q=9 d=1 g=1 size=64 pairs=[(63, 1), (43, 21), (22, 42)]
spectral_q=9 d=1 g=1 size=64 traces=[1, 21, 42] products=61440 zero_spaces=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
rank_q=9 d=2 g=1 size=16 pairs=[(15, 1), (7, 9), (10, 6)]
spectral_q=9 d=2 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
rank_q=9 d=4 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=9 d=4 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
rank_q=9 d=8 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=9 d=8 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
rank_q=9 d=1 g=1 size=64 pairs=[(63, 1), (43, 21), (22, 42)]
spectral_q=9 d=1 g=1 size=64 traces=[1, 21, 42] products=61440 zero_spaces=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
rank_q=9 d=2 g=1 size=16 pairs=[(15, 1), (7, 9), (10, 6)]
spectral_q=9 d=2 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
rank_q=9 d=4 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=9 d=4 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
rank_q=9 d=8 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
spectral_q=9 d=8 g=1 size=1 traces=[1, 0, 0] products=15 zero_spaces=2
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
rank_q=9 d=1 g=1 size=64 pairs=[(63, 1), (43, 21), (22, 42)]
spectral_q=9 d=1 g=1 size=64 traces=[1, 21, 42] products=61440 zero_spaces=0
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
rank_q=9 d=2 g=1 size=16 pairs=[(15, 1), (7, 9), (10, 6)]
spectral_q=9 d=2 g=1 size=16 traces=[1, 9, 6] products=3840 zero_spaces=0
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
rank_q=9 d=4 g=1 size=4 pairs=[(3, 1), (1, 3), (4, 0)]
spectral_q=9 d=4 g=1 size=4 traces=[1, 3, 0] products=240 zero_spaces=1
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
rank_q=9 d=8 g=1 size=1 pairs=[(0, 1), (1, 0), (1, 0)]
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
sha256sum WalkSpaceDimension.lean ProjectorTraces.lean WalkMultiplicities.lean QuotientDimensions.lean eigenspace_ranks.rs QuotientEigenspaces.lean TraceSizes.lean SpectralProjectors.lean
rustc -O -C overflow-checks=yes --edition 2021 -D warnings eigenspace_ranks.rs -o "$build/eigenspace_ranks"
"$build/eigenspace_ranks"
cd "$MATHLIB_PROJECT"
lake build Mathlib.GroupTheory.SemidirectProduct Mathlib.GroupTheory.SpecificGroups.Dihedral Mathlib.GroupTheory.IndexNormal Mathlib.LinearAlgebra.Trace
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
    RationalQuotient SpectralProjectors ProjectorProducts QuotientEigenspaces QuotientDecomposition \
    WalkSpaceDimension ProjectorTraces WalkMultiplicities QuotientDimensions
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v WalkSpaceDimension ProjectorTraces WalkMultiplicities QuotientDimensions
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
4ad549462165f8f706499e93b43599f4e9107a2ecaa4264027b1b8ca1c8ef36e  WalkSpaceDimension.lean
884d0d0034a2adde78ffb5840f5e6d8c2e698339020704ea232840e89fa33be5  ProjectorTraces.lean
e1df0ef369fe08826cb235cc7f33ce6e53390a9d43828f3387e034b9ebe76b2e  WalkMultiplicities.lean
e7193010c9596979e6953d59251876515d197771312e716a66a25e9f863464a3  QuotientDimensions.lean
c74c8b70eb67b78bd4b2a7728d0d26eb1b2645dd10795f13850f7bb7faf523a7  eigenspace_ranks.rs
7fe595661ba307502689e67f84c2e9da544be0fe5487e01c734a58f3b2898a99  QuotientEigenspaces.lean
099b07586d64c1b82fd3e153df7ef3569d234bfde621f72bfb0617e95923e2f4  TraceSizes.lean
7dcc5f15fd3b76d68c8f769899edd93027993ac2a48d6c457e0b0ac46c5c27d2  SpectralProjectors.lean

'ChebyshevLocal.Effective.walkSpace_mem' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.walk_is_projection' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.walkSpace_finrank' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.trace_all_entries' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.trace_weight' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.mean_trace' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.plus_trace' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.minus_trace' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_index_positive' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.constant_dimension' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.plus_dimension' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.minus_dimension' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.minus_size_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.plus_space_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.minus_space_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_dimensions' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_dimensions' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_dimensions' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying QuotientDimensions
replaying WalkMultiplicities
replaying ProjectorTraces
replaying WalkSpaceDimension
```

</details>
