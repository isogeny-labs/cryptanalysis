# Labeled Cartesian decompositions of the vertex set

Let $K$ be a field of order $Q\ge5$, put $n=Q-1$, and let $P$
be the set of distinct prime divisors of $n$. Fix $H\le S_4$ and
a three-cycle $h$ conjugate in $H$ to its inverse. Let $X$ be
the vertex set of the [graph of joins](JoinAdjacency.md) over
$\langle h\rangle$. It has $n^2$ vertices.

For a nonempty finite label set $I$, consider indexed families of
invariant equivalences $R_i$ for which the [quotient projection](QuotientTuples.md)

$$
X\longrightarrow\prod_{i\in I} X/R_i,\qquad x\longmapsto ([x]_{R_i})_{i\in I}
$$

is bijective. We count the families of relations. Permuting the
labels can change a family. A quotient with only one class is
allowed. The question concerns the vertex set and makes no
assumption that adjacency factors as a Cartesian product of graphs.

**Theorem.** These families correspond bijectively to functions
$f:P\to I$. The block size of coordinate $i$ is

$$
m_i=\left(\prod_{\substack{p\in P\\f(p)\ne i}}p^{v_p(n)}\right)^2.
$$

An unused label gives exactly the universal relation. The number
of labeled families is $|I|^{\omega(n)}$, where $\omega(n)=|P|$.
For two labels this specializes to the
[complementary pair theorem](ComplementPairs.md).

For example, with six units and three labels, assign two to the
first label and three to the second. The block sizes are nine,
four and thirty-six, respectively. The quotient sizes are four,
nine and one. Assigning both primes to the first label instead
gives equality there and the universal relation at both remaining
labels.

## Recovering the assignment

By the quotient tuple theorem, bijectivity is equivalent to

$$
\gcd_{i\in I}m_i=1,\qquad
\operatorname{lcm}(m_i,m_j)=n^2\quad(i\ne j).
$$

Each $m_i$ divides $n^2$ by the [size spectrum](PartitionOrder.md).
Given $p\in P$, the gcd condition supplies a label $i$ with
$p\nmid m_i$. At each other label $j$, the lcm condition forces
the exponent of $p$ in $m_j$ to equal its full exponent in $n^2$.
Thus the missing label is unique. Set $f(p)=i$. This determines
every exponent in each $m_j$, including zero exponents for primes
outside $P$, and gives the displayed formula. With just one
label, the gcd condition already forces block size one.

## Realizing every assignment

For any function $f$, the product inside the square divides $n$.
By the size spectrum there is exactly one invariant partition
of the prescribed size at each label. No prime divides all these
sizes. Indeed any such prime would divide $n$ and would be absent
at its assigned label. Every pair of distinct labels contains the
full power of each prime in at least one of its two sizes. Their
lcm is consequently $n^2$. The quotient projection is bijective.

The inverse constructions give the Lean equivalence `cartesianEquiv`.
Class sizes are uniform, so the equivalence is independent of the
vertex used to measure them. A coordinate has size $n^2$ precisely
when every prime is assigned elsewhere. Uniqueness at that size
identifies the universal relation, including when several labels
are unused. Counting all functions gives the formula.

| Lean module | Main results |
| --- | --- |
| [CoordinatePowers](CoordinatePowers.lean) | `coordinate_exponent`, `coordinate_injective`, `coordinate_dvd` |
| [AllocationCriteria](AllocationCriteria.lean) | `allocated_lcm`, `allocated_gcd`, `allocation_of_sizes` |
| [CartesianFamilies](CartesianFamilies.lean) | `cartesian_iff_allocation`, `realize_assignment`, `cartesianEquiv` |
| [CartesianCounts](CartesianCounts.lean) | `cartesian_size_formula`, `unused_iff_universal`, `cartesian_equiv_independent`, `cartesian_count` |

## Independent enumeration

The [Rust verifier](cartesian_decompositions.rs) extends the
[binary tests](partition_complements.rs). For each length from
one to four, it enumerates every ordered list of recovered
partitions with repetition. It collects the distinct label tuples
attained by the vertices and separately multiplies the numbers of
classes to obtain the target size. Equality of the attained count
with both the source and target sizes tests bijectivity.

An independent loop factors $n$ by trial division and assigns
each maximal prime power to one label. It looks up the predicted
partition at each position by its squared product of other prime
powers. The verifier rejects duplicate predictions and compares
the full sets of ordered lists.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed on 16,142 ordered
families across 25 graphs. The 410 bijective projections matched
the assignments exactly. The order-eight control uses a direct
weight graph. The others use basis-image incidence. The table
gives counts **per graph** from the `cartesian_n` lines, with
$n=Q-1$.

| Field order | Graphs | Lists tested | One label | Two labels | Three labels | Four labels |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5 | 8 | 120 | 1 | 2 | 3 | 4 |
| 7 | 8 | 1,554 | 1 | 4 | 9 | 16 |
| 8 | 1 | 30 | 1 | 2 | 3 | 4 |
| 9 | 8 | 340 | 1 | 2 | 3 | 4 |

```text
classes=50 vertices=49 class_pairs=2500 compatible_families=99 unique_witness=98 by_length=[50, 49]
projection_vertices=49 subsets=3 repeated=2 tuples=2501 realizable=149 injective=3 surjective=4 bijective=2
binary_n=7 ordered_tests=4 intersections=2500 singleton_hits=147 complements=2
cartesian_n=7 ordered_families=30 decompositions=10 by_arity=[1, 2, 3, 4]
weight_control Q=8 vertices=49 graph_autos=1764 partitions=2 checked_blocks=50 order_pairs=4
Q=2 distinct=8 orbits=5 maps=143 lifts=32 separate=16 eligible=16 inverters=48 incidences=16 central=5 products=30 normalizers=8 commutators=180 twists=48 pairs=0 intermediate=16 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=48 stable=30 classes=10 conjugates=16 checks=96 same_only=0 same_extra=0 different_only=0 different_extra=6 triple_checks=0 joint=0 pairwise_only=0 line_extensions=0 exceptional=0 projections=8 singletons=8 lines=0 sign_cliques=0 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
Q=3 distinct=128 orbits=20 maps=2288 lifts=128 separate=64 eligible=64 inverters=768 incidences=256 central=80 products=480 normalizers=32 commutators=11520 twists=3072 pairs=192 intermediate=512 flags=672 point_pairs=672 line_pairs=672 complements=96 autos=768 images=192 kernels=128 ambient=768 stable=120 classes=80 conjugates=512 checks=12288 same_only=0 same_extra=48 different_only=0 different_extra=96 triple_checks=32 joint=0 pairwise_only=32 line_extensions=0 exceptional=32 projections=8 singletons=0 lines=0 sign_cliques=8 max_triangles=0 largest=8 candidates=0 false_hits=0 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
Q=4 distinct=72 orbits=5 maps=11583 lifts=864 separate=432 eligible=144 inverters=432 incidences=144 central=45 products=270 normalizers=72 commutators=14580 twists=432 pairs=0 intermediate=144 flags=0 point_pairs=0 line_pairs=0 complements=0 autos=0 images=0 kernels=0 ambient=3888 stable=270 classes=10 conjugates=144 checks=7776 same_only=72 same_extra=216 different_only=324 different_extra=162 triple_checks=672 joint=72 pairwise_only=144 line_extensions=0 exceptional=0 projections=8 singletons=0 lines=72 sign_cliques=0 max_triangles=144 largest=216 candidates=216 false_hits=144 directions=0 line_tests=0 block_line=0 graph_autos=0 translations=0 stabilizers=0 conjugations=0 partitions=0 exceptional_parts=0 checked_blocks=0 order_pairs=0 refinements=0 cross=0
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4]
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4]
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4]
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4]
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4]
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4]
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4]
classes=21 vertices=16 class_pairs=441 compatible_families=73 unique_witness=64 by_length=[21, 36, 16]
projection_vertices=16 subsets=7 repeated=3 tuples=442 realizable=94 injective=5 surjective=6 bijective=2
binary_n=4 ordered_tests=9 intersections=441 singleton_hits=80 complements=2
cartesian_n=4 ordered_families=120 decompositions=10 by_arity=[1, 2, 3, 4]
Q=5 distinct=512 orbits=20 maps=36608 lifts=512 separate=256 eligible=256 inverters=3072 incidences=1024 central=320 products=1920 normalizers=128 commutators=184320 twists=12288 pairs=768 intermediate=2048 flags=2688 point_pairs=2688 line_pairs=2688 complements=384 autos=3072 images=768 kernels=512 ambient=12288 stable=480 classes=80 conjugates=2048 checks=196608 same_only=384 same_extra=576 different_only=768 different_extra=768 triple_checks=4480 joint=384 pairwise_only=384 line_extensions=384 exceptional=128 projections=8 singletons=0 lines=96 sign_cliques=32 max_triangles=256 largest=128 candidates=96 false_hits=0 directions=24 line_tests=1152 block_line=384 graph_autos=1536 translations=128 stabilizers=96 conjugations=1536 partitions=24 exceptional_parts=0 checked_blocks=168 order_pairs=72 refinements=48 cross=0
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16]
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16]
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16]
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16]
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16]
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16]
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16]
classes=65 vertices=36 class_pairs=4225 compatible_families=1755 unique_witness=1584 by_length=[65, 325, 597, 516, 216, 36]
projection_vertices=36 subsets=63 repeated=6 tuples=193946 realizable=1820 injective=45 surjective=16 bijective=4
binary_n=6 ordered_tests=36 intersections=4225 singleton_hits=540 complements=4
cartesian_n=6 ordered_families=1554 decompositions=30 by_arity=[1, 4, 9, 16]
Q=7 distinct=1152 orbits=20 maps=185328 lifts=3456 separate=1728 eligible=576 inverters=6912 incidences=2304 central=720 products=4320 normalizers=288 commutators=933120 twists=27648 pairs=1728 intermediate=4608 flags=6048 point_pairs=6048 line_pairs=6048 complements=864 autos=6912 images=1728 kernels=1152 ambient=62208 stable=1080 classes=80 conjugates=4608 checks=995328 same_only=2880 same_extra=2160 different_only=5184 different_extra=2592 triple_checks=57120 joint=2880 pairwise_only=1440 line_extensions=8640 exceptional=288 projections=8 singletons=0 lines=144 sign_cliques=72 max_triangles=1152 largest=144 candidates=144 false_hits=0 directions=24 line_tests=2592 block_line=1296 graph_autos=3456 translations=288 stabilizers=96 conjugations=3456 partitions=48 exceptional_parts=16 checked_blocks=520 order_pairs=288 refinements=144 cross=128
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4]
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4]
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4]
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4]
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4]
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4]
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4]
classes=85 vertices=64 class_pairs=7225 compatible_families=585 unique_witness=512 by_length=[85, 228, 208, 64]
projection_vertices=64 subsets=15 repeated=4 tuples=15418 realizable=670 injective=9 surjective=8 bijective=2
binary_n=8 ordered_tests=16 intersections=7225 singleton_hits=448 complements=2
cartesian_n=8 ordered_families=340 decompositions=10 by_arity=[1, 2, 3, 4]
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
sha256sum CoordinatePowers.lean AllocationCriteria.lean CartesianFamilies.lean CartesianCounts.lean cartesian_decompositions.rs PrimeAllocations.lean TupleSurjection.lean SizeSpectrum.lean
rustc -O --edition 2021 -D warnings cartesian_decompositions.rs -o "$build/cartesian_decompositions"
"$build/cartesian_decompositions"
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
    CoordinatePowers AllocationCriteria CartesianFamilies CartesianCounts
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v CoordinatePowers AllocationCriteria CartesianFamilies CartesianCounts
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
0492da3454a2e8930ed3ca682a2635bf37a5d87e35bd40156c1989475dc939ac  CoordinatePowers.lean
0f426f63af928883c27a56619530caa949396484f63d2c642e3e813f3a211687  AllocationCriteria.lean
85e77027e8312e3f6a06da12f9d275bfd496417fa1466157845750e67ea27dfd  CartesianFamilies.lean
7fea6c310fa5cf4ef9a1bd5caa3c9b016cb9932ef9cc78653eba2c00ef8204d4  CartesianCounts.lean
50ab1a592a93652200dc01a0c6888045d0789d1d57d4d33c2ecae6733a0e0325  cartesian_decompositions.rs
3a0694e8030bb540dc64468a48037efd3ff0e9c5453d4e5ba4cc17691dcbc401  PrimeAllocations.lean
89905111f80cb43bf826a030857c50d184f4fae051f881cb44bbda433cca281d  TupleSurjection.lean
84f1f98be8be6120bdc3b27a8624d47affc3caf7a990e89ce13c5fcd0ff88311  SizeSpectrum.lean

'ChebyshevLocal.Effective.other_subset' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.other_mem' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.coordinate_dvd' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.coordinate_nonzero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.coordinate_primes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.coordinate_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.allocated_exponents' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.coordinate_exponent' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.outside_exponent' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.allocated_lcm' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.allocated_full' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.allocated_gcd' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.missing_prime' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.allocation_of_sizes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cartesian_iff_allocation' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.realize_assignment' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.family_assignment' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cartesian_sizes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cartesian_size_formula' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unused_iff_universal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cartesian_equiv_independent' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.cartesian_count' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying CartesianCounts
replaying CartesianFamilies
replaying AllocationCriteria
replaying CoordinatePowers
```

</details>
