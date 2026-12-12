# Full-support classes fixed by a vertex permutation

For a finite field $K$ of order $Q$ put $t=Q-1$ and $d=\gcd(3,t)$.
Write $P_s$ for the [support polynomial](PermutationBurnside.md) of
diagonal classes fixed by a permutation $s$ of four vertices. The
coefficient of $X^6$ counts those classes with every edge nonzero.
The answer depends on the permutation of the three perfect matchings
of the four vertices. [pcc:unverified]

| Vertex cycle type | Fixed vertices of $s$ and $s^2$ | Action on matchings | Coefficient of $X^6$ |
|---|---|---|---|
| Identity | $(4,4)$ | Identity | $t^2$ |
| Transposition | $(2,4)$ | Transposition | $t$ |
| Two transpositions | $(0,4)$ | Identity | $t^2$ |
| Three-cycle | $(1,1)$ | Three-cycle | $d$ |
| Four-cycle | $(0,0)$ | Transposition | $t$ |

## Why these three counts occur

For full support over **any** field write down the three opposite-edge
products and their projective coordinates. [pcc:unverified]

$$
(A,B,C)=(q_{01}q_{23},q_{02}q_{13},q_{03}q_{12}),\qquad
[A:B:C]=[x:1:y].
$$

Rescaling each edge by $u v_i v_j$ multiplies the three products by
the same unit $u^2 v_0 v_1 v_2 v_3$. Conversely, equality of the ratios
$x=A/B,\ y=C/B$ characterizes [diagonal equivalence](DiagonalOrbits.md).
Every pair of units occurs, for instance on the vector $(x,1,y,1,1,1)$
in lexicographic edge order.

Let $p$ be the induced permutation on matchings. A class is fixed if
and only if the reordered triple equals the original triple times a
single unit. This also explains why reversing the endpoints of an
edge or exchanging the two edges of a matching has no effect. [pcc:unverified]

* The identity permits all $t^2$ labels.
* A transposition fixes one nonzero entry, forcing the multiplier to
  equal one. Its exchanged entries must be equal. Depending on the
  exchange this gives $x=1$, $y=1$ or $x=y$, each with $t$ choices.
* Either three-cycle gives $y=x^2$ and $x^3=1$. The cyclic group
  $K^\times$ has exactly $d$ cube roots of unity. In characteristic
  three this gives just one, including over extension fields.

The five vertex types occur with multiplicities $1,6,3,8,6$.
Taking the degree-six coefficient in the fixed-permutation identity
recovers the [joint full-support count](PermutationOrbits.md). [pcc:unverified]

$$
\frac{1}{24}\sum_{s\in S_4}[X^6]P_s
=\frac{4t^2+12t+8d}{24}
=\frac{t^2+3t+2d}{6}.
$$

This average uses integer counts, including in characteristics two and three.

## Lean proof map

All declarations below were checked. The field may be infinite for
the class and product statements. The counting statements assume a
finite field. No restriction on the characteristic is used. [pcc:unverified]

- [FixedFullLabels.lean](FixedFullLabels.lean) constructs the
  parametrization (`parameter_ratios`, `parameter_injective`,
  `parameter_full` and `parameter_range`). The induced action and
  projective criterion are `parameter_action` and `full_fixed_products`.
  The bijection `fixedParameter_bijective` gives `full_coeff_labels`.
- [FixedFullCounts.lean](FixedFullCounts.lean) splits the six induced
  permutations according to their number of fixed matchings.
  `matching_cases` and `fixed_label_count` use the
  [fixed-label conditions](LabelStabilizers.lean) and the
  [cube-root count](PermutationCounts.lean) to give `full_coeff_matching`.
  `full_coeff_average` extracts the joint count from `all_invariants`.
- [VertexCycleTable.lean](VertexCycleTable.lean) uses the numbers of
  fixed vertices of the permutation and its square to distinguish
  the five rows. `vertex_cycle_table` checks all distinct vertex images
  and compatible matching permutations by kernel reduction.
  `vertex_matching_number` and `full_coeff_vertex` give the table.
  `vertex_average` averages this formula over all permutations directly.

## Independent check

[fixed_full.rs](fixed_full.rs) applies all $t^5$ scale tuples to each
of the $t^2$ representative vectors. It checks that the resulting
classes are disjoint and every full-support vector occurs exactly $t$
times. For each of the 24 permutations it looks up the image class of
every one of the $t^6$ vectors. It compares the class test to the
projective criterion by cross multiplication, checks the induced
permutation and both tables of counts, and counts joint orbits by the
least class label among all images. The field representations agree
with [the earlier test](permutation_burnside.rs).

All 144 field and permutation combinations passed. Both Rust 1.78.0
and 1.100.1 gave the output below. The three middle columns count
classes per permutation. The sum column includes all 24 permutations.
These checks concern finite-field algebra only. No cryptographic
performance claim is made. [pcc:unverified]

```text
Q vectors identity_or_double single_or_four three_cycle sum joint
2 1 1 1 1 24 1
3 64 4 2 1 48 2
4 729 9 3 3 96 4
5 4096 16 4 1 120 5
7 46656 36 6 3 240 10
9 262144 64 8 1 360 15
```

## Reproduction

Use Lean 4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
From the repository root, set `MATHLIB_PROJECT` to the absolute path of the
[pinned Lake project](README.md#reproduction). These commands also build
the dependency chain. Local verification used the cached dependencies
and a fresh output directory for the three new modules.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum FixedFullLabels.lean FixedFullCounts.lean VertexCycleTable.lean fixed_full.rs ScalePolynomials.lean VariablePerms.lean LabelStabilizers.lean PermutationCounts.lean
rustc -O --edition 2021 -D warnings fixed_full.rs -o "$build/fixed_full"
"$build/fixed_full"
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
    FixedFullLabels FixedFullCounts VertexCycleTable
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v FixedFullLabels FixedFullCounts VertexCycleTable
```

<details>
<summary>SHA-256, theorem audits and kernel replay</summary>

```text
a39791a7226c4412ee3c2722e78d335b9745dfea52fae967cafe50de4fe9eea9  FixedFullLabels.lean
04591d39c7ce4464e478d16dba017bf19273bb54a80e1c4e0ec415bb13936f99  FixedFullCounts.lean
128943a16ba486a590bc916c015b22f5579a10981f3c22710cf21259a97f9ff6  VertexCycleTable.lean
2085fbf6d1c91bac17d0380c7009fc050ce2686e81265aa8074e4bc90846361c  fixed_full.rs
30d3074030c8513316f0c330490b611adb1ff3f7e9d6049d833c30ac37252ffc  ScalePolynomials.lean
8c6113644b4c97760ea79f02eeee68a2b43c8f98b2396ca166cdc304934aa403  VariablePerms.lean
6a92cbafe406e759662c472f501020dc16adac4755073e4af43b161649d27342  LabelStabilizers.lean
53e32bcc11721feaccb91c0f9e85ba7fbb0c684f96da32c48874e536031b56d6  PermutationCounts.lean

'ChebyshevLocal.parameter_ratios' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.parameter_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.parameter_full' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.parameter_range' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.parameter_action' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.full_fixed_products' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixedParameter_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.full_coeff_labels' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.matching_cases' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixed_label_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.full_coeff_matching' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.full_coeff_average' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.vertex_cycle_table' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.vertex_matching_number' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.full_coeff_vertex' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.vertex_average' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying VertexCycleTable
replaying FixedFullCounts
replaying FixedFullLabels
```

</details>
