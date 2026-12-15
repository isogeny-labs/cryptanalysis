# The rational inverse and its off-diagonal signs

Fix a finite field $K$ of order $Q\ge5$ and a three-cycle $h$
conjugate to its inverse in $H\le S_4$. Put $n=Q-1$, $k=3(n-1)$
and let $D\le K^\times$ have order $d$ and index $L$. For $U=A_D$
take $g=1$. For $U=B_D$ take $g=\gcd(L,3)$. The block size is
$m=gd^2$, and the coordinate quotient has order $q=n/(gd)=L/g$.

Write $W$ for the [weighted quotient matrix](WeightedQuotient.md)
over the rationals, $I$ for the identity and $J$ for the all-ones
matrix. The two-sided inverse is

$$
W^{-1}=\frac{kW-k(n-6)I-6mJ}{k(k-6)}.
$$

Every off-diagonal entry of the inverse is nonzero. Its sign
depends on the original weight and, in one case, the order $q$.

| Original weight | Condition | Inverse sign |
| --- | --- | --- |
| $0$ | Whenever present | Negative |
| $d$ | $q=2$ | Negative |
| $d$ | $q\ge3$ | Positive |
| $3d$ | Whenever present | Positive |

At $q=1$ there are no external entries of weight $d$.
The theorem also covers the single-block quotient, where the
inverse has only the entry $1/k$ and there are no external pairs.

## Derivation

The [two-step count](QuotientWalks.md) and constant row sum yield

$$
W^2=(n-6)W+(k-6)I+6mJ,\qquad WJ=kJ.
$$

Multiplying the proposed numerator on the left by $W$ cancels
the terms in $W$ and $J$, leaving $k(k-6)I$. Symmetry gives the
other multiplication order by transposition. Since $n\ge4$,
the denominator is strictly positive. The calculation in the
rationals keeps the sign of $n-6$ even at small field orders.

For distinct blocks $a,b$ write $w=W_{ab}$. The numerator reduces
to $kw-6m$. The [coarse partition](BlockHistograms.md) restricts
$w$ to $0,d,3d$. If $q=1$ all blocks lie in one coarse class, so
any external entry has weight $3d$.

* At zero weight the numerator equals $-6m<0$.
* At weight $3d$ it equals $3d(3(n-1)-2gd)$. The parenthesis
  is at least $n-3>0$ since $gd\le n$.
* At weight $d$ it equals $3d(n-1-2gd)$. If $q=2$ the parenthesis
  equals $-1$. If $q\ge3$ then $3gd\le n$, so the parenthesis is
  at least $n/3-1>0$.

| Lean module | Main results |
| --- | --- |
| [QuotientInverse](QuotientInverse.lean) | `scaled_product`, `weight_times_inverse`, `inverse_times_weight` |
| [ExternalWeights](ExternalWeights.lean) | `single_index_bound`, `inverse_external_entry`, `inverse_negative_iff`, `inverse_positive_iff` |
| [InverseSigns](InverseSigns.lean) | `single_weight_signs`, `external_inverse_nonzero` |
| [QuotientSignLaw](QuotientSignLaw.lean) | `small_inverse`, `large_inverse` |

## Independent checks

The [Rust verifier](inverse_entries.rs) extends the
[adjacency-based matrix reconstruction](weighted_quotient.rs).
It constructs the integer numerator and multiplies it by the
recovered weight matrix in both orders. Every product entry must
equal the corresponding entry of $k(k-6)I$. It then compares the
actual numerator sign for each ordered external pair to the sign
table. Any external entry of weight $d$ with $q=1$ fails the test.

[pcc:unverified] Rust 1.78.0 and 1.100.1 gave identical results
using signed 64-bit arithmetic with overflow checks enabled. Both
products contributed 354,782 entry comparisons in total. The last
four columns count the 175,368 ordered off-diagonal signs in the
same order as the sign table. The order-8 and order-19 controls
use weight graphs and the other graphs use basis-image incidence.

| Field order | Matrices | Product entries | Zero weight | Single at two | Single above two | Triple |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5 | 24 | 4368 | 768 | 96 | 1152 | 0 |
| 7 | 48 | 24752 | 5904 | 960 | 4752 | 240 |
| 8 | 2 | 4804 | 1470 | 0 | 882 | 0 |
| 9 | 32 | 69904 | 22272 | 96 | 11904 | 0 |
| 19 | 10 | 250954 | 100044 | 120 | 24408 | 300 |
| **Total** | **116** | **354782** | **130458** | **1272** | **43098** | **540** |

```text
matrix_q=19 d=1 cube=false entries=104976 fibers=324 edges=8262
inverse_q=19 d=1 g=1 size=324 products=209952 signs=[88128, 0, 16524, 0]
hist_q=19 d=1 cube=false rows=324 blocks=324 zero=272 single=51 triple=0
matrix_q=19 d=1 cube=true entries=11664 fibers=36 edges=2538
inverse_q=19 d=1 g=3 size=108 products=23328 signs=[6480, 0, 4860, 216]
hist_q=19 d=1 cube=true rows=324 blocks=108 zero=60 single=45 triple=2
matrix_q=19 d=2 cube=false entries=6561 fibers=81 edges=972
inverse_q=19 d=2 g=1 size=81 products=13122 signs=[4536, 0, 1944, 0]
hist_q=19 d=2 cube=false rows=324 blocks=81 zero=56 single=24 triple=0
matrix_q=19 d=2 cube=true entries=729 fibers=9 edges=270
inverse_q=19 d=2 g=3 size=27 products=1458 signs=[162, 0, 486, 54]
hist_q=19 d=2 cube=true rows=324 blocks=27 zero=6 single=18 triple=2
matrix_q=19 d=3 cube=false entries=1296 fibers=36 edges=270
inverse_q=19 d=3 g=1 size=36 products=2592 signs=[720, 0, 540, 0]
hist_q=19 d=3 cube=false rows=324 blocks=36 zero=20 single=15 triple=0
matrix_q=19 d=3 cube=true entries=144 fibers=4 edges=66
inverse_q=19 d=3 g=3 size=12 products=288 signs=[0, 108, 0, 24]
hist_q=19 d=3 cube=true rows=324 blocks=12 zero=0 single=9 triple=2
matrix_q=19 d=6 cube=false entries=81 fibers=9 edges=27
inverse_q=19 d=6 g=1 size=9 products=162 signs=[18, 0, 54, 0]
hist_q=19 d=6 cube=false rows=324 blocks=9 zero=2 single=6 triple=0
matrix_q=19 d=6 cube=true entries=9 fibers=1 edges=3
inverse_q=19 d=6 g=3 size=3 products=18 signs=[0, 0, 0, 6]
hist_q=19 d=6 cube=true rows=324 blocks=3 zero=0 single=0 triple=2
matrix_q=19 d=9 cube=false entries=16 fibers=4 edges=6
inverse_q=19 d=9 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=19 d=9 cube=false rows=324 blocks=4 zero=0 single=3 triple=0
matrix_q=19 d=18 cube=false entries=1 fibers=1 edges=0
inverse_q=19 d=18 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=19 d=18 cube=false rows=324 blocks=1 zero=0 single=0 triple=0
matrix_q=8 d=1 cube=false entries=2401 fibers=49 edges=441
inverse_q=8 d=1 g=1 size=49 products=4802 signs=[1470, 0, 882, 0]
hist_q=8 d=1 cube=false rows=49 blocks=49 zero=30 single=18 triple=0
matrix_q=8 d=7 cube=false entries=1 fibers=1 edges=0
inverse_q=8 d=7 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=8 d=7 cube=false rows=49 blocks=1 zero=0 single=0 triple=0
equitable_q=8 partitions=2 vertex_block_checks=2450 exceptional=0
weight_control Q=8 vertices=49 graph_autos=1764 partitions=2
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
inverse_q=5 d=1 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
inverse_q=5 d=2 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
inverse_q=5 d=4 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
inverse_q=5 d=1 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
inverse_q=5 d=2 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
inverse_q=5 d=4 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
inverse_q=5 d=1 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
inverse_q=5 d=2 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
inverse_q=5 d=4 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
inverse_q=5 d=1 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
inverse_q=5 d=2 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
inverse_q=5 d=4 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
inverse_q=5 d=1 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
inverse_q=5 d=2 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
inverse_q=5 d=4 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
inverse_q=5 d=1 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
inverse_q=5 d=2 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
inverse_q=5 d=4 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
inverse_q=5 d=1 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
inverse_q=5 d=2 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
inverse_q=5 d=4 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
inverse_q=5 d=1 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
inverse_q=5 d=2 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
inverse_q=5 d=4 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384 graph_autos=1536 translations=128 stabilizers=96 conjugations=1536 partitions=24 exceptional_parts=0
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
inverse_q=7 d=1 g=1 size=36 products=2592 signs=[720, 0, 540, 0]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
inverse_q=7 d=1 g=3 size=12 products=288 signs=[0, 108, 0, 24]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
inverse_q=7 d=2 g=1 size=9 products=162 signs=[18, 0, 54, 0]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
inverse_q=7 d=2 g=3 size=3 products=18 signs=[0, 0, 0, 6]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
inverse_q=7 d=3 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
inverse_q=7 d=6 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
inverse_q=7 d=1 g=1 size=36 products=2592 signs=[720, 0, 540, 0]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
inverse_q=7 d=1 g=3 size=12 products=288 signs=[0, 108, 0, 24]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
inverse_q=7 d=2 g=1 size=9 products=162 signs=[18, 0, 54, 0]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
inverse_q=7 d=2 g=3 size=3 products=18 signs=[0, 0, 0, 6]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
inverse_q=7 d=3 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
inverse_q=7 d=6 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
inverse_q=7 d=1 g=1 size=36 products=2592 signs=[720, 0, 540, 0]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
inverse_q=7 d=1 g=3 size=12 products=288 signs=[0, 108, 0, 24]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
inverse_q=7 d=2 g=1 size=9 products=162 signs=[18, 0, 54, 0]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
inverse_q=7 d=2 g=3 size=3 products=18 signs=[0, 0, 0, 6]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
inverse_q=7 d=3 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
inverse_q=7 d=6 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
inverse_q=7 d=1 g=1 size=36 products=2592 signs=[720, 0, 540, 0]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
inverse_q=7 d=1 g=3 size=12 products=288 signs=[0, 108, 0, 24]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
inverse_q=7 d=2 g=1 size=9 products=162 signs=[18, 0, 54, 0]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
inverse_q=7 d=2 g=3 size=3 products=18 signs=[0, 0, 0, 6]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
inverse_q=7 d=3 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
inverse_q=7 d=6 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
inverse_q=7 d=1 g=1 size=36 products=2592 signs=[720, 0, 540, 0]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
inverse_q=7 d=1 g=3 size=12 products=288 signs=[0, 108, 0, 24]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
inverse_q=7 d=2 g=1 size=9 products=162 signs=[18, 0, 54, 0]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
inverse_q=7 d=2 g=3 size=3 products=18 signs=[0, 0, 0, 6]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
inverse_q=7 d=3 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
inverse_q=7 d=6 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
inverse_q=7 d=1 g=1 size=36 products=2592 signs=[720, 0, 540, 0]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
inverse_q=7 d=1 g=3 size=12 products=288 signs=[0, 108, 0, 24]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
inverse_q=7 d=2 g=1 size=9 products=162 signs=[18, 0, 54, 0]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
inverse_q=7 d=2 g=3 size=3 products=18 signs=[0, 0, 0, 6]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
inverse_q=7 d=3 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
inverse_q=7 d=6 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
inverse_q=7 d=1 g=1 size=36 products=2592 signs=[720, 0, 540, 0]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
inverse_q=7 d=1 g=3 size=12 products=288 signs=[0, 108, 0, 24]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
inverse_q=7 d=2 g=1 size=9 products=162 signs=[18, 0, 54, 0]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
inverse_q=7 d=2 g=3 size=3 products=18 signs=[0, 0, 0, 6]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
inverse_q=7 d=3 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
inverse_q=7 d=6 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
inverse_q=7 d=1 g=1 size=36 products=2592 signs=[720, 0, 540, 0]
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
inverse_q=7 d=1 g=3 size=12 products=288 signs=[0, 108, 0, 24]
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
inverse_q=7 d=2 g=1 size=9 products=162 signs=[18, 0, 54, 0]
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
inverse_q=7 d=2 g=3 size=3 products=18 signs=[0, 0, 0, 6]
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
inverse_q=7 d=3 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
inverse_q=7 d=6 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296 graph_autos=3456 translations=288 stabilizers=96 conjugations=3456 partitions=48 exceptional_parts=16
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
inverse_q=9 d=1 g=1 size=64 products=8192 signs=[2688, 0, 1344, 0]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
inverse_q=9 d=2 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
inverse_q=9 d=4 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
inverse_q=9 d=8 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
inverse_q=9 d=1 g=1 size=64 products=8192 signs=[2688, 0, 1344, 0]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
inverse_q=9 d=2 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
inverse_q=9 d=4 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
inverse_q=9 d=8 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
inverse_q=9 d=1 g=1 size=64 products=8192 signs=[2688, 0, 1344, 0]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
inverse_q=9 d=2 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
inverse_q=9 d=4 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
inverse_q=9 d=8 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
inverse_q=9 d=1 g=1 size=64 products=8192 signs=[2688, 0, 1344, 0]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
inverse_q=9 d=2 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
inverse_q=9 d=4 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
inverse_q=9 d=8 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
inverse_q=9 d=1 g=1 size=64 products=8192 signs=[2688, 0, 1344, 0]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
inverse_q=9 d=2 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
inverse_q=9 d=4 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
inverse_q=9 d=8 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
inverse_q=9 d=1 g=1 size=64 products=8192 signs=[2688, 0, 1344, 0]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
inverse_q=9 d=2 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
inverse_q=9 d=4 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
inverse_q=9 d=8 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
inverse_q=9 d=1 g=1 size=64 products=8192 signs=[2688, 0, 1344, 0]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
inverse_q=9 d=2 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
inverse_q=9 d=4 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
inverse_q=9 d=8 g=1 size=1 products=2 signs=[0, 0, 0, 0]
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
inverse_q=9 d=1 g=1 size=64 products=8192 signs=[2688, 0, 1344, 0]
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
inverse_q=9 d=2 g=1 size=16 products=512 signs=[96, 0, 144, 0]
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
inverse_q=9 d=4 g=1 size=4 products=32 signs=[0, 12, 0, 0]
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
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
sha256sum QuotientInverse.lean ExternalWeights.lean InverseSigns.lean QuotientSignLaw.lean inverse_entries.rs RowIndicators.lean RationalQuotient.lean TraceSizes.lean
rustc -O -C overflow-checks=yes --edition 2021 -D warnings inverse_entries.rs -o "$build/inverse_entries"
"$build/inverse_entries"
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
    QuotientInverse ExternalWeights InverseSigns QuotientSignLaw
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v QuotientInverse ExternalWeights InverseSigns QuotientSignLaw
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
b63c29821c6c9ce3b9e9a36a81e0cb36a282266409762e792e34f7a247c41ca2  QuotientInverse.lean
ae0cbcd155699c686aa8f14e47b44a393fd102708bbc22fd5d1d9f87e78b636f  ExternalWeights.lean
03827e8b6dc58d3db442682a85b639320836ccfd43749786e72ebb0927b95d78  InverseSigns.lean
44267b2a8ed019d1a20cabe31b19721ecd47a05749fd3bc754e9513861b1318c  QuotientSignLaw.lean
feb37dc60b4b874531f6acac94df31bb36644e6a634d8a0bf344d44bdc0c4b44  inverse_entries.rs
b2d62f7af9dbe286800d005bf21b2b7237182775414ddf9c8af45646796425d1  RowIndicators.lean
505dcfdea05a881e54f84d81befb8f831c7971e9412f8b86d072ac38b049850a  RationalQuotient.lean
099b07586d64c1b82fd3e153df7ef3569d234bfde621f72bfb0617e95923e2f4  TraceSizes.lean

'ChebyshevLocal.Effective.inverse_scale_pos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.scaled_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.weight_times_inverse' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.inverse_symmetric' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.inverse_times_weight' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.inverse_index_factor' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.inverse_index' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.external_weight_cases' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.single_index_bound' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.inverse_external_entry' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.inverse_negative_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.inverse_positive_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.zero_weight_negative' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.triple_weight_positive' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.single_weight_negative' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.single_weight_positive' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.single_weight_signs' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.external_inverse_nonzero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.inverse_law' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_inverse' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_inverse' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying QuotientSignLaw
replaying InverseSigns
replaying ExternalWeights
replaying QuotientInverse
```

</details>
