# Counting orbits and fixed Cartesian decompositions

Let $K$ be a finite field of order $Q\ge5$ and let $h$ be a
three-cycle conjugate in $H\le S_4$ to its inverse. Put $n=Q-1$,
let $P$ be the distinct prime divisors of $n$, and write
$r=|P|=\omega(n)$. We use a nonempty label set $I$ of size $k$.

The objects are [families of invariant vertex partitions](CartesianFamilies.md)
whose simultaneous quotient map is bijective. Coordinate permutations
act on these families. Write $U$ for the set of families up to
[relabeling](UnlabeledFamilies.md). If a family $A$ uses $b$ labels
and a permutation $\sigma$ fixes $t$ labels, the counts are

$$
|\operatorname{Stab}(A)|=(k-b)!,\qquad
|\operatorname{Orb}(A)|=\frac{k!}{(k-b)!},\qquad
|\operatorname{Fix}_{\mathrm{families}}(\sigma)|=t^r.
$$

Consequently the number of unlabeled families satisfies

$$
k!\,|U|=\sum_{\sigma\in\operatorname{Sym}(I)}
|\operatorname{Fix}_I(\sigma)|^r.
$$

## Stabilizers and orbits

The assignment $f:P\to I$ of $A$ changes to $\sigma\circ f$ under
relabeling. Its range consists of exactly the used labels, those
whose quotients have more than one class. Thus the stabilizer fixes
the range pointwise. Restriction to the complement gives a bijection
with permutations of the unused labels. The inverse extends a
permutation by the identity on every used label. This yields the
factorial formula, including the case of no unused labels.

The action laws follow from composition on assignments. The orbit
relation of this action agrees with the equivalence relation on
families defined by permuting the actual coordinates. Orbit-stabilizer
then gives the orbit size by dividing $k!$ by the stabilizer order.

## Fixed families and Burnside's lemma

For a prescribed $\sigma$, the equation $\sigma\circ f=f$ means
that $f$ takes values in the fixed-label set. Restricting the
codomain gives a bijection from the fixed families to functions
$P\to\operatorname{Fix}_I(\sigma)$. To invert it, forget the proof
of fixation at each value and use the inverse assignment chart.
Counting these functions gives the fixed-family formula.

Burnside's lemma equates the sum of fixed-family counts with
the product of the group order and the number of orbits. Replacing
the orbit relation by the relabeling relation gives the stated
identity. The same formula counts partitions of $P$ into at most
$k$ blocks by the unlabeled classification.

For instance, with three primes and three labels, the identity
fixes twenty-seven assignments. Each transposition fixes one
and neither three-cycle fixes any. The sum is thirty, hence
there are five orbits.

| Lean module | Main results |
| --- | --- |
| [LabelAction](LabelAction.lean) | `labelAction`, `label_orbit_relation`, `stabilizerOnUnused`, `label_stabilizer_count` |
| [LabelFixedPoints](LabelFixedPoints.lean) | `label_orbit_count`, `fixedAssignmentEquiv`, `label_fixed_count` |
| [LabelBurnside](LabelBurnside.lean) | `label_burnside`, `unlabeled_count`, `partition_burnside` |

## Independent checks

The [Rust verifier](label_burnside.rs) extends the
[relabeling enumeration](unlabeled_decompositions.rs). For every
label permutation it filters the lists fixed by that permutation.
A separate loop assigns each maximal prime power to a fixed label,
then reconstructs the predicted lists from the implied block sizes.
It checks equality of the complete sets and their cardinalities.
For each family it also enumerates the orbit and stabilizer.
The sum of fixed-family counts must equal the number of distinct
orbit representatives times the group order.

[pcc:unverified] The graph inputs use basis-image incidence at field
orders 5, 7 and 9, and a direct weight graph at order 8. A separate
combinatorial control uses $n=30$ with prime divisors 2, 3 and 5.
It enumerates ordered lists of squared divisors with repetition and
selects them by the gcd and pairwise lcm criteria for a set of
900 vertices. This tests the counting argument without constructing
another graph. The control reaches families using three labels.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed. There were 825
permutation checks on the graphs and 33 in the control. Each
table entry below gives the fixed-family sum for one input,
followed in parentheses by its orbit count. The raw output uses
`burnside_n` for these checks. Each graph row aggregates equal
results across the inputs indicated.

| Unit order | Inputs | One label | Two labels | Three labels | Four labels |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 4 | 8 graphs | 1 (1) | 2 (1) | 6 (1) | 24 (1) |
| 6 | 8 graphs | 1 (1) | 4 (2) | 12 (2) | 48 (2) |
| 7 | 1 graph | 1 (1) | 2 (1) | 6 (1) | 24 (1) |
| 8 | 8 graphs | 1 (1) | 2 (1) | 6 (1) | 24 (1) |
| 30 | 1 control | 1 (1) | 8 (4) | 30 (5) | 120 (5) |

```text
burnside_n=30 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=30 k=2 permutations=2 fixed_sum=8 orbit_total=4
burnside_n=30 k=3 permutations=6 fixed_sum=30 orbit_total=5
burnside_n=30 k=4 permutations=24 fixed_sum=120 orbit_total=5
classes=50 vertices=49 class_pairs=2500 compatible_families=99 unique_witness=98 by_length=[50, 49]
projection_vertices=49 subsets=3 repeated=2 tuples=2501 realizable=149 injective=3 surjective=4 bijective=2
binary_n=7 ordered_tests=4 intersections=2500 singleton_hits=147 complements=2
burnside_n=7 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=7 k=2 permutations=2 fixed_sum=2 orbit_total=1
burnside_n=7 k=3 permutations=6 fixed_sum=6 orbit_total=1
burnside_n=7 k=4 permutations=24 fixed_sum=24 orbit_total=1
cartesian_n=7 ordered_families=30 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
weight_control Q=8 vertices=49 graph_autos=1764 partitions=2 checked_blocks=50 order_pairs=4
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
burnside_n=4 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=4 k=2 permutations=2 fixed_sum=2 orbit_total=1
burnside_n=4 k=3 permutations=6 fixed_sum=6 orbit_total=1
burnside_n=4 k=4 permutations=24 fixed_sum=24 orbit_total=1
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
burnside_n=4 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=4 k=2 permutations=2 fixed_sum=2 orbit_total=1
burnside_n=4 k=3 permutations=6 fixed_sum=6 orbit_total=1
burnside_n=4 k=4 permutations=24 fixed_sum=24 orbit_total=1
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
burnside_n=4 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=4 k=2 permutations=2 fixed_sum=2 orbit_total=1
burnside_n=4 k=3 permutations=6 fixed_sum=6 orbit_total=1
burnside_n=4 k=4 permutations=24 fixed_sum=24 orbit_total=1
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
burnside_n=4 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=4 k=2 permutations=2 fixed_sum=2 orbit_total=1
burnside_n=4 k=3 permutations=6 fixed_sum=6 orbit_total=1
burnside_n=4 k=4 permutations=24 fixed_sum=24 orbit_total=1
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
burnside_n=4 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=4 k=2 permutations=2 fixed_sum=2 orbit_total=1
burnside_n=4 k=3 permutations=6 fixed_sum=6 orbit_total=1
burnside_n=4 k=4 permutations=24 fixed_sum=24 orbit_total=1
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
burnside_n=4 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=4 k=2 permutations=2 fixed_sum=2 orbit_total=1
burnside_n=4 k=3 permutations=6 fixed_sum=6 orbit_total=1
burnside_n=4 k=4 permutations=24 fixed_sum=24 orbit_total=1
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
burnside_n=4 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=4 k=2 permutations=2 fixed_sum=2 orbit_total=1
burnside_n=4 k=3 permutations=6 fixed_sum=6 orbit_total=1
burnside_n=4 k=4 permutations=24 fixed_sum=24 orbit_total=1
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
burnside_n=4 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=4 k=2 permutations=2 fixed_sum=2 orbit_total=1
burnside_n=4 k=3 permutations=6 fixed_sum=6 orbit_total=1
burnside_n=4 k=4 permutations=24 fixed_sum=24 orbit_total=1
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384 graph_autos=1536 translations=128 stabilizers=96 conjugations=1536 partitions=24 exceptional_parts=0 checked_blocks=168 order_pairs=72 refinements=48 cross=0
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
burnside_n=6 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=6 k=2 permutations=2 fixed_sum=4 orbit_total=2
burnside_n=6 k=3 permutations=6 fixed_sum=12 orbit_total=2
burnside_n=6 k=4 permutations=24 fixed_sum=48 orbit_total=2
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16] unlabeled=[1, 2, 2, 2] actions=447
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
burnside_n=6 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=6 k=2 permutations=2 fixed_sum=4 orbit_total=2
burnside_n=6 k=3 permutations=6 fixed_sum=12 orbit_total=2
burnside_n=6 k=4 permutations=24 fixed_sum=48 orbit_total=2
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16] unlabeled=[1, 2, 2, 2] actions=447
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
burnside_n=6 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=6 k=2 permutations=2 fixed_sum=4 orbit_total=2
burnside_n=6 k=3 permutations=6 fixed_sum=12 orbit_total=2
burnside_n=6 k=4 permutations=24 fixed_sum=48 orbit_total=2
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16] unlabeled=[1, 2, 2, 2] actions=447
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
burnside_n=6 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=6 k=2 permutations=2 fixed_sum=4 orbit_total=2
burnside_n=6 k=3 permutations=6 fixed_sum=12 orbit_total=2
burnside_n=6 k=4 permutations=24 fixed_sum=48 orbit_total=2
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16] unlabeled=[1, 2, 2, 2] actions=447
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
burnside_n=6 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=6 k=2 permutations=2 fixed_sum=4 orbit_total=2
burnside_n=6 k=3 permutations=6 fixed_sum=12 orbit_total=2
burnside_n=6 k=4 permutations=24 fixed_sum=48 orbit_total=2
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16] unlabeled=[1, 2, 2, 2] actions=447
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
burnside_n=6 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=6 k=2 permutations=2 fixed_sum=4 orbit_total=2
burnside_n=6 k=3 permutations=6 fixed_sum=12 orbit_total=2
burnside_n=6 k=4 permutations=24 fixed_sum=48 orbit_total=2
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16] unlabeled=[1, 2, 2, 2] actions=447
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
burnside_n=6 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=6 k=2 permutations=2 fixed_sum=4 orbit_total=2
burnside_n=6 k=3 permutations=6 fixed_sum=12 orbit_total=2
burnside_n=6 k=4 permutations=24 fixed_sum=48 orbit_total=2
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16] unlabeled=[1, 2, 2, 2] actions=447
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
burnside_n=6 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=6 k=2 permutations=2 fixed_sum=4 orbit_total=2
burnside_n=6 k=3 permutations=6 fixed_sum=12 orbit_total=2
burnside_n=6 k=4 permutations=24 fixed_sum=48 orbit_total=2
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16] unlabeled=[1, 2, 2, 2] actions=447
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296 graph_autos=3456 translations=288 stabilizers=96 conjugations=3456 partitions=48 exceptional_parts=16 checked_blocks=520 order_pairs=288 refinements=144 cross=128
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
burnside_n=8 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=8 k=2 permutations=2 fixed_sum=2 orbit_total=1
burnside_n=8 k=3 permutations=6 fixed_sum=6 orbit_total=1
burnside_n=8 k=4 permutations=24 fixed_sum=24 orbit_total=1
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
burnside_n=8 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=8 k=2 permutations=2 fixed_sum=2 orbit_total=1
burnside_n=8 k=3 permutations=6 fixed_sum=6 orbit_total=1
burnside_n=8 k=4 permutations=24 fixed_sum=24 orbit_total=1
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
burnside_n=8 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=8 k=2 permutations=2 fixed_sum=2 orbit_total=1
burnside_n=8 k=3 permutations=6 fixed_sum=6 orbit_total=1
burnside_n=8 k=4 permutations=24 fixed_sum=24 orbit_total=1
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
burnside_n=8 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=8 k=2 permutations=2 fixed_sum=2 orbit_total=1
burnside_n=8 k=3 permutations=6 fixed_sum=6 orbit_total=1
burnside_n=8 k=4 permutations=24 fixed_sum=24 orbit_total=1
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
burnside_n=8 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=8 k=2 permutations=2 fixed_sum=2 orbit_total=1
burnside_n=8 k=3 permutations=6 fixed_sum=6 orbit_total=1
burnside_n=8 k=4 permutations=24 fixed_sum=24 orbit_total=1
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
burnside_n=8 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=8 k=2 permutations=2 fixed_sum=2 orbit_total=1
burnside_n=8 k=3 permutations=6 fixed_sum=6 orbit_total=1
burnside_n=8 k=4 permutations=24 fixed_sum=24 orbit_total=1
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
burnside_n=8 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=8 k=2 permutations=2 fixed_sum=2 orbit_total=1
burnside_n=8 k=3 permutations=6 fixed_sum=6 orbit_total=1
burnside_n=8 k=4 permutations=24 fixed_sum=24 orbit_total=1
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
burnside_n=8 k=1 permutations=1 fixed_sum=1 orbit_total=1
burnside_n=8 k=2 permutations=2 fixed_sum=2 orbit_total=1
burnside_n=8 k=3 permutations=6 fixed_sum=6 orbit_total=1
burnside_n=8 k=4 permutations=24 fixed_sum=24 orbit_total=1
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
Q=9 distinct=2048 orbits=20 maps=585728 lifts=2048 separate=1024 eligible=1024 inverters=12288 incidences=4096 central=1280 products=7680 normalizers=512 commutators=2949120 twists=49152 pairs=3072 intermediate=8192 flags=10752 point_pairs=10752 line_pairs=10752 complements=1536 autos=12288 images=3072 kernels=2048 ambient=196608 stable=1920 classes=80 conjugates=8192 checks=3145728 same_only=10752 same_extra=5376 different_only=18432 different_extra=6144 triple_checks=333312 joint=10752 pairwise_only=3584 line_extensions=53760 exceptional=512 projections=8 singletons=0 lines=192 sign_cliques=128 max_triangles=3072 largest=192 candidates=192 false_hits=0 directions=24 line_tests=4608 block_line=3072 graph_autos=12288 translations=512 stabilizers=192 conjugations=12288 partitions=32 exceptional_parts=0 checked_blocks=680 order_pairs=128 refinements=80 cross=0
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
sha256sum LabelAction.lean LabelFixedPoints.lean LabelBurnside.lean label_burnside.rs UnlabeledFamilies.lean FamilyStabilizers.lean RelabelFamilies.lean
rustc -O --edition 2021 -D warnings label_burnside.rs -o "$build/label_burnside"
"$build/label_burnside"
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
    LabelAction LabelFixedPoints LabelBurnside
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v LabelAction LabelFixedPoints LabelBurnside
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
f75314d44633b289be23852d0acb8ec51e36a53d0a98d893b1a0ee8f316fa987  LabelAction.lean
5a130a1b4c836d04f1a06c93f8a53226d9e0b52be9c9968df6ae062b378a8354  LabelFixedPoints.lean
90605a39b9d9961f4e63e70c71db081a5f4b276264b26cdff7c66913bacf4b4e  LabelBurnside.lean
fb6ec14c8442ae219d5c2939630cbfd0bdafc28cbe462abd5a3cb3aff65202ee  label_burnside.rs
219225226faa83ff5371a3b19e3f779db0ddfced4365cd87d94b8b083d4cff97  UnlabeledFamilies.lean
ff284ff5c9b5c5bacce2f7bd34cca4dc76e2ab1ca782e91ab17eb6f0bc2196c4  FamilyStabilizers.lean
a5a91abb5f37281005404e244530b2d8d1cda0b0acaf8473f6985000caa46f43  RelabelFamilies.lean

'ChebyshevLocal.Effective.family_orbit_mem' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.label_orbit_relation' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.label_stabilizer_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.label_orbit_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.label_orbit_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.assignment_fixed' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.label_fixed_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.label_burnside_fibers' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.label_burnside' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unlabeled_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.partition_burnside' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying LabelBurnside
replaying LabelFixedPoints
replaying LabelAction
```

</details>
