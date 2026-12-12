# Cartesian decompositions up to relabeling

Let $K$ have order $Q\ge5$, let $H\le S_4$, and fix a three-cycle
$h$ conjugate to its inverse in $H$. Let $X$ be the
[vertex set of whole joins](JoinAdjacency.md) above $\langle h\rangle$.
Write $P$ for the set of distinct prime divisors of $Q-1$ and
$I$ for a finite, nonempty set of coordinate labels.

A [labeled family](CartesianFamilies.md) consists of invariant
equivalences $R_i$ such that the map from $X$ to the product of
the quotients $X/R_i$ is a bijection. Here we identify two such
families $R,S$ when some permutation $\sigma$ of $I$ satisfies
$S_{\sigma(i)}=R_i$ for every $i$. We keep $I$ fixed throughout.
A coordinate is used when its quotient has more than one class.

**Theorem.** The resulting quotient of labeled families is in
bijection with the set partitions of $P$ having at most $|I|$
blocks. Each block corresponds to one used label. A permutation
fixes a family exactly when it fixes every used label individually.

For example, for $Q=7$ the primes are two and three. They can share
one coordinate or occupy two different coordinates. With three
available labels the first case gives three labeled families and
the second gives six. After relabeling there is one family of
each kind.

## From labels to a partition of primes

Write $f:P\to I$ for the prime assignment of a family. Its
coordinate at $i$ has block size the square of the product of all
maximal prime powers assigned elsewhere. Replacing $f$ by
$\sigma\circ f$ leaves that size unchanged at the new position
$\sigma(i)$. By [uniqueness at a fixed size](PartitionOrder.md)
the relation moves from $i$ to $\sigma(i)$. Conversely, the
relations at every position determine the assignment, so this
coordinate rule forces the new assignment to be $\sigma\circ f$.

Define an equivalence on $P$ by

$$
p\sim_f q \quad\Longleftrightarrow\quad f(p)=f(q).
$$

This is the kernel equivalence of $f$. Its quotient maps bijectively
to the range of $f$ by sending a block to its common label.
That range consists exactly of the used coordinates. The kernel
therefore has at most $|I|$ blocks. A permutation fixes the family
exactly when $\sigma\circ f=f$, which requires it to fix the
range pointwise. It can permute the unused coordinates freely.

## Why the kernel classifies the orbit

Relabeling preserves the kernel. Conversely, if $f$ and $g$ have
the same kernel, they induce two injections from the same finite
set of blocks into $I$. Matching the two images block by block
extends to a permutation of $I$, since their complements have equal
size. This permutation takes $f$ to $g$.

Given a partition of $P$ with at most $|I|$ blocks, embed its
block set into $I$ and compose with the quotient map. The resulting
assignment has the given kernel. Taken together, these steps show
that the kernel map descends to a bijection on the quotient.

The Lean construction uses a `Setoid` for each partition of primes
and a separate `Setoid` for the relation of differing by a label
permutation. The map `unlabeledEquiv` has the actual quotient of
families as its domain. Its codomain imposes the cardinality bound
on the quotient of the prime set.

| Lean module | Main results |
| --- | --- |
| [LabelKernels](LabelKernels.lean) | `equal_kernels_iff`, `kernel_blocks`, `label_partition_surjective` |
| [RelabelFamilies](RelabelFamilies.lean) | `relabel_assignment`, `relabel_coordinate`, `relabel_iff`, `family_relabel_mul` |
| [FamilyStabilizers](FamilyStabilizers.lean) | `used_count`, `family_stabilizer`, `support_partition_iff` |
| [UnlabeledFamilies](UnlabeledFamilies.lean) | `orbit_partition_bijective`, `unlabeledEquiv`, `unlabeled_blocks` |

## Independent enumeration

The [Rust verifier](unlabeled_decompositions.rs) uses the labeled
families found by [enumerating quotient tuples](cartesian_decompositions.rs).
For each family and maximal prime power it finds the unique
coordinate whose block size is missing that power. It permutes
the actual list of partition identifiers by every label permutation,
recomputes the assignment and checks equivariance, the stabilizer
criterion and orbit membership. With $k$ labels and $b$ used
positions it checks the stabilizer size $(k-b)!$ and the orbit
size $k!/(k-b)!$.

The verifier records a partition of primes by numbering its blocks
in order of first occurrence. It independently generates all such
words by allowing a prime to join any existing block or begin the
next block, up to the label limit. It compares these words with
the kernels observed in the search. Within a kernel all families
must give the same least orbit representative, and different
kernels must have different representatives.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed. The 410 labeled
families gave 124 orbits across 25 graphs and four label counts.
The run checked 5,599 actions. The table gives orbit counts and
permutation tests **per graph** from the `cartesian_n` lines,
with $n=Q-1$. The field of order eight uses a direct weight graph.
The others use basis-image incidence.

| Field order | Graphs | One label | Two labels | Three labels | Four labels | Actions |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5 | 8 | 1 | 1 | 1 | 1 | 119 |
| 7 | 8 | 1 | 2 | 2 | 2 | 447 |
| 8 | 1 | 1 | 1 | 1 | 1 | 119 |
| 9 | 8 | 1 | 1 | 1 | 1 | 119 |

```text
classes=50 vertices=49 class_pairs=2500 compatible_families=99 unique_witness=98 by_length=[50, 49]
projection_vertices=49 subsets=3 repeated=2 tuples=2501 realizable=149 injective=3 surjective=4 bijective=2
binary_n=7 ordered_tests=4 intersections=2500 singleton_hits=147 complements=2
cartesian_n=7 ordered_families=30 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
weight_control Q=8 vertices=49 graph_autos=1764 partitions=2 checked_blocks=50 order_pairs=4
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384 graph_autos=1536 translations=128 stabilizers=96 conjugations=1536 partitions=24 exceptional_parts=0 checked_blocks=168 order_pairs=72 refinements=48 cross=0
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16] unlabeled=[1, 2, 2, 2] actions=447
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16] unlabeled=[1, 2, 2, 2] actions=447
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16] unlabeled=[1, 2, 2, 2] actions=447
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16] unlabeled=[1, 2, 2, 2] actions=447
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16] unlabeled=[1, 2, 2, 2] actions=447
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16] unlabeled=[1, 2, 2, 2] actions=447
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16] unlabeled=[1, 2, 2, 2] actions=447
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16] unlabeled=[1, 2, 2, 2] actions=447
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296 graph_autos=3456 translations=288 stabilizers=96 conjugations=3456 partitions=48 exceptional_parts=16 checked_blocks=520 order_pairs=288 refinements=144 cross=128
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4] unlabeled=[1, 1, 1, 1] actions=119
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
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
sha256sum LabelKernels.lean RelabelFamilies.lean FamilyStabilizers.lean UnlabeledFamilies.lean unlabeled_decompositions.rs CartesianCounts.lean CartesianFamilies.lean CoordinatePowers.lean
rustc -O --edition 2021 -D warnings unlabeled_decompositions.rs -o "$build/unlabeled_decompositions"
"$build/unlabeled_decompositions"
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
    LabelKernels RelabelFamilies FamilyStabilizers UnlabeledFamilies
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v LabelKernels RelabelFamilies FamilyStabilizers UnlabeledFamilies
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
3d89edf367730b73c81c61cacec86301170dc5969b67712540908beb7d2aee77  LabelKernels.lean
a5a91abb5f37281005404e244530b2d8d1cda0b0acaf8473f6985000caa46f43  RelabelFamilies.lean
ff284ff5c9b5c5bacce2f7bd34cca4dc76e2ab1ca782e91ab17eb6f0bc2196c4  FamilyStabilizers.lean
219225226faa83ff5371a3b19e3f779db0ddfced4365cd87d94b8b083d4cff97  UnlabeledFamilies.lean
42567b22e9a1d0a89104525f4fa9a08dbc1bb6e7b18de2aa4a3662bea6313390  unlabeled_decompositions.rs
7fea6c310fa5cf4ef9a1bd5caa3c9b016cb9932ef9cc78653eba2c00ef8204d4  CartesianCounts.lean
85e77027e8312e3f6a06da12f9d275bfd496417fa1466157845750e67ea27dfd  CartesianFamilies.lean
0492da3454a2e8930ed3ca682a2635bf37a5d87e35bd40156c1989475dc939ac  CoordinatePowers.lean

'ChebyshevLocal.Effective.equal_kernels_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.kernel_blocks' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.label_partition_surjective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.coordinate_relabel' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.relabel_assignment' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.relabel_coordinate' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.relabel_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.family_relabel_one' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.family_relabel_mul' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.used_coordinates_range' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.used_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.family_stabilizer' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.support_partition_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.support_partition_surjective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.orbit_partition_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unlabeled_equiv_apply' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unlabeled_blocks' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying UnlabeledFamilies
replaying FamilyStabilizers
replaying RelabelFamilies
replaying LabelKernels
```

</details>
