# Signs and row counts for the entire quotient inverse

Let $K$ have finite order $Q\ge5$ and let $h$ be a three-cycle
conjugate to its inverse in $H\le S_4$. Put $n=Q-1$, $k=3(n-1)$
and choose a subgroup $D\le K^\times$ of order $d$ and index
$L=n/d$. Use $g=1$ for $U=A_D$ and $g=\gcd(L,3)$ for $U=B_D$.
Set $q=L/g$ and $N=L^2/g$. Write $W$ for the
[weighted quotient matrix](WeightedQuotient.md).

**Every entry of the rational inverse is nonzero.** Its diagonal
is constant. It is positive precisely when $g=1$ and one of the
following conditions holds.

* $L\le2$.
* $L=3$ and $d\le4$.
* $L\in\{4,5\}$ and $d=1$.

In all other cases the diagonal is negative.

## Row counts

Let $e$ be one if the diagonal is positive and zero otherwise.
For every row, the number $p$ of positive off-diagonal entries is

$$
p=g-1+
\begin{cases}
3(L-g),&q\ge3,\\
0,&q<3.
\end{cases}
$$

Thus the row has $p+e$ positive entries and $N-p-e$ negative ones.
The [weight histogram](BlockHistograms.md) gives $g-1$ external
targets of weight $3d$, all positive in the inverse. There are
$3(L-g)$ external targets of weight $d$. By the
[off-diagonal theorem](InverseEntries.md) they contribute positive
entries exactly when $q\ge3$. The other external targets have weight
zero and a negative inverse entry. In the single-block case $p=0$
and $e=1$.

## Deriving the diagonal criterion

The diagonal weight of $W$ is $3(d-1)$, and every block has size
$gd^2$. Substituting into the inverse formula gives the diagonal
entry $3F/[k(k-6)]$, where

$$
F=(Ld-1)(3d+3-Ld)-2gd^2.
$$

The denominator is positive. If $L\ge6$ then $Ld\ge3d+3$ for
$d\ge1$, so the product in $F$ is nonpositive and $F<0$.
For smaller indices direct expansion gives the table below.
The constraint $Ld\ge4$ applies throughout.

| $L$ | $g$ | $F$ | Positive cases |
| ---: | ---: | --- | --- |
| 1 | 1 | $d-3$ | All allowed |
| 2 | 1 | $5d-3$ | All allowed |
| 3 | 1 | $-2d^2+9d-3$ | $2\le d\le4$ |
| 3 | 3 | $-6d^2+9d-3$ | None |
| 4 | 1 | $-6d^2+13d-3$ | $d=1$ |
| 5 | 1 | $-12d^2+17d-3$ | $d=1$ |

At index three the first quadratic is positive at the three
listed integers, strictly negative at five and decreasing thereafter.
The second is $-3(2d-1)(d-1)$ with $d\ge2$. At indices four and five
both quadratics are negative at two and decrease thereafter. Thus
none of the allowed integer parameters gives a zero. The argument
also applies when $Ld+1$ is not a field order.

| Lean module | Main results |
| --- | --- |
| [DiagonalArithmetic](DiagonalArithmetic.lean) | `large_index_negative`, `diagonal_arithmetic` |
| [InverseDiagonal](InverseDiagonal.lean) | `inverse_diagonal`, `diagonal_positive`, `inverse_everywhere_nonzero` |
| [PositiveTargets](PositiveTargets.lean) | `positive_external_flag`, `positive_external_count` |
| [InverseRowCounts](InverseRowCounts.lean) | `positive_row_count`, `negative_row_count`, `small_row_signs`, `large_row_signs` |

## Independent checks

The [Rust verifier](inverse_rows.rs) extends the
[scaled inverse tests](inverse_entries.rs). It counts signs in
each row of the integer numerator, checks both matrix products,
and checks the diagonal and all off-diagonal signs separately.
An independent scalar loop evaluates the original diagonal numerator
and compares it to the piecewise criterion.

[pcc:unverified] The scalar loop tested every positive pair $d,L$
with $4\le dL\le10000$ for both choices of $g$, counting both
families when the choices coincide. Of 187,326 cases, 29,999 were
positive and 157,327 negative. None was zero.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed with signed 64-bit
overflow checks enabled. Orders 8 and 19 use direct weight graphs.
The others use basis-image incidence. Both sign columns include
the diagonal.

| Field order | Matrices | Rows | Positive entries | Negative entries |
| ---: | ---: | ---: | ---: | ---: |
| 5 | 24 | 168 | 1320 | 864 |
| 7 | 48 | 520 | 5104 | 7272 |
| 8 | 2 | 50 | 883 | 1519 |
| 9 | 32 | 680 | 11944 | 23008 |
| 19 | 10 | 605 | 24713 | 100764 |
| **Total** | **116** | **2023** | **43964** | **133427** |

```text
scalar_limit=10000 negatives=157327 positives=29999
matrix_q=19 d=1 cube=false entries=104976 fibers=324 edges=8262
signs_q=19 d=1 g=1 rows=324 positive=51 negative=273 diagonal_positive=false
inverse_q=19 d=1 g=1 size=324 products=209952 signs=[88128, 0, 16524, 0]
hist_q=19 d=1 cube=false rows=324 blocks=324 zero=272 single=51 triple=0
matrix_q=19 d=1 cube=true entries=11664 fibers=36 edges=2538
signs_q=19 d=1 g=3 rows=108 positive=47 negative=61 diagonal_positive=false
inverse_q=19 d=1 g=3 size=108 products=23328 signs=[6480, 0, 4860, 216]
hist_q=19 d=1 cube=true rows=324 blocks=108 zero=60 single=45 triple=2
matrix_q=19 d=2 cube=false entries=6561 fibers=81 edges=972
signs_q=19 d=2 g=1 rows=81 positive=24 negative=57 diagonal_positive=false
inverse_q=19 d=2 g=1 size=81 products=13122 signs=[4536, 0, 1944, 0]
hist_q=19 d=2 cube=false rows=324 blocks=81 zero=56 single=24 triple=0
matrix_q=19 d=2 cube=true entries=729 fibers=9 edges=270
signs_q=19 d=2 g=3 rows=27 positive=20 negative=7 diagonal_positive=false
inverse_q=19 d=2 g=3 size=27 products=1458 signs=[162, 0, 486, 54]
hist_q=19 d=2 cube=true rows=324 blocks=27 zero=6 single=18 triple=2
matrix_q=19 d=3 cube=false entries=1296 fibers=36 edges=270
signs_q=19 d=3 g=1 rows=36 positive=15 negative=21 diagonal_positive=false
inverse_q=19 d=3 g=1 size=36 products=2592 signs=[720, 0, 540, 0]
hist_q=19 d=3 cube=false rows=324 blocks=36 zero=20 single=15 triple=0
matrix_q=19 d=3 cube=true entries=144 fibers=4 edges=66
signs_q=19 d=3 g=3 rows=12 positive=2 negative=10 diagonal_positive=false
inverse_q=19 d=3 g=3 size=12 products=288 signs=[0, 108, 0, 24]
hist_q=19 d=3 cube=true rows=324 blocks=12 zero=0 single=9 triple=2
matrix_q=19 d=6 cube=false entries=81 fibers=9 edges=27
signs_q=19 d=6 g=1 rows=9 positive=6 negative=3 diagonal_positive=false
inverse_q=19 d=6 g=1 size=9 products=162 signs=[18, 0, 54, 0]
hist_q=19 d=6 cube=false rows=324 blocks=9 zero=2 single=6 triple=0
matrix_q=19 d=6 cube=true entries=9 fibers=1 edges=3
signs_q=19 d=6 g=3 rows=3 positive=2 negative=1 diagonal_positive=false
inverse_q=19 d=6 g=3 size=3 products=18 signs=[0, 0, 0, 6]
hist_q=19 d=6 cube=true rows=324 blocks=3 zero=0 single=0 triple=2
matrix_q=19 d=9 cube=false entries=16 fibers=4 edges=6
signs_q=19 d=9 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=19 d=9 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=19 d=9 cube=false rows=324 blocks=4 zero=0 single=3 triple=0
matrix_q=19 d=18 cube=false entries=1 fibers=1 edges=0
signs_q=19 d=18 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=19 d=18 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=19 d=18 cube=false rows=324 blocks=1 zero=0 single=0 triple=0
matrix_q=8 d=1 cube=false entries=2401 fibers=49 edges=441
signs_q=8 d=1 g=1 rows=49 positive=18 negative=31 diagonal_positive=false
inverse_q=8 d=1 g=1 size=49 products=4802 signs=[1470, 0, 882, 0]
hist_q=8 d=1 cube=false rows=49 blocks=49 zero=30 single=18 triple=0
matrix_q=8 d=7 cube=false entries=1 fibers=1 edges=0
signs_q=8 d=7 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=8 d=7 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=8 d=7 cube=false rows=49 blocks=1 zero=0 single=0 triple=0
equitable_q=8 partitions=2 vertex_block_checks=2450 exceptional=0
weight_control Q=8 vertices=49 graph_autos=1764 partitions=2
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
signs_q=5 d=1 g=1 rows=16 positive=10 negative=6 diagonal_positive=true
inverse_q=5 d=1 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
signs_q=5 d=2 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=5 d=2 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
signs_q=5 d=4 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=5 d=4 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
signs_q=5 d=1 g=1 rows=16 positive=10 negative=6 diagonal_positive=true
inverse_q=5 d=1 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
signs_q=5 d=2 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=5 d=2 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
signs_q=5 d=4 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=5 d=4 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
signs_q=5 d=1 g=1 rows=16 positive=10 negative=6 diagonal_positive=true
inverse_q=5 d=1 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
signs_q=5 d=2 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=5 d=2 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
signs_q=5 d=4 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=5 d=4 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
signs_q=5 d=1 g=1 rows=16 positive=10 negative=6 diagonal_positive=true
inverse_q=5 d=1 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
signs_q=5 d=2 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=5 d=2 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
signs_q=5 d=4 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=5 d=4 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
signs_q=5 d=1 g=1 rows=16 positive=10 negative=6 diagonal_positive=true
inverse_q=5 d=1 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
signs_q=5 d=2 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=5 d=2 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
signs_q=5 d=4 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=5 d=4 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
signs_q=5 d=1 g=1 rows=16 positive=10 negative=6 diagonal_positive=true
inverse_q=5 d=1 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
signs_q=5 d=2 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=5 d=2 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
signs_q=5 d=4 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=5 d=4 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
signs_q=5 d=1 g=1 rows=16 positive=10 negative=6 diagonal_positive=true
inverse_q=5 d=1 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
signs_q=5 d=2 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=5 d=2 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
signs_q=5 d=4 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=5 d=4 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
signs_q=5 d=1 g=1 rows=16 positive=10 negative=6 diagonal_positive=true
inverse_q=5 d=1 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
signs_q=5 d=2 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=5 d=2 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
signs_q=5 d=4 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=5 d=4 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384 graph_autos=1536 translations=128 stabilizers=96 conjugations=1536 partitions=24 exceptional_parts=0
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
signs_q=7 d=1 g=1 rows=36 positive=15 negative=21 diagonal_positive=false
inverse_q=7 d=1 g=1 size=36 products=2592 signs=[720, 0, 540, 0]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
signs_q=7 d=1 g=3 rows=12 positive=2 negative=10 diagonal_positive=false
inverse_q=7 d=1 g=3 size=12 products=288 signs=[0, 108, 0, 24]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
signs_q=7 d=2 g=1 rows=9 positive=7 negative=2 diagonal_positive=true
inverse_q=7 d=2 g=1 size=9 products=162 signs=[18, 0, 54, 0]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
signs_q=7 d=2 g=3 rows=3 positive=2 negative=1 diagonal_positive=false
inverse_q=7 d=2 g=3 size=3 products=18 signs=[0, 0, 0, 6]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
signs_q=7 d=3 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=7 d=3 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
signs_q=7 d=6 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=7 d=6 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
signs_q=7 d=1 g=1 rows=36 positive=15 negative=21 diagonal_positive=false
inverse_q=7 d=1 g=1 size=36 products=2592 signs=[720, 0, 540, 0]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
signs_q=7 d=1 g=3 rows=12 positive=2 negative=10 diagonal_positive=false
inverse_q=7 d=1 g=3 size=12 products=288 signs=[0, 108, 0, 24]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
signs_q=7 d=2 g=1 rows=9 positive=7 negative=2 diagonal_positive=true
inverse_q=7 d=2 g=1 size=9 products=162 signs=[18, 0, 54, 0]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
signs_q=7 d=2 g=3 rows=3 positive=2 negative=1 diagonal_positive=false
inverse_q=7 d=2 g=3 size=3 products=18 signs=[0, 0, 0, 6]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
signs_q=7 d=3 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=7 d=3 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
signs_q=7 d=6 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=7 d=6 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
signs_q=7 d=1 g=1 rows=36 positive=15 negative=21 diagonal_positive=false
inverse_q=7 d=1 g=1 size=36 products=2592 signs=[720, 0, 540, 0]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
signs_q=7 d=1 g=3 rows=12 positive=2 negative=10 diagonal_positive=false
inverse_q=7 d=1 g=3 size=12 products=288 signs=[0, 108, 0, 24]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
signs_q=7 d=2 g=1 rows=9 positive=7 negative=2 diagonal_positive=true
inverse_q=7 d=2 g=1 size=9 products=162 signs=[18, 0, 54, 0]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
signs_q=7 d=2 g=3 rows=3 positive=2 negative=1 diagonal_positive=false
inverse_q=7 d=2 g=3 size=3 products=18 signs=[0, 0, 0, 6]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
signs_q=7 d=3 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=7 d=3 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
signs_q=7 d=6 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=7 d=6 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
signs_q=7 d=1 g=1 rows=36 positive=15 negative=21 diagonal_positive=false
inverse_q=7 d=1 g=1 size=36 products=2592 signs=[720, 0, 540, 0]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
signs_q=7 d=1 g=3 rows=12 positive=2 negative=10 diagonal_positive=false
inverse_q=7 d=1 g=3 size=12 products=288 signs=[0, 108, 0, 24]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
signs_q=7 d=2 g=1 rows=9 positive=7 negative=2 diagonal_positive=true
inverse_q=7 d=2 g=1 size=9 products=162 signs=[18, 0, 54, 0]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
signs_q=7 d=2 g=3 rows=3 positive=2 negative=1 diagonal_positive=false
inverse_q=7 d=2 g=3 size=3 products=18 signs=[0, 0, 0, 6]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
signs_q=7 d=3 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=7 d=3 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
signs_q=7 d=6 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=7 d=6 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
signs_q=7 d=1 g=1 rows=36 positive=15 negative=21 diagonal_positive=false
inverse_q=7 d=1 g=1 size=36 products=2592 signs=[720, 0, 540, 0]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
signs_q=7 d=1 g=3 rows=12 positive=2 negative=10 diagonal_positive=false
inverse_q=7 d=1 g=3 size=12 products=288 signs=[0, 108, 0, 24]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
signs_q=7 d=2 g=1 rows=9 positive=7 negative=2 diagonal_positive=true
inverse_q=7 d=2 g=1 size=9 products=162 signs=[18, 0, 54, 0]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
signs_q=7 d=2 g=3 rows=3 positive=2 negative=1 diagonal_positive=false
inverse_q=7 d=2 g=3 size=3 products=18 signs=[0, 0, 0, 6]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
signs_q=7 d=3 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=7 d=3 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
signs_q=7 d=6 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=7 d=6 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
signs_q=7 d=1 g=1 rows=36 positive=15 negative=21 diagonal_positive=false
inverse_q=7 d=1 g=1 size=36 products=2592 signs=[720, 0, 540, 0]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
signs_q=7 d=1 g=3 rows=12 positive=2 negative=10 diagonal_positive=false
inverse_q=7 d=1 g=3 size=12 products=288 signs=[0, 108, 0, 24]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
signs_q=7 d=2 g=1 rows=9 positive=7 negative=2 diagonal_positive=true
inverse_q=7 d=2 g=1 size=9 products=162 signs=[18, 0, 54, 0]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
signs_q=7 d=2 g=3 rows=3 positive=2 negative=1 diagonal_positive=false
inverse_q=7 d=2 g=3 size=3 products=18 signs=[0, 0, 0, 6]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
signs_q=7 d=3 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=7 d=3 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
signs_q=7 d=6 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=7 d=6 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
signs_q=7 d=1 g=1 rows=36 positive=15 negative=21 diagonal_positive=false
inverse_q=7 d=1 g=1 size=36 products=2592 signs=[720, 0, 540, 0]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
signs_q=7 d=1 g=3 rows=12 positive=2 negative=10 diagonal_positive=false
inverse_q=7 d=1 g=3 size=12 products=288 signs=[0, 108, 0, 24]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
signs_q=7 d=2 g=1 rows=9 positive=7 negative=2 diagonal_positive=true
inverse_q=7 d=2 g=1 size=9 products=162 signs=[18, 0, 54, 0]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
signs_q=7 d=2 g=3 rows=3 positive=2 negative=1 diagonal_positive=false
inverse_q=7 d=2 g=3 size=3 products=18 signs=[0, 0, 0, 6]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
signs_q=7 d=3 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=7 d=3 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
signs_q=7 d=6 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=7 d=6 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
signs_q=7 d=1 g=1 rows=36 positive=15 negative=21 diagonal_positive=false
inverse_q=7 d=1 g=1 size=36 products=2592 signs=[720, 0, 540, 0]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
signs_q=7 d=1 g=3 rows=12 positive=2 negative=10 diagonal_positive=false
inverse_q=7 d=1 g=3 size=12 products=288 signs=[0, 108, 0, 24]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
signs_q=7 d=2 g=1 rows=9 positive=7 negative=2 diagonal_positive=true
inverse_q=7 d=2 g=1 size=9 products=162 signs=[18, 0, 54, 0]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
signs_q=7 d=2 g=3 rows=3 positive=2 negative=1 diagonal_positive=false
inverse_q=7 d=2 g=3 size=3 products=18 signs=[0, 0, 0, 6]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
signs_q=7 d=3 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=7 d=3 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
signs_q=7 d=6 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=7 d=6 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296 graph_autos=3456 translations=288 stabilizers=96 conjugations=3456 partitions=48 exceptional_parts=16
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
signs_q=9 d=1 g=1 rows=64 positive=21 negative=43 diagonal_positive=false
inverse_q=9 d=1 g=1 size=64 products=8192 signs=[2688, 0, 1344, 0]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
signs_q=9 d=2 g=1 rows=16 positive=9 negative=7 diagonal_positive=false
inverse_q=9 d=2 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
signs_q=9 d=4 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=9 d=4 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
signs_q=9 d=8 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=9 d=8 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
signs_q=9 d=1 g=1 rows=64 positive=21 negative=43 diagonal_positive=false
inverse_q=9 d=1 g=1 size=64 products=8192 signs=[2688, 0, 1344, 0]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
signs_q=9 d=2 g=1 rows=16 positive=9 negative=7 diagonal_positive=false
inverse_q=9 d=2 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
signs_q=9 d=4 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=9 d=4 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
signs_q=9 d=8 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=9 d=8 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
signs_q=9 d=1 g=1 rows=64 positive=21 negative=43 diagonal_positive=false
inverse_q=9 d=1 g=1 size=64 products=8192 signs=[2688, 0, 1344, 0]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
signs_q=9 d=2 g=1 rows=16 positive=9 negative=7 diagonal_positive=false
inverse_q=9 d=2 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
signs_q=9 d=4 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=9 d=4 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
signs_q=9 d=8 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=9 d=8 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
signs_q=9 d=1 g=1 rows=64 positive=21 negative=43 diagonal_positive=false
inverse_q=9 d=1 g=1 size=64 products=8192 signs=[2688, 0, 1344, 0]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
signs_q=9 d=2 g=1 rows=16 positive=9 negative=7 diagonal_positive=false
inverse_q=9 d=2 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
signs_q=9 d=4 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=9 d=4 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
signs_q=9 d=8 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=9 d=8 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
signs_q=9 d=1 g=1 rows=64 positive=21 negative=43 diagonal_positive=false
inverse_q=9 d=1 g=1 size=64 products=8192 signs=[2688, 0, 1344, 0]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
signs_q=9 d=2 g=1 rows=16 positive=9 negative=7 diagonal_positive=false
inverse_q=9 d=2 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
signs_q=9 d=4 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=9 d=4 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
signs_q=9 d=8 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=9 d=8 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
signs_q=9 d=1 g=1 rows=64 positive=21 negative=43 diagonal_positive=false
inverse_q=9 d=1 g=1 size=64 products=8192 signs=[2688, 0, 1344, 0]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
signs_q=9 d=2 g=1 rows=16 positive=9 negative=7 diagonal_positive=false
inverse_q=9 d=2 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
signs_q=9 d=4 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=9 d=4 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
signs_q=9 d=8 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=9 d=8 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
signs_q=9 d=1 g=1 rows=64 positive=21 negative=43 diagonal_positive=false
inverse_q=9 d=1 g=1 size=64 products=8192 signs=[2688, 0, 1344, 0]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
signs_q=9 d=2 g=1 rows=16 positive=9 negative=7 diagonal_positive=false
inverse_q=9 d=2 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
signs_q=9 d=4 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=9 d=4 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
signs_q=9 d=8 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=9 d=8 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
signs_q=9 d=1 g=1 rows=64 positive=21 negative=43 diagonal_positive=false
inverse_q=9 d=1 g=1 size=64 products=8192 signs=[2688, 0, 1344, 0]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
signs_q=9 d=2 g=1 rows=16 positive=9 negative=7 diagonal_positive=false
inverse_q=9 d=2 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
signs_q=9 d=4 g=1 rows=4 positive=1 negative=3 diagonal_positive=true
inverse_q=9 d=4 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
signs_q=9 d=8 g=1 rows=1 positive=1 negative=0 diagonal_positive=true
inverse_q=9 d=8 g=1 size=1 products=2 signs=[0, 0, 0, 0]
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
sha256sum DiagonalArithmetic.lean InverseDiagonal.lean PositiveTargets.lean InverseRowCounts.lean inverse_rows.rs QuotientInverse.lean InverseSigns.lean BlockHistograms.lean
rustc -O -C overflow-checks=yes --edition 2021 -D warnings inverse_rows.rs -o "$build/inverse_rows"
"$build/inverse_rows"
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
    DiagonalArithmetic InverseDiagonal PositiveTargets InverseRowCounts
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v DiagonalArithmetic InverseDiagonal PositiveTargets InverseRowCounts
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
023226bb4f4ddcd98c9fe0caa0b896e0ad7f89baa9f7cdcace4c770efab46b86  DiagonalArithmetic.lean
349f292ed3a96f10333df641a1945ba29777f02c7869b960731ca9e320a99aae  InverseDiagonal.lean
9b5fdf4a377413178d8ad924e32dbfe97f401d2560829625e30be3c59f079eac  PositiveTargets.lean
1dfa9a8a14660f84c21433716233095daa1fd36441ce33fc0cd648e880e957ee  InverseRowCounts.lean
c74ef14887eb91c82581700cda79944fc9ff3f6fd55e716196566af6a495909b  inverse_rows.rs
b63c29821c6c9ce3b9e9a36a81e0cb36a282266409762e792e34f7a247c41ca2  QuotientInverse.lean
03827e8b6dc58d3db442682a85b639320836ccfd43749786e72ebb0927b95d78  InverseSigns.lean
ee3d98bd6553622113dd191bdc33d342d481925b6bc85e1685ce82b7c4325242  BlockHistograms.lean

'ChebyshevLocal.Effective.large_index_negative' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.diagonal_arithmetic' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.inverse_diagonal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.diagonal_signs' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.diagonal_positive' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.inverse_everywhere_nonzero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.positive_external_flag' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.positive_external_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.insert_diagonal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.positive_row_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.row_sign_partition' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.negative_row_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.row_sign_law' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_row_signs' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_row_signs' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying InverseRowCounts
replaying PositiveTargets
replaying InverseDiagonal
replaying DiagonalArithmetic
```

</details>
