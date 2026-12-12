# Normal forms for diagonal conjugacy of involutions

Fix a vertex subgroup $H$ and work over a field $K$. Consider lifts
$x=(d,h)$ with $x^2=1$, including the identity. In the
[split coordinates](EffectiveGroup.md), $d=(u,a,b,c)$ consists of a
common unit $u$ and vertex factors $(1,a,b,c)$. Conjugating by a
diagonal element preserves $h$. Within a projection fiber two lifts
are diagonally conjugate exactly when their labels agree.

A sign is a unit with square one. Write $[c]$ for the image of $c$
in $K^\times/(K^\times)^2$ and choose one representative $m$ of each
square class, choosing $1$ for the trivial class.

| Projection | Label | Representative tuple |
| --- | --- | --- |
| Identity | Four signs $(u,a,b,c)$ | $(u,a,b,c)$ |
| $(12)$ | Two signs $(u,c)$ | $(u,1,1,c)$ |
| $(03)(12)$ | Sign $\epsilon=uc$ and class $[c]$ | $(\epsilon/m,1,m,m)$ for $[m]=[c]$ |

Every listed label occurs. The [square conditions](EffectiveInvolutions.md)
give $b=a^{-1}$ for the transposition and $c=ab$ for the double
transposition. These conditions hold for the representatives in the
table. Only the identity projection with the all-one tuple must be
removed to classify elements of exact order two.

## Conjugating one lift to another

Let $x$ have tuple $(u,a,b,c)$ and let $y$ have tuple $(v,p,q,d)$.
We seek a diagonal $e=(r,A,B,C)$ satisfying $ex=ye$. The
[diagonal action](DiagonalConjugacy.md) multiplies the original tuple
by $e/\alpha_h(e)$.

- For the identity projection every diagonal fixes the tuple. If the
  labels agree choose $e=1$.
- For $(12)$ the new tuple is $(u,aA/B,bB/A,c)$. Equality of the
  two signs suffices since $e=(1,p,a,1)$ gives $y$.
- For $(03)(12)$ the new tuple is
  $(u/C^2,aAC/B,bBC/A,cC^2)$. Both $uc$ and $[c]$ are invariant.
  Conversely, suppose $uc=vd$ and $[c]=[d]$. Take any $z$ with
  $d=cz^2$ and put $e=(1,p,az,z)$. The first and last entries become
  $v$ and $d$. The middle entries become $p$ and $abz^2/p=d/p=q$.

To normalize a lift, take $y$ to be the listed representative of its
label. Each formula supplies a witness even if many diagonals would work.

## Other projections and choices

For a general projection $h$, fix $w$ with $h=w^{-1}s w$ for the
corresponding table row $s$. Apply $\alpha_w$ to both tuples, use the
table, and apply $\alpha_{w^{-1}}$ to the resulting representative and
conjugator. The action law intertwines the two translations. This
calculation is valid even when $w$ lies outside $H$. Three-cycles and
four-cycles have empty fibers and empty label types.

The written labels depend on using the same relabeling for both lifts.
Changing the section of the square-class quotient can change the
representative within an orbit. Lean uses classical choice for that
section, for relabelings away from the table rows, and for square-root
witnesses. The formulas specify what to do with any such choices.
The finite checker uses a fixed enumeration and the least encoded unit
in each square class.

For $Q$ finite, the image of squaring in the cyclic unit group has
index $\gcd(2,Q-1)$. In characteristic two every unit is a square,
including for $Q=2$. In odd characteristic the choices of $m$ reduce
to $1$ and one nonsquare. This recovers the [orbit counts](DiagonalConjugacy.md).

## Lean proof map

- [UnitSquareClasses](UnitSquareClasses.lean) gives `unitClass_eq`,
  the section `classUnit`, the index calculation and `odd_representatives`.
- [LiftForms](LiftForms.lean) packages a label, section, invariance
  and witness. It constructs the identity and transposition cases.
- [DoubleForms](DoubleForms.lean) gives `double_invariant`,
  `double_realizes` and `double_witness` with a supplied root.
- [TransportForms](TransportForms.lean) transfers the whole construction
  by `shift_iff_transport` and fixes one change of labels per permutation.
- [FiberForms](FiberForms.lean) works on actual maps. See `lift_label_iff`,
  `liftConjugator`, `normal_unique` and the equivalence `labelEquiv`
  from labels to sets of diagonal conjugates.

## Independent enumeration

[pcc:unverified] The [Rust checker](involution_normal_forms.rs)
selects lifts by squaring basis images and builds orbits by direct
composition with every diagonal and its inverse. It checks normalization
for each lift, compares label equality with orbit membership for every
ordered pair within a fiber, and checks $ex=ye$ on all six basis images
for each matching pair. All projections in the Klein, matching and
full groups are included. The extension models use $i^2=i+1$ over the
binary field and $i^2=-1$ over the field of order three.

[pcc:unverified] Both Rust 1.78.0 and 1.100.1 returned the following
results. The 3,120 lifts and 504 classes include the identity in each
group and count overlapping groups separately. The 223,160 ordered
pairs include 55,832 matching pairs. The witness column counts those
pairs and excludes the separate normalization checks.

```text
Q=2 Klein lifts=4 classes=4 pairs=4 witnesses=4
Q=2 matching lifts=6 classes=6 pairs=6 witnesses=6
Q=2 full lifts=10 classes=10 pairs=10 witnesses=10
Q=3 Klein lifts=40 classes=28 pairs=448 witnesses=64
Q=3 matching lifts=56 classes=36 pairs=576 witnesses=96
Q=3 full lifts=88 classes=52 pairs=832 witnesses=160
Q=4 Klein lifts=28 classes=4 pairs=244 witnesses=244
Q=4 matching lifts=34 classes=6 pairs=262 witnesses=262
Q=4 full lifts=46 classes=10 pairs=298 witnesses=298
Q=5 Klein lifts=112 classes=28 pairs=3328 witnesses=784
Q=5 matching lifts=144 classes=36 pairs=3840 witnesses=912
Q=5 full lifts=208 classes=52 pairs=4864 witnesses=1168
Q=7 Klein lifts=232 classes=28 pairs=15808 witnesses=3904
Q=7 matching lifts=280 classes=36 pairs=16960 witnesses=4192
Q=7 full lifts=376 classes=52 pairs=19264 witnesses=4768
Q=9 Klein lifts=400 classes=28 pairs=49408 witnesses=12304
Q=9 matching lifts=464 classes=36 pairs=51456 witnesses=12816
Q=9 full lifts=592 classes=52 pairs=55552 witnesses=13840
```

## Reproduction

[pcc:unverified] Use the [pinned Lake project](README.md#reproduction)
with Lean 4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
Set `MATHLIB_PROJECT` to the absolute project path. The recorded run
rebuilt the five new modules in a fresh directory with earlier local
imports cached. From the repository root these commands rebuild the
full local import chain and replay the new modules.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum UnitSquareClasses.lean LiftForms.lean DoubleForms.lean TransportForms.lean FiberForms.lean involution_normal_forms.rs SquareParameters.lean DiagonalConjugacy.lean InvolutionClasses.lean
rustc -O --edition 2021 -D warnings involution_normal_forms.rs -o "$build/involution_normal_forms"
"$build/involution_normal_forms"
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
    EffectiveCenter CentralScales BinaryCenter CenterOrders \
    SquareFibers SquareParameters SquareCounts InvolutionCounts \
    DiagonalConjugacy FixedDiagonals DiagonalOrbitSizes DiagonalOrbitCounts DiagonalClassTotals InvolutionClasses \
    UnitSquareClasses LiftForms DoubleForms TransportForms FiberForms
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v UnitSquareClasses LiftForms DoubleForms TransportForms FiberForms
```

<details>
<summary>Source digests, axiom reports and kernel replay</summary>

```text
d8a6785ca8a67bcf908266acfd2a2a5a12ea6fb7a5050347b628e20b98efed75  UnitSquareClasses.lean
cc23389fbf859843b73c8b5c7c0a100bec6a85d9154eac6f275f93a64caa37bd  LiftForms.lean
a6fb2ad6b8f10c0859732bae1a95c7fdb7cd790b5a700fad03a9653046d050c7  DoubleForms.lean
3521af26bba3447a30b9c111d97efc3c51c556ce6590b590b2c1e8cda6fd46a2  TransportForms.lean
2bffc85a3219202df1cfc4de656ab63e9a51a2c152fb6777459cb70e0533cba9  FiberForms.lean
35cc0815163348ca137114bf5d2b51445c6efb73ddb40211170af1edd2de20d9  involution_normal_forms.rs
90b12637547ec8aae0640f5e448ff35e6fee4b3f0ec7592bcec2b7b5f7926071  SquareParameters.lean
211524a0fbccad94dbfad7503356fc37ab68c854b46673b644391bbfc8c3572f  DiagonalConjugacy.lean
42730281ab50eec854117a5db6066617dc5dbaab680766fef67c4472a490df8c  InvolutionClasses.lean

'ChebyshevLocal.Effective.unitClass_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.classUnit_spec' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.classUnit_one' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unitClass_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unitClass_even' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unitClass_binary' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unitClass_char_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.unitClass_odd' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.odd_representatives' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.identityForms' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.singleForms' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.forms_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.single_shift' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.doubleForms' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.double_realizes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.double_shift' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.double_invariant' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.double_witness' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.representativeForms' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.transportForms' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.formsAt' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.shifted_transport' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.shift_iff_transport' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.rowChange_spec' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.liftConjugator' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.labelEquiv' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lift_realizes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lift_shift' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.lift_label_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normal_conjugate' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.normal_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.Effective.label_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying FiberForms
replaying TransportForms
replaying DoubleForms
replaying LiftForms
replaying UnitSquareClasses
```

</details>
