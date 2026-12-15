# Minimal polynomial of the weighted quotient

Let $K$ have finite order $Q\ge5$, with a three-cycle $h$ conjugate to
its inverse in $H\le S_4$. Put $n=Q-1$, $k=3(n-1)$ and take
$D\le K^\times$ of order $d$ and index $L=n/d$. Put $g=1$ for
$U=A_D$ and $g=\gcd(L,3)$ for $U=B_D$. Write $q=L/g$. The
[weighted quotient](WeightedQuotient.md) $W$ acts on rational vectors
indexed by the $N=gq^2$ blocks.

**The minimal polynomial is the product of the distinct factors
$X-\lambda$ for the scalars in the middle column.** A polynomial
$p\in\mathbb Q[X]$ satisfies $p(W)=0$ exactly when it vanishes at
each of those scalars.

| Parameters | Scalars | Degree |
| --- | --- | ---: |
| $q=1,\ g=1$ | $k$ | 1 |
| $q=1,\ g=3$ | $k,-3$ | 2 |
| $q=2,\ g=1$ | $k,n-3$ | 2 |
| $q=2,\ g=3$ | $k,n-3,-3$ | 3 |
| $q\ge3$ | $k,n-3,-3$ | 3 |

The two quadratic cases have different factors. In the first,
$W$ acts on three blocks and the $n-3$ space vanishes. In the
second there are four blocks and the $-3$ space vanishes.

## Derivation

The [spectral decomposition](QuotientSpectrum.md) expresses every
vector as the sum of its three projected components. On a vector $v$
with $Wv=\lambda v$, polynomial induction gives
$p(W)v=p(\lambda)v$. A nonzero $v$ in that space forces
$p(\lambda)=0$ whenever $p(W)=0$. Conversely, if $p$ vanishes at
each scalar with a nonzero space, then $p(W)$ kills every projected
component, including those which were zero to begin with.

The [dimensions](QuotientDimensions.md) for $k,n-3,-3$ are
$1,3(q-1),N-1-3(q-1)$ respectively. Thus $k$ always occurs.
The second space vanishes precisely at $q=1$. The last vanishes
precisely for $g=1$ and $q\in\{1,2\}$. This gives the table.

Write $S$ for the set of active modes. The scalars are pairwise
distinct since their positive differences are $2n$, $n$ and $3n$.
Every nonzero annihilator therefore has at least $|S|$ distinct
roots. The product over $S$ is monic, vanishes at those scalars and
has degree $|S|$. Lean applies `minpoly.unique` with this degree
bound to identify the product with Mathlib's minimal polynomial.

| Lean source | Results |
| --- | --- |
| [QuotientAnnihilator](QuotientAnnihilator.lean) | Polynomial action and the criterion for nonzero spaces |
| [ActiveWalkModes](ActiveWalkModes.lean) | Parameter tests, monicity, roots and the degree bound |
| [QuotientMinpoly](QuotientMinpoly.lean) | `quotient_minpoly` and `quotient_degree_cases` |
| [MinpolyFamilies](MinpolyFamilies.lean) | `annihilator_by_dimension`, `small_minpoly_law` and `large_minpoly_law` |

## Independent matrix certificates

[pcc:unverified] The [Rust check](minimal_polynomial.rs) extends the
[quotient reconstruction](weighted_quotient.rs). It flattens
$I,W,W^2$ into three rows and performs elimination modulo $101$
before choosing the proposed factors. For a proposed degree $m$,
it verifies that the first $m$ rows alone give the same $m$ pivots.
The recorded columns select an integer minor nonzero modulo $101$,
so its determinant is also nonzero over $\mathbb Q$. Thus no
nonzero polynomial of lower degree annihilates the matrix.
This lower bound uses no eigenspace dimensions. The matching upper
bound comes from multiplying the proposed factors $W-\lambda I$
over the integers and checking every entry for zero.

[pcc:unverified] In the output, `minpoly_q` denotes the field
order $Q$. The smaller index $q$ is $(Q-1)/(dg)$. Each pivot is a
zero-based row-major position, with blocks ordered by their least
local vertex index. For example, the first matrix has order 324.
Its positions 0, 1 and 19 certify independence of all three powers.

[pcc:unverified] Rust 1.78.0 and 1.100.1 produced identical output
with signed 64-bit overflow checks enabled. Orders 8 and 19 use
direct weight graphs. The other orders use basis-image incidence.
The counts include each tested partition, even when two matrices
are equal.

| Field order | Matrices | Linear | Quadratic | Cubic |
| ---: | ---: | ---: | ---: | ---: |
| 5 | 24 | 8 | 8 | 8 |
| 7 | 48 | 8 | 16 | 24 |
| 8 | 2 | 1 | 0 | 1 |
| 9 | 32 | 8 | 8 | 16 |
| 19 | 10 | 1 | 2 | 7 |
| **Total** | **116** | **26** | **34** | **56** |

<details>
<summary>Raw output including pivot positions</summary>

```text
matrix_q=19 d=1 cube=false entries=104976 fibers=324 edges=8262
minpoly_q=19 d=1 g=1 size=324 degree=3 roots=[51, 15, -3] pivots=[0, 1, 19]
hist_q=19 d=1 cube=false rows=324 blocks=324 zero=272 single=51 triple=0
matrix_q=19 d=1 cube=true entries=11664 fibers=36 edges=2538
minpoly_q=19 d=1 g=3 size=108 degree=3 roots=[51, 15, -3] pivots=[0, 1, 6]
hist_q=19 d=1 cube=true rows=324 blocks=108 zero=60 single=45 triple=2
matrix_q=19 d=2 cube=false entries=6561 fibers=81 edges=972
minpoly_q=19 d=2 g=1 size=81 degree=3 roots=[51, 15, -3] pivots=[0, 1, 10]
hist_q=19 d=2 cube=false rows=324 blocks=81 zero=56 single=24 triple=0
matrix_q=19 d=2 cube=true entries=729 fibers=9 edges=270
minpoly_q=19 d=2 g=3 size=27 degree=3 roots=[51, 15, -3] pivots=[0, 1, 6]
hist_q=19 d=2 cube=true rows=324 blocks=27 zero=6 single=18 triple=2
matrix_q=19 d=3 cube=false entries=1296 fibers=36 edges=270
minpoly_q=19 d=3 g=1 size=36 degree=3 roots=[51, 15, -3] pivots=[0, 1, 7]
hist_q=19 d=3 cube=false rows=324 blocks=36 zero=20 single=15 triple=0
matrix_q=19 d=3 cube=true entries=144 fibers=4 edges=66
minpoly_q=19 d=3 g=3 size=12 degree=3 roots=[51, 15, -3] pivots=[0, 1, 2]
hist_q=19 d=3 cube=true rows=324 blocks=12 zero=0 single=9 triple=2
matrix_q=19 d=6 cube=false entries=81 fibers=9 edges=27
minpoly_q=19 d=6 g=1 size=9 degree=3 roots=[51, 15, -3] pivots=[0, 1, 4]
hist_q=19 d=6 cube=false rows=324 blocks=9 zero=2 single=6 triple=0
matrix_q=19 d=6 cube=true entries=9 fibers=1 edges=3
minpoly_q=19 d=6 g=3 size=3 degree=2 roots=[51, -3] pivots=[0, 1]
hist_q=19 d=6 cube=true rows=324 blocks=3 zero=0 single=0 triple=2
matrix_q=19 d=9 cube=false entries=16 fibers=4 edges=6
minpoly_q=19 d=9 g=1 size=4 degree=2 roots=[51, 15] pivots=[0, 1]
hist_q=19 d=9 cube=false rows=324 blocks=4 zero=0 single=3 triple=0
matrix_q=19 d=18 cube=false entries=1 fibers=1 edges=0
minpoly_q=19 d=18 g=1 size=1 degree=1 roots=[51] pivots=[0]
hist_q=19 d=18 cube=false rows=324 blocks=1 zero=0 single=0 triple=0
matrix_q=8 d=1 cube=false entries=2401 fibers=49 edges=441
minpoly_q=8 d=1 g=1 size=49 degree=3 roots=[18, 4, -3] pivots=[0, 1, 8]
hist_q=8 d=1 cube=false rows=49 blocks=49 zero=30 single=18 triple=0
matrix_q=8 d=7 cube=false entries=1 fibers=1 edges=0
minpoly_q=8 d=7 g=1 size=1 degree=1 roots=[18] pivots=[0]
hist_q=8 d=7 cube=false rows=49 blocks=1 zero=0 single=0 triple=0
equitable_q=8 partitions=2 vertex_block_checks=2450 exceptional=0
weight_control Q=8 vertices=49 graph_autos=1764 partitions=2
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
minpoly_q=5 d=1 g=1 size=16 degree=3 roots=[9, 1, -3] pivots=[0, 1, 5]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
minpoly_q=5 d=2 g=1 size=4 degree=2 roots=[9, 1] pivots=[0, 1]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
minpoly_q=5 d=4 g=1 size=1 degree=1 roots=[9] pivots=[0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
minpoly_q=5 d=1 g=1 size=16 degree=3 roots=[9, 1, -3] pivots=[0, 1, 5]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
minpoly_q=5 d=2 g=1 size=4 degree=2 roots=[9, 1] pivots=[0, 1]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
minpoly_q=5 d=4 g=1 size=1 degree=1 roots=[9] pivots=[0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
minpoly_q=5 d=1 g=1 size=16 degree=3 roots=[9, 1, -3] pivots=[0, 1, 5]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
minpoly_q=5 d=2 g=1 size=4 degree=2 roots=[9, 1] pivots=[0, 1]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
minpoly_q=5 d=4 g=1 size=1 degree=1 roots=[9] pivots=[0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
minpoly_q=5 d=1 g=1 size=16 degree=3 roots=[9, 1, -3] pivots=[0, 1, 5]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
minpoly_q=5 d=2 g=1 size=4 degree=2 roots=[9, 1] pivots=[0, 1]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
minpoly_q=5 d=4 g=1 size=1 degree=1 roots=[9] pivots=[0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
minpoly_q=5 d=1 g=1 size=16 degree=3 roots=[9, 1, -3] pivots=[0, 1, 5]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
minpoly_q=5 d=2 g=1 size=4 degree=2 roots=[9, 1] pivots=[0, 1]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
minpoly_q=5 d=4 g=1 size=1 degree=1 roots=[9] pivots=[0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
minpoly_q=5 d=1 g=1 size=16 degree=3 roots=[9, 1, -3] pivots=[0, 1, 5]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
minpoly_q=5 d=2 g=1 size=4 degree=2 roots=[9, 1] pivots=[0, 1]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
minpoly_q=5 d=4 g=1 size=1 degree=1 roots=[9] pivots=[0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
minpoly_q=5 d=1 g=1 size=16 degree=3 roots=[9, 1, -3] pivots=[0, 1, 5]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
minpoly_q=5 d=2 g=1 size=4 degree=2 roots=[9, 1] pivots=[0, 1]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
minpoly_q=5 d=4 g=1 size=1 degree=1 roots=[9] pivots=[0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
minpoly_q=5 d=1 g=1 size=16 degree=3 roots=[9, 1, -3] pivots=[0, 1, 5]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
minpoly_q=5 d=2 g=1 size=4 degree=2 roots=[9, 1] pivots=[0, 1]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
minpoly_q=5 d=4 g=1 size=1 degree=1 roots=[9] pivots=[0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384 graph_autos=1536 translations=128 stabilizers=96 conjugations=1536 partitions=24 exceptional_parts=0
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
minpoly_q=7 d=1 g=1 size=36 degree=3 roots=[15, 3, -3] pivots=[0, 1, 7]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
minpoly_q=7 d=1 g=3 size=12 degree=3 roots=[15, 3, -3] pivots=[0, 1, 3]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
minpoly_q=7 d=2 g=1 size=9 degree=3 roots=[15, 3, -3] pivots=[0, 1, 4]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
minpoly_q=7 d=2 g=3 size=3 degree=2 roots=[15, -3] pivots=[0, 1]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
minpoly_q=7 d=3 g=1 size=4 degree=2 roots=[15, 3] pivots=[0, 1]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
minpoly_q=7 d=6 g=1 size=1 degree=1 roots=[15] pivots=[0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
minpoly_q=7 d=1 g=1 size=36 degree=3 roots=[15, 3, -3] pivots=[0, 1, 7]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
minpoly_q=7 d=1 g=3 size=12 degree=3 roots=[15, 3, -3] pivots=[0, 1, 3]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
minpoly_q=7 d=2 g=1 size=9 degree=3 roots=[15, 3, -3] pivots=[0, 1, 4]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
minpoly_q=7 d=2 g=3 size=3 degree=2 roots=[15, -3] pivots=[0, 1]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
minpoly_q=7 d=3 g=1 size=4 degree=2 roots=[15, 3] pivots=[0, 1]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
minpoly_q=7 d=6 g=1 size=1 degree=1 roots=[15] pivots=[0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
minpoly_q=7 d=1 g=1 size=36 degree=3 roots=[15, 3, -3] pivots=[0, 1, 7]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
minpoly_q=7 d=1 g=3 size=12 degree=3 roots=[15, 3, -3] pivots=[0, 1, 2]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
minpoly_q=7 d=2 g=1 size=9 degree=3 roots=[15, 3, -3] pivots=[0, 1, 4]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
minpoly_q=7 d=2 g=3 size=3 degree=2 roots=[15, -3] pivots=[0, 1]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
minpoly_q=7 d=3 g=1 size=4 degree=2 roots=[15, 3] pivots=[0, 1]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
minpoly_q=7 d=6 g=1 size=1 degree=1 roots=[15] pivots=[0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
minpoly_q=7 d=1 g=1 size=36 degree=3 roots=[15, 3, -3] pivots=[0, 1, 7]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
minpoly_q=7 d=1 g=3 size=12 degree=3 roots=[15, 3, -3] pivots=[0, 1, 2]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
minpoly_q=7 d=2 g=1 size=9 degree=3 roots=[15, 3, -3] pivots=[0, 1, 4]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
minpoly_q=7 d=2 g=3 size=3 degree=2 roots=[15, -3] pivots=[0, 1]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
minpoly_q=7 d=3 g=1 size=4 degree=2 roots=[15, 3] pivots=[0, 1]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
minpoly_q=7 d=6 g=1 size=1 degree=1 roots=[15] pivots=[0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
minpoly_q=7 d=1 g=1 size=36 degree=3 roots=[15, 3, -3] pivots=[0, 1, 7]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
minpoly_q=7 d=1 g=3 size=12 degree=3 roots=[15, 3, -3] pivots=[0, 1, 2]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
minpoly_q=7 d=2 g=1 size=9 degree=3 roots=[15, 3, -3] pivots=[0, 1, 4]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
minpoly_q=7 d=2 g=3 size=3 degree=2 roots=[15, -3] pivots=[0, 1]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
minpoly_q=7 d=3 g=1 size=4 degree=2 roots=[15, 3] pivots=[0, 1]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
minpoly_q=7 d=6 g=1 size=1 degree=1 roots=[15] pivots=[0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
minpoly_q=7 d=1 g=1 size=36 degree=3 roots=[15, 3, -3] pivots=[0, 1, 7]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
minpoly_q=7 d=1 g=3 size=12 degree=3 roots=[15, 3, -3] pivots=[0, 1, 2]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
minpoly_q=7 d=2 g=1 size=9 degree=3 roots=[15, 3, -3] pivots=[0, 1, 4]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
minpoly_q=7 d=2 g=3 size=3 degree=2 roots=[15, -3] pivots=[0, 1]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
minpoly_q=7 d=3 g=1 size=4 degree=2 roots=[15, 3] pivots=[0, 1]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
minpoly_q=7 d=6 g=1 size=1 degree=1 roots=[15] pivots=[0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
minpoly_q=7 d=1 g=1 size=36 degree=3 roots=[15, 3, -3] pivots=[0, 1, 7]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
minpoly_q=7 d=1 g=3 size=12 degree=3 roots=[15, 3, -3] pivots=[0, 1, 3]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
minpoly_q=7 d=2 g=1 size=9 degree=3 roots=[15, 3, -3] pivots=[0, 1, 4]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
minpoly_q=7 d=2 g=3 size=3 degree=2 roots=[15, -3] pivots=[0, 1]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
minpoly_q=7 d=3 g=1 size=4 degree=2 roots=[15, 3] pivots=[0, 1]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
minpoly_q=7 d=6 g=1 size=1 degree=1 roots=[15] pivots=[0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
minpoly_q=7 d=1 g=1 size=36 degree=3 roots=[15, 3, -3] pivots=[0, 1, 7]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
minpoly_q=7 d=1 g=3 size=12 degree=3 roots=[15, 3, -3] pivots=[0, 1, 3]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
minpoly_q=7 d=2 g=1 size=9 degree=3 roots=[15, 3, -3] pivots=[0, 1, 4]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
minpoly_q=7 d=2 g=3 size=3 degree=2 roots=[15, -3] pivots=[0, 1]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
minpoly_q=7 d=3 g=1 size=4 degree=2 roots=[15, 3] pivots=[0, 1]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
minpoly_q=7 d=6 g=1 size=1 degree=1 roots=[15] pivots=[0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296 graph_autos=3456 translations=288 stabilizers=96 conjugations=3456 partitions=48 exceptional_parts=16
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
minpoly_q=9 d=1 g=1 size=64 degree=3 roots=[21, 5, -3] pivots=[0, 1, 10]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
minpoly_q=9 d=2 g=1 size=16 degree=3 roots=[21, 5, -3] pivots=[0, 1, 6]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
minpoly_q=9 d=4 g=1 size=4 degree=2 roots=[21, 5] pivots=[0, 1]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
minpoly_q=9 d=8 g=1 size=1 degree=1 roots=[21] pivots=[0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
minpoly_q=9 d=1 g=1 size=64 degree=3 roots=[21, 5, -3] pivots=[0, 1, 10]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
minpoly_q=9 d=2 g=1 size=16 degree=3 roots=[21, 5, -3] pivots=[0, 1, 6]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
minpoly_q=9 d=4 g=1 size=4 degree=2 roots=[21, 5] pivots=[0, 1]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
minpoly_q=9 d=8 g=1 size=1 degree=1 roots=[21] pivots=[0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
minpoly_q=9 d=1 g=1 size=64 degree=3 roots=[21, 5, -3] pivots=[0, 1, 10]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
minpoly_q=9 d=2 g=1 size=16 degree=3 roots=[21, 5, -3] pivots=[0, 1, 6]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
minpoly_q=9 d=4 g=1 size=4 degree=2 roots=[21, 5] pivots=[0, 1]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
minpoly_q=9 d=8 g=1 size=1 degree=1 roots=[21] pivots=[0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
minpoly_q=9 d=1 g=1 size=64 degree=3 roots=[21, 5, -3] pivots=[0, 1, 10]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
minpoly_q=9 d=2 g=1 size=16 degree=3 roots=[21, 5, -3] pivots=[0, 1, 6]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
minpoly_q=9 d=4 g=1 size=4 degree=2 roots=[21, 5] pivots=[0, 1]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
minpoly_q=9 d=8 g=1 size=1 degree=1 roots=[21] pivots=[0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
minpoly_q=9 d=1 g=1 size=64 degree=3 roots=[21, 5, -3] pivots=[0, 1, 10]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
minpoly_q=9 d=2 g=1 size=16 degree=3 roots=[21, 5, -3] pivots=[0, 1, 6]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
minpoly_q=9 d=4 g=1 size=4 degree=2 roots=[21, 5] pivots=[0, 1]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
minpoly_q=9 d=8 g=1 size=1 degree=1 roots=[21] pivots=[0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
minpoly_q=9 d=1 g=1 size=64 degree=3 roots=[21, 5, -3] pivots=[0, 1, 10]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
minpoly_q=9 d=2 g=1 size=16 degree=3 roots=[21, 5, -3] pivots=[0, 1, 6]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
minpoly_q=9 d=4 g=1 size=4 degree=2 roots=[21, 5] pivots=[0, 1]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
minpoly_q=9 d=8 g=1 size=1 degree=1 roots=[21] pivots=[0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
minpoly_q=9 d=1 g=1 size=64 degree=3 roots=[21, 5, -3] pivots=[0, 1, 10]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
minpoly_q=9 d=2 g=1 size=16 degree=3 roots=[21, 5, -3] pivots=[0, 1, 6]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
minpoly_q=9 d=4 g=1 size=4 degree=2 roots=[21, 5] pivots=[0, 1]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
minpoly_q=9 d=8 g=1 size=1 degree=1 roots=[21] pivots=[0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
minpoly_q=9 d=1 g=1 size=64 degree=3 roots=[21, 5, -3] pivots=[0, 1, 10]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
minpoly_q=9 d=2 g=1 size=16 degree=3 roots=[21, 5, -3] pivots=[0, 1, 6]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
minpoly_q=9 d=4 g=1 size=4 degree=2 roots=[21, 5] pivots=[0, 1]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
minpoly_q=9 d=8 g=1 size=1 degree=1 roots=[21] pivots=[0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096 central=1280 products=7680 normalizers=512 commutators=2949120 twists=49152 pairs=3072 intermediate=8192 flags=10752 point_pairs=10752 line_pairs=10752 complements=1536 autos=12288 images=3072 kernels=2048 ambient=196608 stable=1920 classes=80 conjugates=8192 checks=3145728 same_only=10752 same_extra=5376 different_only=18432 different_extra=6144 triple_checks=333312 joint=10752 pairwise_only=3584 line_extensions=53760 exceptional=512 projections=8 singletons=0 lines=192 sign_cliques=128 max_triangles=3072 largest=192 candidates=192 false_hits=0 directions=24 line_tests=4608 block_line=3072 graph_autos=12288 translations=512 stabilizers=192 conjugations=12288 partitions=32 exceptional_parts=0
```

</details>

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
sha256sum QuotientAnnihilator.lean ActiveWalkModes.lean QuotientMinpoly.lean MinpolyFamilies.lean minimal_polynomial.rs QuotientEigenspaces.lean WalkMultiplicities.lean
rustc -O -C overflow-checks=yes --edition 2021 -D warnings minimal_polynomial.rs -o "$build/minimal_polynomial"
"$build/minimal_polynomial"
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
    WalkSpaceDimension ProjectorTraces WalkMultiplicities QuotientDimensions \
    QuotientInverse ExternalWeights InverseSigns QuotientSignLaw \
    DiagonalArithmetic InverseDiagonal PositiveTargets InverseRowCounts \
    QuotientAnnihilator ActiveWalkModes QuotientMinpoly MinpolyFamilies
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v QuotientAnnihilator ActiveWalkModes QuotientMinpoly MinpolyFamilies
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
09f844a5090af7ee35af13f22b1f9c03e3e58f503e36b8dfa4cf957e64265707  QuotientAnnihilator.lean
4ae2696ffdb71179c9ede75037a8943a814e601020ba001ccedfdeb79d8e4f13  ActiveWalkModes.lean
18a603da914b47a0e3b70b6656e4793a24524a00890583875481b8298042000c  QuotientMinpoly.lean
f85a9eca8527e860ef139583a3e729bdcc9f0782d47afcfdcd19acaa560311c1  MinpolyFamilies.lean
b1820c91b5728c1a3210bfe386f009c65741572d7b691c23c2a48ed360937b04  minimal_polynomial.rs
7fe595661ba307502689e67f84c2e9da544be0fe5487e01c734a58f3b2898a99  QuotientEigenspaces.lean
e1df0ef369fe08826cb235cc7f33ce6e53390a9d43828f3387e034b9ebe76b2e  WalkMultiplicities.lean

'ChebyshevLocal.Effective.polynomial_on_mode' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_annihilator' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.active_mode_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.active_annihilator' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.mode_product_monic' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.mode_product_degree' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.mode_product_root' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.mode_degree_bound' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_minpoly' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.active_mode_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_minpoly_degree' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_degree_cases' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.annihilator_by_dimension' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.quotient_minpoly_law' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_minpoly_law' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_minpoly_law' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying MinpolyFamilies
replaying QuotientMinpoly
replaying ActiveWalkModes
replaying QuotientAnnihilator
```

</details>
