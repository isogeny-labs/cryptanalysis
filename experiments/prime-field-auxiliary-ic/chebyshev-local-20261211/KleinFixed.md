# Joint orbits and fixed Klein classes

Let $K$ be a finite field of order $Q$. Put $t=Q-1$, $h=\gcd(2,t)$
and $g=\gcd(3,t)$. A six-vector assigns coefficients to edges of four
labelled vertices. Its weight is the number of nonzero edges. Both
actions allow multiplication of each coefficient by $u v_i v_j$,
where all five scales are units. A joint class allows all vertex
permutations. A Klein class allows those fixing each perfect matching.

Let $m$ be the number of Klein classes inside one joint class, called
its fiber here. The rotation $R$ comes from $(1\,2\,3)$ and the
reflection $S$ from $(0\,1)$. A fixed Klein class can have a
representative that changes under the given vertex permutation.

## Fixed classes inside one fiber

| Fiber size $m$ | Fixed by $R$ | Fixed by $S$ | Fixed by both |
| ---: | ---: | ---: | ---: |
| 1 | 1 | 1 | 1 |
| 2 | 2 | 0 | 0 |
| 3 | 0 | 1 | 0 |
| 6 | 0 | 0 | 0 |

[KleinFixedPoints.lean](KleinFixedPoints.lean) gives a direct
construction. If the odd flip exchanges the two even classes,
a reflection-fixed Klein class would have a fixed even image,
which is impossible. Otherwise the rotation is transitive on the
fiber. For any $a$ there, $Sa$ is $a$, $Ra$ or $R^2a$. In those cases
a fixed class is respectively $a$, $R^2a$ or $Ra$, using
$SR=R^2S$ and $R^3=1$. Starting at a fixed point, reflection exchanges
the other two points of a nontrivial cycle, proving uniqueness.
[pcc:unverified]

[KleinLocalCounts.lean](KleinLocalCounts.lean) uses the
[refinement product](KleinRefinement.md) to read the parity and
rotation counts from $m$. The rotation fixes the entire fiber for
$m=1,2$ and nothing for $m=3,6$. Restricting the reflection-fixed
set to the rotation-fixed set gives the last column. The theorem
`local_symmetries` checks all rows. [pcc:unverified]

## Joint classes by weight

Write $J_m$ for the number of **joint classes** at a given weight
whose fiber has size $m$. The previous [vector table](KleinRefinement.md)
counts each vector in a joint class separately. Here every joint
class contributes once.

| Weight | $J_1$ | $J_2$ | $J_3$ | $J_6$ |
| ---: | ---: | ---: | ---: | ---: |
| 0 | 1 | 0 | 0 | 0 |
| 1 | 0 | 0 | 1 | 0 |
| 2 | 0 | 0 | 2 | 0 |
| 3 | 2 | 0 | 0 | 1 |
| 4 | 0 | 0 | $1+h$ | $(t-h)/2$ |
| 5 | 0 | 0 | $h$ | $(t-h)/2$ |
| 6 | 1 | $(g-1)/2$ | $t-1$ | $(t^2-3t+3-g)/6$ |

[JointMultiplicityCounts.lean](JointMultiplicityCounts.lean) counts
the even classes lying above each joint class. Let $U,V$ count even
classes with one and three Klein classes respectively. Let $D$ count
joint classes splitting by parity. Then
$$
U=J_1+2J_2,\qquad V=J_3+2J_6,\qquad D=J_2+J_6.
$$
The [two-class criterion](TwoKleinClasses.lean) forces full support.
At full support the all-ones vector represents the unique joint class
with $m=1$. Thus $J_2=(g-1)/2$ there because $U=g$. The three
identities now determine the other entries. The theorem
`joint_part_histogram` applies to arbitrary natural weights and
multiplicities, and `joint_table` in
[KleinFixedHistograms.lean](KleinFixedHistograms.lean) verifies the
simplified table, including the small fields. [pcc:unverified]

## Fixed Klein classes by weight

The three counts are $J_1+2J_2$, $J_1+J_3$ and $J_1$ in that order.
The theorem `fixed_table` gives the following histograms for weights
zero through six. There are exactly four common fixed classes over
every finite field. [pcc:unverified]

| Symmetry | 0 | 1 | 2 | 3 | 4 | 5 | 6 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Rotation | 1 | 0 | 0 | 2 | 0 | 0 | $g$ |
| Reflection | 1 | 1 | 2 | 2 | $1+h$ | $h$ | $t$ |
| Both | 1 | 0 | 0 | 2 | 0 | 0 | 1 |

## Independent checks

[klein_fixed.rs](klein_fixed.rs) generates the joint and Klein
partitions using adjacent swaps and double transpositions respectively,
with individual scales for both. It checks the two induced maps on
every vector. For each Klein representative it also enumerates all
four allowed permutations and all five scales. It tests whether the
rotated and reflected representatives occur among these images and
compares the two membership flags with the generated partition.
The program checks each local count and every cell of both weight
tables. The extension fields use $i^2=i+1$ over the binary field and
$i^2=-1$ over the ternary field. [pcc:unverified]

Rust 1.78.0 and 1.100.1 agreed on 669,604 vectors, 119 joint classes,
400 Klein classes and 20,626,608 tuple images. The arrays below sum
the two histograms over all weights. [pcc:unverified]

```text
Q vectors joint klein joint_by_size_1_2_3_6 fixed_R_S_both tuple_images
2 64 11 28 [4, 0, 6, 1] [4, 10, 4] 112
3 729 14 37 [4, 0, 9, 1] [4, 13, 4] 4736
4 4096 16 48 [4, 1, 8, 3] [6, 12, 4] 46656
5 15625 19 61 [4, 0, 11, 4] [4, 15, 4] 249856
7 117649 26 93 [4, 1, 13, 8] [6, 17, 4] 2892672
9 531441 33 133 [4, 0, 15, 14] [4, 19, 4] 17432576
```

## Reproduction

Use Lean 4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
Set `MATHLIB_PROJECT` to the absolute path of the
[pinned Lake project](README.md#reproduction) and run from the repository
root. The commands rebuild dependencies. Local replay used cached
imports and a fresh output directory for the four new modules. [pcc:unverified]

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum KleinFixedPoints.lean KleinLocalCounts.lean JointMultiplicityCounts.lean KleinFixedHistograms.lean klein_fixed.rs RefinementCounts.lean TwoKleinClasses.lean KleinReflection.lean KleinSplitting.lean
rustc -O --edition 2021 -D warnings klein_fixed.rs -o "$build/klein_fixed"
"$build/klein_fixed"
cd "$MATHLIB_PROJECT"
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
    KleinFixedPoints KleinLocalCounts JointMultiplicityCounts KleinFixedHistograms
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v KleinFixedPoints KleinLocalCounts JointMultiplicityCounts KleinFixedHistograms
```

<details>
<summary>SHA-256 checksums, theorem audits and kernel replay</summary>

```text
a5bf9dd69ba5ee694570b60b1faaaa2a4e6edfe350ec22c526e67a05d1302cde  KleinFixedPoints.lean
c236c903b5c229ff05afd034a2981ad570db75136e77f51dd619b0ea1851085f  KleinLocalCounts.lean
53e9de64cdbb7e8f213ec50c76511969297c22d4581b7e213617efcb4b6ad29d  JointMultiplicityCounts.lean
4c88aba52050afba61f61b06c75a6273eb7c072150f87b1e7b5b01e688572f13  KleinFixedHistograms.lean
4220be40208811af86c84945d23c70572f5862c3c116b1271ad834f9b3ee2aef  klein_fixed.rs
2753ba7ac8b86f61d9351751031e85bf88c521e8ce66e6be29eed3afa8368497  RefinementCounts.lean
4d740ae2d7261d84b218653df057cac79e72d94f20811de1543ad73d8d1fb307  TwoKleinClasses.lean
be9fba81de2dc79772d57c6db07853f79be8129b25b46762dc4ff17de249e002  KleinReflection.lean
4227b93ff2df64707205e1591538f81c66348999ae1584a1c5344dd3c5b91e6e  KleinSplitting.lean

'ChebyshevLocal.reflect_rotate' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.reflect_rotate_twice' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.flip_single' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.rotation_single' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.reflection_single' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.reflection_exists' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.reflection_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.unique_tally' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.reflection_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.parity_from_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.rotation_from_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.rotation_restriction' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.rotation_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.reflection_by_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.common_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.local_symmetries' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.part_union' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.parity_lift_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_single_margin' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_triple_margin' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.parity_split_margin' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.joint_pair_full' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.unit_joint' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.joint_unit_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.joint_pair_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.joint_part_histogram' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.rotation_histogram' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixed_selection' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.reflection_histogram' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.common_histogram' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.joint_table_entries' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.joint_table' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixed_table' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying KleinFixedHistograms
replaying JointMultiplicityCounts
replaying KleinLocalCounts
replaying KleinFixedPoints
```

</details>
