# From a joint orbit to its Klein classes

For a six-vector $q$ over a finite field, let $M(q)$ be the number of
Klein classes in its joint orbit. The joint orbit allows all vertex
permutations. The intermediate orbit allows even permutations and the
Klein orbit allows those preserving each perfect matching. All three
actions permit the same scales, multiplying edge $ij$ by $u v_i v_j$.

The executable [`directRefinement`](DirectRefinement.lean) computes $M$
using the support and the products $a=q_{23}q_{01}$, $b=q_{13}q_{02}$,
$c=q_{12}q_{03}$. Multiply the number of even classes from the
[parity test](DirectSplit.md) by the number of Klein classes in one
even class from the [Klein test](KleinCriterion.md).

| Even classes in the joint orbit | Klein classes per even class | $M$ |
| ---: | ---: | ---: |
| 1 | 1 | 1 |
| 2 | 1 | 2 |
| 1 | 3 | 3 |
| 2 | 3 | 6 |

For example, over $\mathbb F_7$ the product triples $(1,1,1)$,
$(1,2,4)$, $(1,1,2)$ and $(1,2,3)$ give $1,2,3,6$ respectively.
The reproduction commands evaluate all four cases in Lean. [pcc:unverified]

## Why multiplication works

[KleinReflection.lean](KleinReflection.lean) constructs the reflection
$S$ induced by swapping vertices zero and one. The swap normalizes the
Klein subgroup. On Klein classes $S^2=1$ and $SRS=R^2=R^{-1}$, where
$R$ is the action of $(1\,2\,3)$. Conjugation is checked modulo the
Klein subgroup. [pcc:unverified]

The reflection commutes with forgetting to even classes in the sense
that its image there is the odd flip. Hence `reflectFiber` pairs the
entire fiber above an even class with the fiber above its flipped
class. Any two even classes in the same joint orbit are equal or
related by that flip. The fibers therefore have constant size inside
each joint orbit. The composite map `forgetAll` counts them by
`refinement_product`. The theorem `direct_refinement` identifies the
executable answer with the cardinality of that composite fiber.

## The exceptional pair

[TwoKleinClasses.lean](TwoKleinClasses.lean) shows that $M=2$ holds
precisely at full support with
$$
(a,b,c)=a(1,z,z^2),\qquad z^3=1,\qquad z\ne1.
$$
Indeed, the even orbit must stay intact under restriction to Klein
permutations, and the joint orbit must split by parity. The empty
support, stars and triangles never split by parity. At full support
the first condition gives the cyclic form, and the second asks for
three distinct products. As $a\ne0$, distinctness is equivalent to
$z\ne1$. When $z=1$ the vector belongs to the diagonal class of the
all-ones vector. [pcc:unverified]

## Vector distribution

Write $t=Q-1$, $h=\gcd(2,t)$ and $g=\gcd(3,t)$ for field order $Q$.
The entries count **individual vectors** by number of nonzero
coefficients and value of $M$. [pcc:unverified]

| Weight | $M=1$ | $M=2$ | $M=3$ | $M=6$ |
| ---: | ---: | ---: | ---: | ---: |
| 0 | $1$ | $0$ | $0$ | $0$ |
| 1 | $0$ | $0$ | $6t$ | $0$ |
| 2 | $0$ | $0$ | $15t^2$ | $0$ |
| 3 | $8t^3$ | $0$ | $0$ | $12t^3$ |
| 4 | $0$ | $0$ | $3t^3(4t+h)$ | $3t^3(t-h)$ |
| 5 | $0$ | $0$ | $6ht^4$ | $6t^4(t-h)$ |
| 6 | $t^4$ | $(g-1)t^4$ | $3(t-1)t^4$ | $t^4((t-1)(t-2)-(g-1))$ |

[RefinementCounts.lean](RefinementCounts.lean) gives these counts
in subtraction form. At a fixed weight let $U$ and $V$ count vectors
in even classes staying intact and splitting into triples, respectively.
Let $D$ count vectors in joint orbits splitting by parity. The
all-ones diagonal class accounts for $t^4$ vectors at full support.
Removing these from the $gt^4$ full-support vectors counted by $U$
gives $P=(g-1)t^4$ with $M=2$, and $P=0$ at every lower weight.
The four counts in column order are therefore
$$
U-P,\qquad P,\qquad V-(D-P),\qquad D-P.
$$
The theorem `refinement_histogram` covers arbitrary natural weights
and multiplicities, including zeros outside the table. [pcc:unverified]

## Independent checks

[klein_refinement.rs](klein_refinement.rs) constructs three partitions
by generator traversal with individual scales, using adjacent swaps,
two three-cycles and two double transpositions respectively. It checks
the induced reflection and rotation on every vector, tests the group
relations on each Klein class and compares the generated set to the
entire fiber. It tests the composite size and direct criterion against
the observed partitions, searches through nontrivial cube roots for
the exceptional case and verifies each table cell. The extension
fields use $i^2=i+1$ over the binary field and $i^2=-1$ over the ternary
field. [pcc:unverified]

Rust 1.78.0 and 1.100.1 gave identical output for 669,604 vectors.
The final arrays sum the table columns over support weights. [pcc:unverified]

```text
Q vectors joint even klein vectors_by_multiplicity_1_2_3_6
2 64 11 12 28 [10, 0, 42, 12]
3 729 14 15 37 [81, 0, 552, 96]
4 4096 16 20 48 [298, 162, 2178, 1458]
5 15625 19 23 61 [769, 0, 9096, 5760]
7 117649 26 35 93 [3025, 2592, 52416, 59616]
9 531441 33 47 133 [8193, 0, 188400, 334848]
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
sha256sum KleinReflection.lean DirectRefinement.lean TwoKleinClasses.lean RefinementCounts.lean klein_refinement.rs KleinVectors.lean KleinRotation.lean SplitVectors.lean DirectKlein.lean DirectSplit.lean
rustc -O --edition 2021 -D warnings klein_refinement.rs -o "$build/klein_refinement"
"$build/klein_refinement"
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
    KleinReflection DirectRefinement TwoKleinClasses RefinementCounts
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v KleinReflection DirectRefinement TwoKleinClasses RefinementCounts
cat > "$build/Examples.lean" <<'LEAN'
import DirectRefinement
open ChebyshevLocal
local instance : Fact (Nat.Prime 7) := ⟨by decide⟩
#eval directRefinement (K := ZMod 7) ![1,1,1,1,1,1]
#eval directRefinement (K := ZMod 7) ![1,1,1,4,2,1]
#eval directRefinement (K := ZMod 7) ![1,1,1,2,1,1]
#eval directRefinement (K := ZMod 7) ![1,1,1,3,2,1]
LEAN
lake env lean "$build/Examples.lean"
```

<details>
<summary>SHA-256 checksums, theorem audits and kernel replay</summary>

```text
be9fba81de2dc79772d57c6db07853f79be8129b25b46762dc4ff17de249e002  KleinReflection.lean
f3a7e34a02dcd33f4c4c0cf708676e2bb2ed6d025e9fcb8bd8d9787b9e825354  DirectRefinement.lean
4d740ae2d7261d84b218653df057cac79e72d94f20811de1543ad73d8d1fb307  TwoKleinClasses.lean
2753ba7ac8b86f61d9351751031e85bf88c521e8ce66e6be29eed3afa8368497  RefinementCounts.lean
cb1f86e2dc909d6628485b42b1442cfaec5fc23f62c277aeb03622b7d78de423  klein_refinement.rs
71ce78136774d0a50cdbcdd20067523e2e904e3483b344a071b0c57eac7a4797  KleinVectors.lean
10c4d060dcb61cb91aa92b1eb8c2a2d5d21b3eab240ea3d442fbf69c62f434e5  KleinRotation.lean
1416d61594598a7118f3ae7f73dce8c7761935cd874900d0e04ef08f1705cec1  SplitVectors.lean
aa40e365148dc1b0f6d8fd5e4b59e3c4b7b2a2d1d63a6ac9bb158bf2b00ea112  DirectKlein.lean
786038c03b1d5b35c5a8d4e56661b64fdf8810957af53bcda375388a14eb17c9  DirectSplit.lean

'ChebyshevLocal.swap_normalizes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.reflect_involution' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.reflect_conjugates' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.reflect_forget' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.multiplicity_same' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.refinement_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.refinement_cases' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.refinement_vector' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.direct_refinement' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.refinement_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.refinement_stays' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.refinement_splits' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.refinement_triples' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.short_not_split' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.cyclic_split_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.two_classes_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.unit_class_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.full_refinement_one' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.refinement_add' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.refinement_margins' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.refinement_one_full' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.pair_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.refinement_histogram' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying RefinementCounts
replaying TwoKleinClasses
replaying DirectRefinement
replaying KleinReflection
```

</details>
