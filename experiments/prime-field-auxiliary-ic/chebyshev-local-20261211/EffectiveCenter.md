# Centers of the effective six-vector groups

Let $K$ be a field of order $Q$, $t=Q-1$ and $g=\gcd(2,t)$.
Use the [split coordinates](EffectiveGroup.md) $(d,h)$ with vertex
permutation $h$ and normalized diagonal coordinates $d=(u,a,b,c)$.
The common scale is $u$ and the four vertex scales are $(1,a,b,c)$.
For $Q>2$ every central element has $h=1$. The table lists all
possibilities. A sign means a unit whose square is one.

| Vertex subgroup | Central diagonal coordinates for $Q>2$ | Center order for $Q>2$ | Center order for $Q=2$ |
| --- | --- | ---: | ---: |
| Klein | $(u,a,b,ab)$ for arbitrary signs $a,b$ | $tg^2$ | 4 |
| Preserving the first matching | $(u,1,b,b)$ for an arbitrary sign $b$ | $tg$ | 2 |
| Full vertex group | $(u,1,1,1)$ | $t$ | 1 |

In each row $u$ is an arbitrary nonzero field element. Over the binary
field the only diagonal tuple is $(1,1,1,1)$. The central vertex
permutations are all four Klein elements, the identity and $(01)(23)$
for the matching subgroup, and just the identity for the full group.
The exception depends on the order of the field. In larger fields of
characteristic two the vertex component is trivial and $g=1$.

## General criterion

For any field and any vertex subgroup $H$, write $\alpha_h$ for
conjugation on the diagonal group by the section of $h$.
The split product gives three necessary and sufficient conditions
for $(d,h)$ to be central.

1. $h$ lies in the center of $H$.
2. $\alpha_k(d)=d$ for every $k\in H$.
3. $\alpha_h(e)=e$ for every diagonal tuple $e$.

The first two follow by commuting with the section. The last follows
by commuting with every diagonal map. Together they suffice because
the diagonal and section factors generate the group.

An edge $ij$ carries the multiplier $u v_i v_j$. Commuting with a
section element is equivalent to its vertex permutation preserving
these six multipliers. This follows by comparing the images of the
all-ones vector for necessity, and by comparing each coordinate of
an arbitrary image for sufficiency.

[pcc:unverified] Suppose $K$ has a unit $z\ne1$. Set just one of $v_1,v_2,v_3$ to
$z$, with all other parameters one. The edges incident to that vertex
then have multiplier $z$ and the rest have multiplier one. The three
incidence tests distinguish all six edges. Thus any $h$ acting
trivially on diagonal maps fixes every edge and hence every vertex.
This proves faithfulness of $\alpha$ and shows that the subgroup
commuting with all diagonal maps is exactly the diagonal subgroup.

## Solving the fixed diagonal conditions

In edge order $01,02,03,12,13,23$, divide the multipliers by $u$.
They become $(a,b,c,ab,ac,bc)$. A diagonal map is fixed by a vertex
subgroup exactly when these values are constant on each edge orbit.

* The Klein orbits are the three opposite pairs. Their equations
  $a=bc$, $b=ac$, $c=ab$ reduce by substitution and cancellation
  to $a^2=b^2=1$ and $c=ab$.
* Preserving the pair $\{01,23\}$ merges the other two edge orbits.
  The new equation $b=c$ forces $a=1$, leaving $b^2=1$ and $c=b$.
* The full group is transitive on edges. The additional equation
  $a=b$ leaves only $a=b=c=1$.

Lean checks the orbit representatives against all vertex permutations.
In the finite case the unit group is cyclic of order $t$, so the
squaring homomorphism has kernel of order $g$. The displayed coordinates
give bijections with the common scale times two, one or zero independent
sign choices. When $Q=2$ the diagonal group is trivial, the projection
is a group isomorphism, and the center follows from the commuting
vertex permutations.

## Proof map

Declarations are in `ChebyshevLocal.Effective`. The first two modules
work over any field. Only the faithfulness, self-centralizer and
nonbinary conclusions require a nonidentity unit.

| Source | Checked declarations | Result |
| --- | --- | --- |
| [EffectiveCenter](EffectiveCenter.lean) | `commutes_diagonal`, `commutes_section`, `center_iff` | Exact split-coordinate criterion for any vertex subgroup |
| [EffectiveCenter](EffectiveCenter.lean) | `fixed_edges`, `weights_separate`, `action_kernel`, `faithful_diagonal`, `self_centralizing`, `center_nonbinary` | Edge test and consequences of a nonidentity unit |
| [CentralScales](CentralScales.lean) | `fixed_by_orbits`, `klein_edges`, `matching_edges`, `full_edges` | Reduction to representatives of edge orbits |
| [CentralScales](CentralScales.lean) | `klein_scales`, `matching_scales`, `full_scales` | Explicit normalized coordinates |
| [BinaryCenter](BinaryCenter.lean) | `vertex_center_iff`, the three vertex center and count lemmas, `binaryIso`, `binary_center`, `binary_center_count` | Vertex centers and binary reduction |
| [CenterOrders](CenterOrders.lean) | `fixedCenter`, `kleinParameters`, `matchingParameters`, `fullParameters`, `signs_card` | Parameter bijections and finite sign count |
| [CenterOrders](CenterOrders.lean) | `klein_center_order`, `matching_center_order`, `full_center_order` | Exact orders over every finite field |

## Independent checks

[The Rust program](effective_center.rs) enumerates normalized maps
and records the unique nonzero entry in each basis image. It checks
commutation by composing these image lists in both orders. For the
diagonal centralizer the generators run through single-coordinate
changes in each of the four parameters. For the center the program
also tests every pure relabeling in the subgroup. It compares both
membership tests and cardinalities with the predictions. The extension
fields use $i^2=i+1$ over the binary field and $i^2=-1$ over the
ternary field.

[pcc:unverified] Rust 1.78.0 and 1.100.1 agreed. Each run covered
206,856 maps summed across 18 field and subgroup cases. No mismatch
occurred. `centralizer` counts the maps commuting with the entire
diagonal subgroup. `center` counts those commuting with the whole
effective group. These are finite group results with no cryptographic
performance claim.

```text
Q=2 klein maps=4 centralizer=4 center=4
Q=2 matching maps=8 centralizer=8 center=2
Q=2 full maps=24 centralizer=24 center=1
Q=3 klein maps=64 centralizer=16 center=8
Q=3 matching maps=128 centralizer=16 center=4
Q=3 full maps=384 centralizer=16 center=2
Q=4 klein maps=324 centralizer=81 center=3
Q=4 matching maps=648 centralizer=81 center=3
Q=4 full maps=1944 centralizer=81 center=3
Q=5 klein maps=1024 centralizer=256 center=16
Q=5 matching maps=2048 centralizer=256 center=8
Q=5 full maps=6144 centralizer=256 center=4
Q=7 klein maps=5184 centralizer=1296 center=24
Q=7 matching maps=10368 centralizer=1296 center=12
Q=7 full maps=31104 centralizer=1296 center=6
Q=9 klein maps=16384 centralizer=4096 center=32
Q=9 matching maps=32768 centralizer=4096 center=16
Q=9 full maps=98304 centralizer=4096 center=8
```

## Reproduction

[pcc:unverified] From the repository root set `MATHLIB_PROJECT` to
the [pinned Lake project](README.md#reproduction), Lean 4.35.0 with
Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`. The local run
built the four new modules in a fresh directory with cached imports.
The commands here also rebuild the local imports.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum EffectiveCenter.lean CentralScales.lean BinaryCenter.lean CenterOrders.lean effective_center.rs EffectiveSplit.lean EffectiveConjugation.lean EffectiveDiagonal.lean MatchingGroup.lean
rustc -O --edition 2021 -D warnings effective_center.rs -o "$build/effective_center"
"$build/effective_center"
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
    EffectiveGroup EffectiveDiagonal EffectiveConjugation EffectiveSplit \
    EffectiveCenter CentralScales BinaryCenter CenterOrders
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v EffectiveCenter CentralScales BinaryCenter CenterOrders
```

<details>
<summary>Source hashes, axiom reports and kernel replay</summary>

```text
7166499d66edc2df2d561b54db8b3ea54b5692744ed23304693fee251657ecb3  EffectiveCenter.lean
ada7897a7558c6cd16c4c69dae723417df87bae73bdff47e567e9c05b285c391  CentralScales.lean
f51dee45a94b1a0afaf9b7cc406c9e08588a3c28476924b9ca5131a1313e6d03  BinaryCenter.lean
7b400fd19bc49372d966e683cb2e963cca8e80783b0e22c5f489c4290adc8474  CenterOrders.lean
466ec43fa09338edcb604f98e93d9a69f9bca3736a208f766869a68b11935c2d  effective_center.rs
3f0f9a33296893d7e21b04fca444404bd1cb8fa494efecbc815d5409d7528f67  EffectiveSplit.lean
38025adb42a300dbcc0edac2de3abd49efb4e96dd1d4077b93b95f9d4bb7a6f1  EffectiveConjugation.lean
e5c9f2d14573590c30036fa98edabd489e340ef8955613db7c010839983ae209  EffectiveDiagonal.lean
89a286bed2eb10c86669adf8cb19c96211f8eae58e107b03308b04b70bf182d1  MatchingGroup.lean

'ChebyshevLocal.Effective.commutes_diagonal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.commutes_section' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.center_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fixed_edges' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.weights_separate' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.action_kernel' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.faithful_diagonal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.self_centralizing' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.center_nonbinary' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fixed_by_orbits' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_edges' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_edges' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_edges' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_scales' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_scales' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_scales' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.vertex_center_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_vertex_center' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_vertex_center' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_vertex_center' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_vertex_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_vertex_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_vertex_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.binary_units' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.binaryIso' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.binary_center' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.binary_center_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fixedCenter' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.kleinParameters' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matchingParameters' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.fullParameters' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.signs_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.nonbinary_unit' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.klein_center_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.matching_center_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.full_center_order' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying CenterOrders
replaying BinaryCenter
replaying CentralScales
replaying EffectiveCenter
```

</details>
