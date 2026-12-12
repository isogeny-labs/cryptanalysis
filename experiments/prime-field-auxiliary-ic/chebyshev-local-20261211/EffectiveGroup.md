# The group of normalized six-vector transformations

For a field $K$ and any subgroup $H$ of the vertex permutations of
the tetrahedron, the distinct permutation-and-scale transformations
form a group isomorphic to

$$
(K^\times)^4\rtimes_\alpha H.
$$

The four diagonal coordinates are a common scale and three free
vertex scales. The remaining vertex scale is fixed at one by the
[normalization](EffectiveTuples.md). This result applies in all
characteristics, including the binary field where the diagonal group
is trivial. The Lean isomorphism `Effective.splitIso` uses Mathlib's
`SemidirectProduct`.

## Composition convention

Write $P_s(q)_{ij}=q_{s(i)s(j)}$ for relabeling and
$D_{u,v}(q)_{ij}=u v_i v_j q_{ij}$ for rescaling. A normalized tuple
$x=(s,u,v)$ acts by $D_{u,v} P_s$ and has $v_0=1$.
Multiplication of transformations means ordinary function composition,
so $xy$ acts by $y$ first. Index substitution gives
$P_s P_r=P_{rs}$. For $y=(r,a,w)$ this gives the raw product

$$
(rs,\ ua,\ i\mapsto v_i w_{s(i)}).
$$

Normalize a raw tuple by multiplying its common scale by the square of
its vertex-zero scale and dividing every vertex scale by that scale.
The normalized product therefore has common scale $ua w_{s(0)}^2$
and vertex scales $v_i w_{s(i)}/w_{s(0)}$. For the inverse, normalize

$$
(s^{-1},\ u^{-1},\ i\mapsto v_{s^{-1}(i)}^{-1}).
$$

These formulas implement composition and inversion on six-vectors.
The action of normalized tuples is injective by the preceding
classification. Hence associativity, the two identity laws and the
inverse law follow from the corresponding function equalities.
The resulting action is faithful.

## Projection and unique factors

The projection is $\pi(x)=s^{-1}$. The inverse is essential because
$(rs)^{-1}=s^{-1}r^{-1}$. The section $R_h=P_{h^{-1}}$ is a
homomorphism with $\pi(R_h)=h$, proving surjectivity.

For $d=(u,v_1,v_2,v_3)$ put $v_0=1$ and write $D_d=D_{u,v}$.
The diagonal embedding multiplies coordinates componentwise. It is
injective since reading the four scales recovers $d$. Every normalized
tuple factors as $D_d R_h$ with $h=\pi(x)$ and $d$ its four scales.
The projection determines $h$ and cancellation then determines $d$.
The kernel is exactly the diagonal embedding. Lean supplies both a
multiplicative equivalence with this kernel and a coordinate
bijection for the whole group.

## Conjugation and the split product

Relabeling sends the list of vertex scales to $v_{h^{-1}(i)}$.
The scale now at zero is $c=v_{h^{-1}(0)}$. Restoring normalization
gives the automorphism

$$
\alpha_h(d)=\left(u c^2,\
 \frac{v_{h^{-1}(1)}}c,\
 \frac{v_{h^{-1}(2)}}c,\
 \frac{v_{h^{-1}(3)}}c\right).
$$

Indeed $R_h D_d R_h^{-1}=D_{\alpha_h(d)}$. Conjugation preserves
products and composes in the indicated order. The diagonal embedding
is injective, so $\alpha$ is a homomorphism into the automorphism
group with inverse action given by $h^{-1}$. Moving the diagonal
factor across the section now gives

$$
(d,g)(e,h)=(d\,\alpha_g(e),gh),\qquad
(d,g)^{-1}=(\alpha_{g^{-1}}(d^{-1}),g^{-1}).
$$

The map $(d,g)\mapsto D_d R_g$ respects these products. Its inverse
reads the normalized diagonal coordinates and the inverse of the
stored permutation.

## Proof map

All results below were built for an arbitrary field and vertex
subgroup. Finiteness enters only in the independent tests.
Declaration names are in `ChebyshevLocal.Effective`.

| Source | Checked declarations | Result |
| --- | --- | --- |
| [EffectiveGroup](EffectiveGroup.lean) | `run_compose`, `run_reverse`, `run_injective`, `instGroup`, `instMulActionSix`, `instFaithfulSMulSix` | Group laws, function composition, inverses and faithful action |
| [EffectiveGroup](EffectiveGroup.lean) | `projection`, `sectionMap`, `projection_section`, `projection_surjective` | Split projection onto the vertex subgroup |
| [EffectiveDiagonal](EffectiveDiagonal.lean) | `diagonalMap`, `factorization`, `splitCoords`, `kernel_image`, `kernelIso` | Four independent scales, kernel and factors |
| [EffectiveConjugation](EffectiveConjugation.lean) | `reanchor_action`, `section_diagonal`, `conjugate_diagonal`, `diagonalAction`, `split_product` | Restoring normalization, automorphisms and multiplication |
| [EffectiveSplit](EffectiveSplit.lean) | `splitIso`, `unique_factors`, `product_coords`, `inverse_coords` | Semidirect product isomorphism and coordinate laws |

## Independent checks

[The Rust test](effective_group.rs) records the six images of the
coordinate basis vectors. Each image is stored as the index and value
of its single nonzero entry. It compares composition of these images
with both the normalized product and split coordinates. For the full
vertex group it enumerates every normalized element, checks distinct
images, tests both inverse orders, recovers both factors and checks
conjugation. The extension fields use $i^2=i+1$ over the binary field
and $i^2=-1$ over the ternary field.

[pcc:unverified] The runs with Rust 1.78.0 and 1.100.1 agreed with
no mismatches. Each checked 137,904 elements and 11,637,120 products.
For orders 2, 3 and 4 every ordered pair was checked. For orders
5, 7 and 9 each element was multiplied on both sides by each adjacent
vertex transposition and each nonidentity single-coordinate scale.
The latter tests cover generators and do not exhaust the multiplication
table. The group proof is universal. No cryptographic performance
result follows from these checks.

```text
Q=2 maps=24 composition_checks=576
Q=3 maps=384 composition_checks=147456
Q=4 maps=1944 composition_checks=3779136
Q=5 maps=6144 composition_checks=184320
Q=7 maps=31104 composition_checks=1430784
Q=9 maps=98304 composition_checks=6094848
```

## Reproduction

[pcc:unverified] From the repository root, set `MATHLIB_PROJECT` to
the [pinned Lake project](README.md#reproduction), Lean 4.35.0 with
Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`. The local run
built the Mathlib semidirect product module and rebuilt all four new
modules in a fresh directory using cached local imports. This recipe
also rebuilds the local imports.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum EffectiveGroup.lean EffectiveDiagonal.lean EffectiveConjugation.lean EffectiveSplit.lean effective_group.rs EffectiveStabilizers.lean NormalizeTuples.lean SubgroupStabilizers.lean JointStabilizers.lean
rustc -O --edition 2021 -D warnings effective_group.rs -o "$build/effective_group"
"$build/effective_group"
cd "$MATHLIB_PROJECT"
lake build Mathlib.GroupTheory.SemidirectProduct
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
    EffectiveGroup EffectiveDiagonal EffectiveConjugation EffectiveSplit
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v EffectiveGroup EffectiveDiagonal EffectiveConjugation EffectiveSplit
```

<details>
<summary>Source hashes, axiom reports and kernel replay</summary>

```text
4cc721a3c51ff4aabca956ca8d485942645b0f4a7ef7a62d063f42f39a853130  EffectiveGroup.lean
e5c9f2d14573590c30036fa98edabd489e340ef8955613db7c010839983ae209  EffectiveDiagonal.lean
38025adb42a300dbcc0edac2de3abd49efb4e96dd1d4077b93b95f9d4bb7a6f1  EffectiveConjugation.lean
3f0f9a33296893d7e21b04fca444404bd1cb8fa494efecbc815d5409d7528f67  EffectiveSplit.lean
6366d33eefd1e1d0f07f3c22cef6b5c99b6ad159bf21c20802e52b17b363d660  effective_group.rs
b3f181a2d13bc39c0266eadd5efe829f111c610a4817fbb98bfa46882cba1cfe  EffectiveStabilizers.lean
0b9c115d8d1eeaaedfe26b5b27cd87ca8433340449d68dede5b6122d6ab90862  NormalizeTuples.lean
986a981893ef0de6ae222a9eb2de0a1a81a726f31d4d6f23a72d478a1b9c5497  SubgroupStabilizers.lean
3ce54fb9cb3c0931fa0db1a0abef5333c8dce333f468508d70849419a287adee  JointStabilizers.lean

'ChebyshevLocal.Effective.run_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.run_unit' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.run_compose' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.run_reverse' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.run_mul' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.run_pure' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projection_section' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projection_surjective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.expand_read' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.expand_mul' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.run_diagonal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.diagonal_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projection_diagonal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.diagonal_section' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.factorization' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.kernel_image' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.reanchor_action' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.section_diagonal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.conjugate_diagonal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.transport_one' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.transport_comp' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.transport_mul' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.split_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.instGroup' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.instMulActionSix' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.instFaithfulSMulSix' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.projection' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.sectionMap' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.diagonalMap' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.kernelIso' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.splitCoords' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.diagonalAction' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.splitIso' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unique_factors' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.product_coords' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.inverse_coords' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying EffectiveSplit
replaying EffectiveConjugation
replaying EffectiveDiagonal
replaying EffectiveGroup
```

</details>
