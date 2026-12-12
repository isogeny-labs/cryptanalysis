# Which even orbits split into three Klein classes?

Write the six coefficients as $q_{01},q_{02},q_{03},q_{12},q_{13},q_{23}$.
The support graph has the nonzero coefficients as edges. Permute vertices
and multiply edge $ij$ by $u v_i v_j$ with five nonzero scales.
Restricting even permutations to those preserving each perfect matching
gives the [Klein classes](KleinOrbits.md).

The executable Lean function [`directKlein`](DirectKlein.lean) returns
the number of Klein classes in the even orbit. Form the opposite products
$$
a=q_{23}q_{01},\qquad b=q_{13}q_{02},\qquad c=q_{12}q_{03}.
$$

| Support | Condition for one class |
| --- | --- |
| Empty | Always |
| Three edges | A star or triangle, equivalently $a=b=c=0$ |
| Six edges | $b^2=ac$ and $a^2=bc$ |
| Any other support | Never |

Every other case gives three classes. The support restriction matters.
For example, a single edge has three zero products and gives three
classes. Over $\mathbb F_7$ the full-support product triple $(1,2,4)$
gives one class while $(1,2,3)$ gives three. [pcc:unverified]

## Derivation

[KleinMasks.lean](KleinMasks.lean) uses the previous three-cycle
action on the Klein quotient. An even orbit stays intact exactly when
the rotation fixes its Klein class. This means that some lift of the
matching cycle fixes its diagonal class. There are four lifts, obtained
by composing the vertex cycle with each element of the Klein group.
The theorem `turn_masks` checks their possible stable supports on
all six-edge patterns. The test `short_turn_shapes` identifies the two
eligible three-edge shapes. [pcc:unverified]

All four lifts induce the same cyclic permutation on the products.
The diagonal classification therefore separates the support condition
from the existence of a common multiplier $z\in K^\times$ satisfying
$$
b=za,\qquad c=zb,\qquad a=zc.
$$
On the empty graph, stars and triangles the products vanish and the
multiplier can be one.

[KleinProducts.lean](KleinProducts.lean) handles full support. Now
$a,b,c$ are nonzero. The cyclic equations imply $b^2=ac$ and $a^2=bc$.
Conversely set $z=b/a$. The first equality yields $zb=c$ and the second
yields $zc=a$. Iteration gives $z^3a=a$, so $z^3=1$. Equivalently the
triple has the form $a(1,z,z^2)$ with $z^3=1$. The executable test needs
neither division nor root extraction. The theorems `klein_support_iff`
and `direct_klein` in [DirectKlein.lean](DirectKlein.lean) connect the
criterion to the quotient fiber cardinality over any field.
[pcc:unverified]

## Vector counts over finite fields

Let $t=Q-1$ and $g=\gcd(3,t)$. Each column counts individual vectors
according to how many Klein classes their even orbit contains.
[pcc:unverified]

| Nonzero edges | One class | Three classes |
| ---: | ---: | ---: |
| 0 | $1$ | $0$ |
| 1 | $0$ | $6t$ |
| 2 | $0$ | $15t^2$ |
| 3 | $8t^3$ | $12t^3$ |
| 4 | $0$ | $15t^4$ |
| 5 | $0$ | $6t^5$ |
| 6 | $gt^4$ | $t^6-gt^4$ |

There are four stars and four triangles, each with $t^3$ assignments.
At full support, [KleinMaskCounts.lean](KleinMaskCounts.lean) identifies
the intact case with a diagonal class fixed by one specified lift.
The existing matching count gives $g$ fixed labels. Each has $t^4$
vectors. Equivalently, choose $z$, the first product and one coefficient
in each opposite pair. The other coefficients are then determined.
[KleinVectors.lean](KleinVectors.lean) sums by support and subtracts
the first column from the coefficients of $(1+tX)^6$. The histogram
theorems also cover weights above six, with both counts zero.
[pcc:unverified]

## Independent checks

[klein_criterion.rs](klein_criterion.rs) builds two partitions with
individual scale generators. It uses $(012),(013)$ for even permutations
and $(01)(23),(02)(13)$ for the Klein group. Every vector is checked
against the observed fiber cardinality in two ways. One uses the
multiplication identities and the other uses sorted vertex degrees
and a search through the field's cube roots of unity. The extension
fields use $i^2=i+1$ over the binary field and $i^2=-1$ over the ternary
field. [pcc:unverified]

Rust 1.78.0 and 1.100.1 agreed over 669,604 vectors. Of these, 15,130
belonged to even orbits staying intact. The remaining 654,474 belonged
to orbits splitting into triples. [pcc:unverified]

```text
Q roots vectors single_by_weight triple_by_weight
2 1 64 [1, 0, 0, 8, 0, 0, 1] [0, 6, 15, 12, 15, 6, 0]
3 1 729 [1, 0, 0, 64, 0, 0, 16] [0, 12, 60, 96, 240, 192, 48]
4 3 4096 [1, 0, 0, 216, 0, 0, 243] [0, 18, 135, 324, 1215, 1458, 486]
5 1 15625 [1, 0, 0, 512, 0, 0, 256] [0, 24, 240, 768, 3840, 6144, 3840]
7 3 117649 [1, 0, 0, 1728, 0, 0, 3888] [0, 36, 540, 2592, 19440, 46656, 42768]
9 1 531441 [1, 0, 0, 4096, 0, 0, 4096] [0, 48, 960, 6144, 61440, 196608, 258048]
```

## Reproduction

Use Lean 4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
Set `MATHLIB_PROJECT` to the absolute path of the
[pinned Lake project](README.md#reproduction) and run from the repository
root. The commands rebuild dependencies. Local replay used cached
imports and a fresh output directory for the five new modules. The
four Lean examples print 1, 3, 1 and 3 in order. [pcc:unverified]

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum KleinMasks.lean KleinProducts.lean DirectKlein.lean KleinMaskCounts.lean KleinVectors.lean klein_criterion.rs KleinSplitting.lean KleinRotation.lean SplitVectors.lean FixedFullCounts.lean
rustc -O --edition 2021 -D warnings klein_criterion.rs -o "$build/klein_criterion"
"$build/klein_criterion"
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
    KleinMasks KleinProducts DirectKlein KleinMaskCounts KleinVectors
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v KleinMasks KleinProducts DirectKlein KleinMaskCounts KleinVectors
cat > "$build/Examples.lean" <<'LEAN'
import DirectKlein
open ChebyshevLocal
local instance : Fact (Nat.Prime 7) := ⟨by decide⟩
#eval directKlein (K := ZMod 7) ![1,1,1,4,2,1]
#eval directKlein (K := ZMod 7) ![1,1,1,3,2,1]
#eval directKlein (K := ZMod 2) ![1,1,1,0,0,0]
#eval directKlein (K := ZMod 3) ![1,1,0,0,0,1]
LEAN
lake env lean "$build/Examples.lean"
```

<details>
<summary>SHA-256 checksums, theorem audits and kernel replay</summary>

```text
2e7ce448bd0259748942f4d5bb27bb9ad63d4b3d8a6c0e102cb41f8e2ac2106a  KleinMasks.lean
e7f00d67be8a7dd836f2c25c426a332ed606bdfd994cdd9804f2d31932dbdeb8  KleinProducts.lean
aa40e365148dc1b0f6d8fd5e4b59e3c4b7b2a2d1d63a6ac9bb158bf2b00ea112  DirectKlein.lean
a7f54e1503297ef60f40c378ea2973b36773a57b392deb76faaab37d19f06c8a  KleinMaskCounts.lean
71ce78136774d0a50cdbcdd20067523e2e904e3483b344a071b0c57eac7a4797  KleinVectors.lean
e74bdfb73094314b56ab1c2f0b7f5f4e32fc79fecc38b01f787e29c171efe884  klein_criterion.rs
4227b93ff2df64707205e1591538f81c66348999ae1584a1c5344dd3c5b91e6e  KleinSplitting.lean
10c4d060dcb61cb91aa92b1eb8c2a2d5d21b3eab240ea3d442fbf69c62f434e5  KleinRotation.lean
1416d61594598a7118f3ae7f73dce8c7761935cd874900d0e04ef08f1705cec1  SplitVectors.lean
04591d39c7ce4464e478d16dba017bf19273bb54a80e1c4e0ec415bb13936f99  FixedFullCounts.lean

'ChebyshevLocal.turn_lifts' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.turn_matching' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.turn_masks' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.short_turn_shapes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.stays_lift' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.stays_products' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.turn_product_cycle' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.cycle_equations' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.cycle_cube_root' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.turn_equations' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.turn_cube_root' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.short_turn_products' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_criterion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_support_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.direct_klein' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.full_klein_fixed' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.turn_fixed_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.full_klein_vectors' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_mask_law' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.vector_row_coeff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.single_mask_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.all_vector_row' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.single_vector_series' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_vector_total' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.single_vector_histogram' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.triple_vector_histogram' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying KleinVectors
replaying KleinMaskCounts
replaying DirectKlein
replaying KleinProducts
replaying KleinMasks
```

</details>
