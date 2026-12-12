# Closed formulas for weighted walks and traces

Let $K$ be a finite field of order $Q\ge5$ and let $h$ be a three-cycle
conjugate to its inverse in $H\le S_4$. Put $n=Q-1$ and $k=3(n-1)$.
For $D\le K^\times$ of order $d$ and index $L=n/d$, choose either of
the [invariant block subgroups](InvariantPartitions.md). Set $g=1$
for $U=A_D$ and $g=\gcd(L,3)$ for $U=B_D$. Each block has size
$m=gd^2$. There are $N=n^2/m$ blocks.

Write $W$ for the [quotient weight matrix](WeightedQuotient.md),
$I$ for the identity and $J$ for the all-ones matrix on these blocks.
The [walk interpretation](QuotientWalks.md) counts walks from a fixed
source vertex to an entire target block.

## Formulas

For every integer $t\ge0$ the entrywise identity over the integers is

$$
\begin{aligned}
n^2 W^t ={}& m k^t J \\
&+(n-3)^t\bigl[n(W+3I)-3mJ\bigr]\\
&+(-3)^t\bigl[n^2 I-n(W+3I)+2mJ\bigr].
\end{aligned}
$$

Set $q=L/g$, $r=3(q-1)$ and $s=N-1-r$. The trace is

$$
\operatorname{tr}(W^t)=k^t+r(n-3)^t+s(-3)^t.
$$

The trace sums walks returning to their starting **block** from
one fixed vertex per block. Such a walk may finish at another vertex
in that block.

## Solving the entry recurrence

For a block pair write $p_t=(W^t)_{ab}$, $e=I_{ab}$ and $w=W_{ab}$.
The recurrence from the walk count is

$$
p_{t+2}+(6-n)p_{t+1}+(6-k)p_t=6mk^t.
$$

The polynomial $F(X)=X^2+(6-n)X+6-k$ factors as
$(X-(n-3))(X+3)$. Since $F(k)=6n^2$, the term $mk^t$ accounts
for the forcing in the recurrence for $n^2p_t$. The other two
terms in the proposed formula satisfy its homogeneous part.
At zero the three terms sum to $n^2 e$, and at one they sum to
$n^2 w$. Two-step induction now gives the identity at every length.
The Lean proof checks both initial values and the recurrence after
clearing denominators. This also treats coefficients that vanish.

## Summing the diagonal

The first-coordinate projection of $U$ has order $gd$, hence index
$q=L/g$. It follows that $N=gq^2$, $Nm=n^2$ and $Nd=nq$.
Every diagonal entry of $W$ equals $3(d-1)$. The sum of the
coefficients of $(n-3)^t$ in the scaled formula is therefore

$$
3nNd-3Nm=3n^2(q-1).
$$

The coefficients of $k^t$ sum to $n^2$, and those of $(-3)^t$
sum to $n^2(N-1-r)$. Canceling the positive factor $n^2$ gives the
trace formula. Both nonconstant coefficients are nonnegative.
Indeed $q\ge1$ and $N\ge q^2$, while
$q^2-1-3(q-1)=(q-1)(q-2)\ge0$ for every positive integer $q$.

For a single block $r=s=0$ and the trace is $k^t$. When $q=1$
but $g>1$, the middle term vanishes and $s=g-1$.
At $t=0$ the formula always gives $N$.

| Lean module | Main results |
| --- | --- |
| [ScalarWalkFormula](ScalarWalkFormula.lean) | `walkNumerator`, `numerator_step`, `solve_walk_sequence` |
| [WalkEntries](WalkEntries.lean) | `entry_formula`, `diagonal_int`, `scaled_trace` |
| [TraceSizes](TraceSizes.lean) | `trace_products`, `trace_parameters`, `trace_nonnegative` |
| [WalkTraces](WalkTraces.lean) | `walk_trace_formula`, `small_closed_formulas`, `large_closed_formulas` |

## Independent checks

The [Rust verifier](walk_formulas.rs) extends the
[walk enumeration](quotient_walks.rs). For every source vertex it
propagates counts along the original edges and sums the endpoints by
target block. It compares these values to weighted powers and to
the scaled closed formula. The independent trace accumulates the
diagonal endpoint count for exactly one source per block.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed across all lengths
from 0 through 12. Both runs used signed 128-bit arithmetic with
overflow checks enabled. Orders 8 and 19 use direct weight graphs.
The other orders use basis-image incidence. The totals count each
source representative separately for entries and each matrix once
per length for traces.

| Field order | Matrices | Entry checks | Trace checks |
| ---: | ---: | ---: | ---: |
| 5 | 24 | 34944 | 312 |
| 7 | 48 | 243360 | 624 |
| 8 | 2 | 31850 | 26 |
| 9 | 32 | 565760 | 416 |
| 19 | 10 | 2548260 | 130 |
| **Total** | **116** | **3424174** | **1508** |

[pcc:unverified] For the order-19 control with $U=B_D$ and $d=2$,
the quotient has 27 blocks, $k=51$, $r=6$ and $s=20$.
Its trace is $51^t+6\cdot15^t+20(-3)^t$. At length one this is
81, the sum of 27 diagonal weights of three.

```text
matrix_q=19 d=1 cube=false entries=104976 fibers=324 edges=8262
formula_q=19 m=1 blocks=324 r=51 s=272 entries=1364688 traces=13
hist_q=19 d=1 cube=false rows=324 blocks=324 zero=272 single=51 triple=0
matrix_q=19 d=1 cube=true entries=11664 fibers=36 edges=2538
formula_q=19 m=3 blocks=108 r=15 s=92 entries=454896 traces=13
hist_q=19 d=1 cube=true rows=324 blocks=108 zero=60 single=45 triple=2
matrix_q=19 d=2 cube=false entries=6561 fibers=81 edges=972
formula_q=19 m=4 blocks=81 r=24 s=56 entries=341172 traces=13
hist_q=19 d=2 cube=false rows=324 blocks=81 zero=56 single=24 triple=0
matrix_q=19 d=2 cube=true entries=729 fibers=9 edges=270
formula_q=19 m=12 blocks=27 r=6 s=20 entries=113724 traces=13
hist_q=19 d=2 cube=true rows=324 blocks=27 zero=6 single=18 triple=2
matrix_q=19 d=3 cube=false entries=1296 fibers=36 edges=270
formula_q=19 m=9 blocks=36 r=15 s=20 entries=151632 traces=13
hist_q=19 d=3 cube=false rows=324 blocks=36 zero=20 single=15 triple=0
matrix_q=19 d=3 cube=true entries=144 fibers=4 edges=66
formula_q=19 m=27 blocks=12 r=3 s=8 entries=50544 traces=13
hist_q=19 d=3 cube=true rows=324 blocks=12 zero=0 single=9 triple=2
matrix_q=19 d=6 cube=false entries=81 fibers=9 edges=27
formula_q=19 m=36 blocks=9 r=6 s=2 entries=37908 traces=13
hist_q=19 d=6 cube=false rows=324 blocks=9 zero=2 single=6 triple=0
matrix_q=19 d=6 cube=true entries=9 fibers=1 edges=3
formula_q=19 m=108 blocks=3 r=0 s=2 entries=12636 traces=13
hist_q=19 d=6 cube=true rows=324 blocks=3 zero=0 single=0 triple=2
matrix_q=19 d=9 cube=false entries=16 fibers=4 edges=6
formula_q=19 m=81 blocks=4 r=3 s=0 entries=16848 traces=13
hist_q=19 d=9 cube=false rows=324 blocks=4 zero=0 single=3 triple=0
matrix_q=19 d=18 cube=false entries=1 fibers=1 edges=0
formula_q=19 m=324 blocks=1 r=0 s=0 entries=4212 traces=13
hist_q=19 d=18 cube=false rows=324 blocks=1 zero=0 single=0 triple=0
matrix_q=8 d=1 cube=false entries=2401 fibers=49 edges=441
formula_q=8 m=1 blocks=49 r=18 s=30 entries=31213 traces=13
hist_q=8 d=1 cube=false rows=49 blocks=49 zero=30 single=18 triple=0
matrix_q=8 d=7 cube=false entries=1 fibers=1 edges=0
formula_q=8 m=49 blocks=1 r=0 s=0 entries=637 traces=13
hist_q=8 d=7 cube=false rows=49 blocks=1 zero=0 single=0 triple=0
equitable_q=8 partitions=2 vertex_block_checks=2450 exceptional=0
weight_control Q=8 vertices=49 graph_autos=1764 partitions=2
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
formula_q=5 m=1 blocks=16 r=9 s=6 entries=3328 traces=13
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
formula_q=5 m=4 blocks=4 r=3 s=0 entries=832 traces=13
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
formula_q=5 m=16 blocks=1 r=0 s=0 entries=208 traces=13
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
formula_q=5 m=1 blocks=16 r=9 s=6 entries=3328 traces=13
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
formula_q=5 m=4 blocks=4 r=3 s=0 entries=832 traces=13
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
formula_q=5 m=16 blocks=1 r=0 s=0 entries=208 traces=13
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
formula_q=5 m=1 blocks=16 r=9 s=6 entries=3328 traces=13
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
formula_q=5 m=4 blocks=4 r=3 s=0 entries=832 traces=13
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
formula_q=5 m=16 blocks=1 r=0 s=0 entries=208 traces=13
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
formula_q=5 m=1 blocks=16 r=9 s=6 entries=3328 traces=13
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
formula_q=5 m=4 blocks=4 r=3 s=0 entries=832 traces=13
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
formula_q=5 m=16 blocks=1 r=0 s=0 entries=208 traces=13
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
formula_q=5 m=1 blocks=16 r=9 s=6 entries=3328 traces=13
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
formula_q=5 m=4 blocks=4 r=3 s=0 entries=832 traces=13
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
formula_q=5 m=16 blocks=1 r=0 s=0 entries=208 traces=13
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
formula_q=5 m=1 blocks=16 r=9 s=6 entries=3328 traces=13
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
formula_q=5 m=4 blocks=4 r=3 s=0 entries=832 traces=13
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
formula_q=5 m=16 blocks=1 r=0 s=0 entries=208 traces=13
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
formula_q=5 m=1 blocks=16 r=9 s=6 entries=3328 traces=13
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
formula_q=5 m=4 blocks=4 r=3 s=0 entries=832 traces=13
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
formula_q=5 m=16 blocks=1 r=0 s=0 entries=208 traces=13
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
matrix_q=5 d=1 cube=false entries=256 fibers=16 edges=72
formula_q=5 m=1 blocks=16 r=9 s=6 entries=3328 traces=13
hist_q=5 d=1 cube=false rows=16 blocks=16 zero=6 single=9 triple=0
matrix_q=5 d=2 cube=false entries=16 fibers=4 edges=6
formula_q=5 m=4 blocks=4 r=3 s=0 entries=832 traces=13
hist_q=5 d=2 cube=false rows=16 blocks=4 zero=0 single=3 triple=0
matrix_q=5 d=4 cube=false entries=1 fibers=1 edges=0
formula_q=5 m=16 blocks=1 r=0 s=0 entries=208 traces=13
hist_q=5 d=4 cube=false rows=16 blocks=1 zero=0 single=0 triple=0
equitable_q=5 partitions=3 vertex_block_checks=336 exceptional=0
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384 graph_autos=1536 translations=128 stabilizers=96 conjugations=1536 partitions=24 exceptional_parts=0
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
formula_q=7 m=1 blocks=36 r=15 s=20 entries=16848 traces=13
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
formula_q=7 m=3 blocks=12 r=3 s=8 entries=5616 traces=13
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
formula_q=7 m=4 blocks=9 r=6 s=2 entries=4212 traces=13
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
formula_q=7 m=12 blocks=3 r=0 s=2 entries=1404 traces=13
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
formula_q=7 m=9 blocks=4 r=3 s=0 entries=1872 traces=13
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
formula_q=7 m=36 blocks=1 r=0 s=0 entries=468 traces=13
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
formula_q=7 m=1 blocks=36 r=15 s=20 entries=16848 traces=13
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
formula_q=7 m=3 blocks=12 r=3 s=8 entries=5616 traces=13
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
formula_q=7 m=4 blocks=9 r=6 s=2 entries=4212 traces=13
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
formula_q=7 m=12 blocks=3 r=0 s=2 entries=1404 traces=13
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
formula_q=7 m=9 blocks=4 r=3 s=0 entries=1872 traces=13
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
formula_q=7 m=36 blocks=1 r=0 s=0 entries=468 traces=13
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
formula_q=7 m=1 blocks=36 r=15 s=20 entries=16848 traces=13
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
formula_q=7 m=3 blocks=12 r=3 s=8 entries=5616 traces=13
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
formula_q=7 m=4 blocks=9 r=6 s=2 entries=4212 traces=13
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
formula_q=7 m=12 blocks=3 r=0 s=2 entries=1404 traces=13
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
formula_q=7 m=9 blocks=4 r=3 s=0 entries=1872 traces=13
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
formula_q=7 m=36 blocks=1 r=0 s=0 entries=468 traces=13
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
formula_q=7 m=1 blocks=36 r=15 s=20 entries=16848 traces=13
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
formula_q=7 m=3 blocks=12 r=3 s=8 entries=5616 traces=13
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
formula_q=7 m=4 blocks=9 r=6 s=2 entries=4212 traces=13
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
formula_q=7 m=12 blocks=3 r=0 s=2 entries=1404 traces=13
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
formula_q=7 m=9 blocks=4 r=3 s=0 entries=1872 traces=13
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
formula_q=7 m=36 blocks=1 r=0 s=0 entries=468 traces=13
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
formula_q=7 m=1 blocks=36 r=15 s=20 entries=16848 traces=13
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
formula_q=7 m=3 blocks=12 r=3 s=8 entries=5616 traces=13
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
formula_q=7 m=4 blocks=9 r=6 s=2 entries=4212 traces=13
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
formula_q=7 m=12 blocks=3 r=0 s=2 entries=1404 traces=13
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
formula_q=7 m=9 blocks=4 r=3 s=0 entries=1872 traces=13
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
formula_q=7 m=36 blocks=1 r=0 s=0 entries=468 traces=13
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
formula_q=7 m=1 blocks=36 r=15 s=20 entries=16848 traces=13
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
formula_q=7 m=3 blocks=12 r=3 s=8 entries=5616 traces=13
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
formula_q=7 m=4 blocks=9 r=6 s=2 entries=4212 traces=13
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
formula_q=7 m=12 blocks=3 r=0 s=2 entries=1404 traces=13
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
formula_q=7 m=9 blocks=4 r=3 s=0 entries=1872 traces=13
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
formula_q=7 m=36 blocks=1 r=0 s=0 entries=468 traces=13
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
formula_q=7 m=1 blocks=36 r=15 s=20 entries=16848 traces=13
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
formula_q=7 m=3 blocks=12 r=3 s=8 entries=5616 traces=13
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
formula_q=7 m=4 blocks=9 r=6 s=2 entries=4212 traces=13
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
formula_q=7 m=12 blocks=3 r=0 s=2 entries=1404 traces=13
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
formula_q=7 m=9 blocks=4 r=3 s=0 entries=1872 traces=13
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
formula_q=7 m=36 blocks=1 r=0 s=0 entries=468 traces=13
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
matrix_q=7 d=1 cube=false entries=1296 fibers=36 edges=270
formula_q=7 m=1 blocks=36 r=15 s=20 entries=16848 traces=13
hist_q=7 d=1 cube=false rows=36 blocks=36 zero=20 single=15 triple=0
matrix_q=7 d=1 cube=true entries=144 fibers=4 edges=66
formula_q=7 m=3 blocks=12 r=3 s=8 entries=5616 traces=13
hist_q=7 d=1 cube=true rows=36 blocks=12 zero=0 single=9 triple=2
matrix_q=7 d=2 cube=false entries=81 fibers=9 edges=27
formula_q=7 m=4 blocks=9 r=6 s=2 entries=4212 traces=13
hist_q=7 d=2 cube=false rows=36 blocks=9 zero=2 single=6 triple=0
matrix_q=7 d=2 cube=true entries=9 fibers=1 edges=3
formula_q=7 m=12 blocks=3 r=0 s=2 entries=1404 traces=13
hist_q=7 d=2 cube=true rows=36 blocks=3 zero=0 single=0 triple=2
matrix_q=7 d=3 cube=false entries=16 fibers=4 edges=6
formula_q=7 m=9 blocks=4 r=3 s=0 entries=1872 traces=13
hist_q=7 d=3 cube=false rows=36 blocks=4 zero=0 single=3 triple=0
matrix_q=7 d=6 cube=false entries=1 fibers=1 edges=0
formula_q=7 m=36 blocks=1 r=0 s=0 entries=468 traces=13
hist_q=7 d=6 cube=false rows=36 blocks=1 zero=0 single=0 triple=0
equitable_q=7 partitions=6 vertex_block_checks=2340 exceptional=144
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296 graph_autos=3456 translations=288 stabilizers=96 conjugations=3456 partitions=48 exceptional_parts=16
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
formula_q=9 m=1 blocks=64 r=21 s=42 entries=53248 traces=13
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
formula_q=9 m=4 blocks=16 r=9 s=6 entries=13312 traces=13
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
formula_q=9 m=16 blocks=4 r=3 s=0 entries=3328 traces=13
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
formula_q=9 m=64 blocks=1 r=0 s=0 entries=832 traces=13
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
formula_q=9 m=1 blocks=64 r=21 s=42 entries=53248 traces=13
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
formula_q=9 m=4 blocks=16 r=9 s=6 entries=13312 traces=13
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
formula_q=9 m=16 blocks=4 r=3 s=0 entries=3328 traces=13
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
formula_q=9 m=64 blocks=1 r=0 s=0 entries=832 traces=13
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
formula_q=9 m=1 blocks=64 r=21 s=42 entries=53248 traces=13
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
formula_q=9 m=4 blocks=16 r=9 s=6 entries=13312 traces=13
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
formula_q=9 m=16 blocks=4 r=3 s=0 entries=3328 traces=13
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
formula_q=9 m=64 blocks=1 r=0 s=0 entries=832 traces=13
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
formula_q=9 m=1 blocks=64 r=21 s=42 entries=53248 traces=13
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
formula_q=9 m=4 blocks=16 r=9 s=6 entries=13312 traces=13
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
formula_q=9 m=16 blocks=4 r=3 s=0 entries=3328 traces=13
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
formula_q=9 m=64 blocks=1 r=0 s=0 entries=832 traces=13
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
formula_q=9 m=1 blocks=64 r=21 s=42 entries=53248 traces=13
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
formula_q=9 m=4 blocks=16 r=9 s=6 entries=13312 traces=13
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
formula_q=9 m=16 blocks=4 r=3 s=0 entries=3328 traces=13
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
formula_q=9 m=64 blocks=1 r=0 s=0 entries=832 traces=13
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
formula_q=9 m=1 blocks=64 r=21 s=42 entries=53248 traces=13
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
formula_q=9 m=4 blocks=16 r=9 s=6 entries=13312 traces=13
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
formula_q=9 m=16 blocks=4 r=3 s=0 entries=3328 traces=13
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
formula_q=9 m=64 blocks=1 r=0 s=0 entries=832 traces=13
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
formula_q=9 m=1 blocks=64 r=21 s=42 entries=53248 traces=13
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
formula_q=9 m=4 blocks=16 r=9 s=6 entries=13312 traces=13
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
formula_q=9 m=16 blocks=4 r=3 s=0 entries=3328 traces=13
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
formula_q=9 m=64 blocks=1 r=0 s=0 entries=832 traces=13
hist_q=9 d=8 cube=false rows=64 blocks=1 zero=0 single=0 triple=0
equitable_q=9 partitions=4 vertex_block_checks=5440 exceptional=0
matrix_q=9 d=1 cube=false entries=4096 fibers=64 edges=672
formula_q=9 m=1 blocks=64 r=21 s=42 entries=53248 traces=13
hist_q=9 d=1 cube=false rows=64 blocks=64 zero=42 single=21 triple=0
matrix_q=9 d=2 cube=false entries=256 fibers=16 edges=72
formula_q=9 m=4 blocks=16 r=9 s=6 entries=13312 traces=13
hist_q=9 d=2 cube=false rows=64 blocks=16 zero=6 single=9 triple=0
matrix_q=9 d=4 cube=false entries=16 fibers=4 edges=6
formula_q=9 m=16 blocks=4 r=3 s=0 entries=3328 traces=13
hist_q=9 d=4 cube=false rows=64 blocks=4 zero=0 single=3 triple=0
matrix_q=9 d=8 cube=false entries=1 fibers=1 edges=0
formula_q=9 m=64 blocks=1 r=0 s=0 entries=832 traces=13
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
sha256sum ScalarWalkFormula.lean WalkEntries.lean TraceSizes.lean WalkTraces.lean walk_formulas.rs WalkRecurrence.lean CoarseTargets.lean BlockDegrees.lean
rustc -O -C overflow-checks=yes --edition 2021 -D warnings walk_formulas.rs -o "$build/walk_formulas"
"$build/walk_formulas"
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
    ScalarWalkFormula WalkEntries TraceSizes WalkTraces
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v ScalarWalkFormula WalkEntries TraceSizes WalkTraces
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
69f859af82da0f5097ad46a450ee598eeaa14169691b30fcdf782611aae4ceb1  ScalarWalkFormula.lean
aa8ca8cb477daa14b1c4c76c32de21efe92eb2f88b131958ae3fb5f2bc58253c  WalkEntries.lean
099b07586d64c1b82fd3e153df7ef3569d234bfde621f72bfb0617e95923e2f4  TraceSizes.lean
29f2b7657eaf72b297c89e7b3509155141f9d1cf46375de9dfe04cb27d414745  WalkTraces.lean
e8569fa1a035ba6dbc408f32ee7dd8c64bdd3f266afe4fca8d150567f20d74ab  walk_formulas.rs
614f59dd39eb532525f5061e71f0b2c6145881b65f1dc3bcc9d6e6b961f3a35c  WalkRecurrence.lean
a58062d6c5edf07db42cd6f71263e4d33a1a5606145c297f14a4287018e3dbd7  CoarseTargets.lean
798f6d763217ed39dbbd9af278c5ac2be7fb3c765df8ec83486b07756c5abc16  BlockDegrees.lean

'ChebyshevLocal.Effective.numerator_zero' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.numerator_one' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.numerator_step' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.solve_walk_sequence' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unitNumber_pos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.valency_int' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.entry_formula' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.diagonal_int' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.scaled_trace' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.rule_factorization' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.target_factorization' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.trace_products' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.trace_parameters' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.square_lower' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.trace_nonnegative' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sum_diagonal_formula' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.Effective.walk_trace_formula' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.closed_walk_formulas' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.small_closed_formulas' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.large_closed_formulas' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying WalkTraces
replaying TraceSizes
replaying WalkEntries
replaying ScalarWalkFormula
```

</details>
