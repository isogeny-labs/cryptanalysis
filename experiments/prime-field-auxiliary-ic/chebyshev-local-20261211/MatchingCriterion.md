# A direct test for matching classes

Fix the unordered matching $\{01,23\}$. A matching class permits
vertex permutations preserving this matching and all diagonal scales
$q_{ij}\mapsto u v_i v_j q_{ij}$ with nonzero parameters. A Klein
class restricts the permutations to those preserving every matching.
The [reflection quotient](MatchingOrbits.md) gives one or two Klein
classes in each matching class.

The Lean function [`directMatching`](DirectMatching.lean) takes the
coefficients in order $01,02,03,12,13,23$. Form the opposite products
$$
a=q_{23}q_{01},\qquad b=q_{13}q_{02},\qquad c=q_{12}q_{03}.
$$

It returns **one** exactly when both tests pass.

1. The number of nonzero coefficients among $q_{02},q_{13}$ equals
   the number among $q_{03},q_{12}$.
2. Either $b=c$, or $a=0$ and $b=-c$.

Otherwise it returns **two**. These tests require no division or
permutation search. For example, over $\mathbb F_3$ the vector
$(0,1,1,2,1,1)$ passes the second test because $a=0$ and $b=-c$.
Changing the first entry to $1$ makes it fail. The support test is
essential too. A vector supported on $02$ alone fails even though
all three products vanish. [pcc:unverified]

## Equivalence with the orbit definition

[MatchingLifts.lean](MatchingLifts.lean) uses the induced action on
the three perfect matchings. The lifts of the swap of the last two
matchings form the odd coset of the Klein group. Reflection fixes
a Klein class precisely when one lift fixes the diagonal class of
the vector. The [diagonal criterion](SplitProducts.lean) takes the
form of two independent requirements.

* Some lift preserves the support. The lemma `balanced_lift` checks the
  support equivalence on all edge patterns. In particular, when both
  exchanged pairs have one edge present, swapping either the endpoints
  of $01$ or those of $23$ aligns their occupied edges. The chosen
  matching's own zero pattern is unrestricted.
* The opposite products are proportional after the swap, with a
  common unit $z$. This requires $a=za$, $c=zb$ and $b=zc$ for all
  lifts that preserve the support.

[DirectMatching.lean](DirectMatching.lean) eliminates $z$. The last
two equations give $b^2=c^2$, so $b=c$ or $b=-c$. If $a\ne0$, then
$z=1$ and $b=c$. Conversely, equality works with $z=1$ and the
second alternative with $z=-1$ when $a=0$. In characteristic two
the signs coincide. The proof includes the all-zero triple.
The theorem `direct_matching` equates the executable answer with
`matchingMultiplicity` over any field. [pcc:unverified]

## How many vectors pass?

For a finite field of order $Q$ put $t=Q-1$ and $h=\gcd(2,t)$.
The weight is the number of nonzero coefficients. These columns
count individual vectors according to the number of Klein classes
in their matching class. [pcc:unverified]

| Weight | One Klein class | Two Klein classes |
| ---: | ---: | ---: |
| 0 | $1$ | $0$ |
| 1 | $2t$ | $4t$ |
| 2 | $5t^2$ | $10t^2$ |
| 3 | $8t^3$ | $12t^3$ |
| 4 | $4t^4+ht^3$ | $11t^4-ht^3$ |
| 5 | $2ht^4$ | $6t^5-2ht^4$ |
| 6 | $t^5$ | $(t-1)t^5$ |

[MatchingMaskCounts.lean](MatchingMaskCounts.lean) counts each balanced
support once by choosing any stable lift. All such lifts impose the
same product condition. With $n$ occupied edges and $k$ complete
opposite pairs, each diagonal label has $t^{n-\max(k-1,0)}$ vectors.
For $k\le1$ there is one label. For $k=2$ the reflection exchanges the
two occupied pairs, so a fixed ratio must be its own inverse, giving
$h$ labels. At full support there are $t$ fixed labels. Unbalanced
supports contribute zero. [pcc:unverified]

[MatchingVectors.lean](MatchingVectors.lean) sums these contributions
by weight. Subtracting from the coefficients of $(1+tX)^6$ gives the
second column. The theorems `intact_histogram` and `paired_histogram`
also give zero above weight six. [pcc:unverified]

## Independent checks

[matching_criterion.rs](matching_criterion.rs) builds both partitions
with generators and individual scales. It compares the observed number
of Klein classes to the test for every vector. It separately checks
each condition by searching all odd lifts for support preservation
and all field units for proportionality. The extension fields use
$i^2=i+1$ over the binary field and $i^2=-1$ over the ternary field.
[pcc:unverified]

Rust 1.78.0 and 1.100.1 agreed on all 669,604 vectors. Of these,
96,604 belonged to singleton matching classes and 573,000 to paired
classes, where singleton and pair refer to the Klein quotient.
[pcc:unverified]

```text
Q vectors singleton_by_weight paired_by_weight
2 64 [1, 2, 5, 8, 5, 2, 1] [0, 4, 10, 12, 10, 4, 0]
3 729 [1, 4, 20, 64, 80, 64, 32] [0, 8, 40, 96, 160, 128, 32]
4 4096 [1, 6, 45, 216, 351, 162, 243] [0, 12, 90, 324, 864, 1296, 486]
5 15625 [1, 8, 80, 512, 1152, 1024, 1024] [0, 16, 160, 768, 2688, 5120, 3072]
7 117649 [1, 12, 180, 1728, 5616, 5184, 7776] [0, 24, 360, 2592, 13824, 41472, 38880]
9 531441 [1, 16, 320, 4096, 17408, 16384, 32768] [0, 32, 640, 6144, 44032, 180224, 229376]
```

## Reproduction

Use Lean 4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
Set `MATHLIB_PROJECT` to the absolute path of the
[pinned Lake project](README.md#reproduction) and run from the repository
root. The commands rebuild dependencies. Local replay used cached
imports and a fresh output directory for the four new modules. The
four executable examples print 1, 2, 2 and 1. [pcc:unverified]

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum MatchingLifts.lean DirectMatching.lean MatchingMaskCounts.lean MatchingVectors.lean matching_criterion.rs MatchingPolynomial.lean MatchingClasses.lean SplitProducts.lean MaskPolynomial.lean
rustc -O --edition 2021 -D warnings matching_criterion.rs -o "$build/matching_criterion"
"$build/matching_criterion"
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
    MatchingLifts DirectMatching MatchingMaskCounts MatchingVectors
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v MatchingLifts DirectMatching MatchingMaskCounts MatchingVectors
cat > "$build/Examples.lean" <<'LEAN'
import DirectMatching
open ChebyshevLocal
#eval directMatching (K := ZMod 3) ![0,1,1,2,1,1]
#eval directMatching (K := ZMod 3) ![1,1,1,2,1,1]
#eval directMatching (K := ZMod 2) ![0,1,0,0,0,0]
#eval directMatching (K := ZMod 2) ![0,1,1,0,0,0]
LEAN
lake env lean "$build/Examples.lean"
```

<details>
<summary>SHA-256 checksums, theorem audits and kernel replay</summary>

```text
54aae7f2169ff9f8454b84f8ddea7b0eca1e4c2edba589a9dac3819e5e7624aa  MatchingLifts.lean
ee97b3f54637f445fd99e9883ef98f59b487c8c526904a586cea69f79c92948d  DirectMatching.lean
17acd0fa4ce30c851b6317607ea33c140602c0ccebebd6ccd3bbb1165b321f84  MatchingMaskCounts.lean
23714e91aa256e71141941950daaf8abc5249569bc845ce4c5402c42e42b8856  MatchingVectors.lean
c36aeef9bfbecea897832c87d7f6befcfdef3e794e5e71bc6cd50aa5ddaf6674  matching_criterion.rs
663f8cd74b7dd113d883a0a5a1d9a3219e9ccb8f9c2fba92ba4be148ee9fb731  MatchingPolynomial.lean
209dcc779fcad9bf056499045f82e36f1447137e1af3dd9e6287c31ba59e35f8  MatchingClasses.lean
3e61a9c0159a21a32a7f81290046ae6dcf50e8bb3406ef1d031a33dfbbf5abda  SplitProducts.lean
028b729d735dc44b6010983f593ce9cd72a8918624e09e1efc10a8a834fee38b  MaskPolynomial.lean

'ChebyshevLocal.reflection_coset' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.reflection_odd' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.intact_lift' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.intact_products' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.balanced_lift' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.swap_product_test' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.reflection_equations' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_criterion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.direct_matching' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.swap_moves_pair' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.stable_label_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.stable_matching_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_mask_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.intact_singleton' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.paired_complement' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.balanced_pattern' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_mask_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.intact_series' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_vector_total' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.intact_histogram' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.paired_histogram' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying MatchingVectors
replaying MatchingMaskCounts
replaying DirectMatching
replaying MatchingLifts
```

</details>
