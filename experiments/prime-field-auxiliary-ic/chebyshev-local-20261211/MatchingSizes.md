# Orbit sizes and stabilizers for a fixed matching

Let $K$ be a finite field of order $Q$, and put $t=Q-1$. Label the
coordinates of $q\in K^6$ by $01,02,03,12,13,23$. Write $S$ for the
nonzero coordinates. Of the opposite pairs $(01,23),(02,13),(03,12)$,
let $c$ count those with both edges in $S$ and $d$ those with exactly
one. Define

$$
e=|S|-\max(c-1,0),\qquad
w=2^{\min(d,2)},\qquad m=\mathrm{directMatching}(q).
$$

The [direct matching test](MatchingCriterion.md) gives $m=1$ when the
second and third pairs have equal occupancy and their products are
equal, or when they have equal occupancy, their products are negatives
of one another and the first product vanishes. In all other cases $m=2$.

| Permutations allowed alongside diagonal scales | Vectors in orbit | Fixing tuples |
| --- | ---: | ---: |
| Preserve each opposite pair (Klein) | $w t^e$ | $4t^5/(w t^e)$ |
| Preserve the first pair (matching) | $m w t^e$ | $8t^5/(m w t^e)$ |

The quotients are exact integers. For example, the zero vector has one
image in either action, so every tuple fixes it. For full support the
Klein size is $t^4$. The matching size doubles precisely when the last
two products differ. This illustrates why only the Klein size can always
be read from support alone.

## Derivation

The diagonal action multiplies edge $ij$ by $u v_i v_j$, with all
parameters nonzero. By [the diagonal orbit law](OrbitSizes.lean) its
orbit has $t^e$ elements. Each opposite product acquires the same
factor $u^2 v_0 v_1 v_2 v_3$. A Klein permutation preserves all three
products exactly. By the diagonal classification (`fixed_products`)
it fixes the diagonal class exactly when it preserves the support.

[pcc:unverified] The three double transpositions each swap the edges within two opposite
pairs and leave the third pair alone. Together with the identity, these
give exactly the even subsets of pairs to swap. On a partially occupied
pair a swap changes the support. On the other pairs it does nothing to
the support. Consequently the number of permutations fixing the
diagonal class is four, two or one as $d$ is zero, one or at least two.
Lean checks the support calculation on all masks and proves that the
four permutations exhaust the subgroup. Right multiplication by a
transporter identifies the stabilizer with any fiber over a class in the
orbit. Thus there are $w$ diagonal classes, each of size $t^e$ by
relabeling. This proves the first orbit count.

In the [matching quotient](MatchingOrbits.md), the swap of vertices
$0,1$ acts on Klein classes by reflection. On vectors, applying this
same swap gives an explicit bijection from the fiber over a class to
the fiber over its reflection. Summing over the one or two distinct
classes gives the second orbit count, including the reflection-fixed
case.

For either subgroup $H$, count actual tuples in $H\times(K^\times)^5$.
A tuple $(s,g)$ first reads edges at the permuted vertex indices, then
rescales. Postcomposing a tuple $(h,b)$ by $(s,g)$ gives

$$
(hs,\ g\cdot(b_0,b_{\rm vert}\circ s)),
$$

where $b_0$ is the common scale and $b_{\rm vert}$ is the vertex
function. This permutes the tuple space. If $(s,g)$ carries $q$ to $r$,
injectivity on vectors shows that this permutation identifies tuples
fixing $q$ with those carrying $q$ to $r$. Counting each fiber gives
the products $4t^5$ and $8t^5$. This counts different choices of
scales separately even if they induce identical transformations.

## Proof map

All entries below were built and replayed. No restriction on the
characteristic is needed. The formulas with `directMatching` accept
any decidable equality on the field.

| Source | Declarations | Scope |
| --- | --- | --- |
| [KleinWidth](KleinWidth.lean) | `klein_stable_iff`, `klein_mask_product`, `klein_width_product`, `klein_image_source` | All fields and all supports |
| [KleinWidth](KleinWidth.lean) | `klein_width` | Diagonal class count over a finite field |
| [MatchingSizes](MatchingSizes.lean) | `klein_equal_sizes`, `reflectVectors`, `reflect_vectors_apply`, `matching_equal_sizes` | Fiber bijections and equal cardinalities over any field |
| [MatchingSizes](MatchingSizes.lean) | `klein_size`, `klein_size_support`, `matching_size`, `matching_size_direct` | Every vector over a finite field |
| [SubgroupStabilizers](SubgroupStabilizers.lean) | `subgroup_apply`, `subgroup_fiber`, `subgroup_product` | Any vertex subgroup, with finiteness and a complete orbit classifier for the product |
| [SubgroupStabilizers](SubgroupStabilizers.lean) | `klein_stabilizer`, `matching_stabilizer`, `klein_fixers`, `matching_fixers` | Both products and quotients over finite fields |

## Independent checks

[pcc:unverified] [The standalone Rust check](matching_sizes.rs) traverses
three partitions using individual scale and permutation generators.
It checks the formulas and the reflection map on every vector. For each
Klein representative it independently enumerates every permutation
preserving the chosen matching and every scale tuple. Even permutations
in that list give exactly the Klein subgroup. The representative list
covers every matching orbit, including both halves when it splits.
The extension fields use $i^2=i+1$ over the binary field and $i^2=-1$
over the ternary field.

[pcc:unverified] The two runs with Rust 1.78.0 and 1.100.1 agreed exactly.
Each checked 669,604 vectors and 41,253,216 tuples with no failures.
`orbits` lists diagonal, Klein and matching counts. `fixes` sums the two
fixer counts over the same Klein representatives. The work counts
describe verification only. These results concern finite group actions
and imply no cryptographic performance claim.

```text
Q=2 vectors=64 orbits=64/28/19 tuples=224 fixes=64/88
Q=3 vectors=729 orbits=76/37/25 tuples=9472 fixes=558/824
Q=4 vectors=4096 orbits=90/48/30 tuples=93312 fixes=2484/3852
Q=5 vectors=15625 orbits=106/61/38 tuples=499712 fixes=7948/13120
Q=7 vectors=117649 orbits=144/93/55 tuples=5785344 fixes=46314/81624
Q=9 vectors=531441 orbits=190/133/76 tuples=34865152 fixes=172824/315584
```

## Reproduction

[pcc:unverified] Start at the repository root with `MATHLIB_PROJECT`
set to the [pinned Lake project](README.md#reproduction), Lean 4.35.0
and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
The local run built the three new modules in a fresh directory using
previously built imports. The commands below rebuild the imports too.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum KleinWidth.lean MatchingSizes.lean SubgroupStabilizers.lean matching_sizes.rs MatchingVectors.lean MatchingClasses.lean JointStabilizers.lean KleinBurnside.lean
rustc -O --edition 2021 -D warnings matching_sizes.rs -o "$build/matching_sizes"
"$build/matching_sizes"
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
    KleinFixedPoints KleinLocalCounts JointMultiplicityCounts KleinFixedHistograms \
    MatchingGroup MatchingClasses MatchingFibers MatchingPolynomial \
    MatchingLifts DirectMatching MatchingMaskCounts MatchingVectors \
    KleinWidth MatchingSizes SubgroupStabilizers
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v KleinWidth MatchingSizes SubgroupStabilizers
```

<details>
<summary>Source hashes, axiom reports and kernel replay</summary>

```text
788043323ef5c2a66b16b55d46872f337eb41c049a30a723e509ff5597a9ed8b  KleinWidth.lean
05b7cac7ea5754bab7963e9a4200a8fe9ce228763d8ccb9a879166811667e235  MatchingSizes.lean
986a981893ef0de6ae222a9eb2de0a1a81a726f31d4d6f23a72d478a1b9c5497  SubgroupStabilizers.lean
5afe3a77bf94cc28c5803692eb58c29736ba3314e21cf8b3e9bdeca129d08096  matching_sizes.rs
23714e91aa256e71141941950daaf8abc5249569bc845ce4c5402c42e42b8856  MatchingVectors.lean
209dcc779fcad9bf056499045f82e36f1447137e1af3dd9e6287c31ba59e35f8  MatchingClasses.lean
3ce54fb9cb3c0931fa0db1a0abef5333c8dce333f468508d70849419a287adee  JointStabilizers.lean
e3b0f445228355dba68c6bbc649891ec374ab6fe6ef7ec9a3e9767c2856a36ed  KleinBurnside.lean

'ChebyshevLocal.enumerateKlein_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_stable_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_mask_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_width_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_image_source' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_width' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.reflect_vectors_apply' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_equal_sizes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_equal_sizes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_diagonal_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_size_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_size_direct' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.subgroup_apply' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.subgroup_fiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.subgroup_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_stabilizer' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_stabilizer' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_size_pos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_size_pos' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_fixers' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_fixers' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying SubgroupStabilizers
replaying MatchingSizes
replaying KleinWidth
```

</details>
