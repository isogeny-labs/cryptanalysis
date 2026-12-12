# What one vertex permutation contributes to Burnside's sum

Let $K$ be a finite field of order $Q$ and set $t=Q-1$. Index a vector $q$
by the six edges of the complete graph on four vertices. A diagonal class
$[q]$ consists of all rescalings $q_{ij}\mapsto u v_i v_j q_{ij}$ with
$g=(u,v_0,v_1,v_2,v_3)\in (K^\times)^5$. Write $D$ for their set of classes.

Fix a permutation $s$ of the vertices. Write $(sq)_{ij}=q_{s(i)s(j)}$,
$T_{s,g}q=g(sq)$ and $D_s=\{[q]\in D:[sq]=[q]\}$. For any function
$f$ on $D$ with values in an additive commutative monoid, [pcc:unverified]

$$
\sum_{g}\ \sum_{q:\,T_{s,g}q=q} f([q]) = t^5\sum_{z\in D_s} f(z).
$$

The right side uses repeated addition. The identity also applies to weights
that distinguish two diagonal classes in the same joint orbit. For example,
an indicator of one diagonal class gives either zero or exactly $t^5$ incidences.

## Proof and Lean declarations

* [DiagonalPermutations.lean](DiagonalPermutations.lean) works over any field.
  Relabelling the vertex scales shows that $[q]\mapsto[sq]$ is well defined.
  With our convention, applying $s$ and then $a$ gives $sa$. The declarations
  `move_mul`, `move_one`, `move_inv` and `move_bijective` establish the action.
  The class belongs to $D_s$ precisely when some $g$ gives $T_{s,g}q=q$
  (`invariant_criterion`).
* [ScaleFibers.lean](ScaleFibers.lean) counts the scales for each vector.
  A class outside $D_s$ contributes zero (`return_none`). Otherwise all
  scales taking $sq$ to $q$ form a coset of the stabilizer of $sq$.
  Its size equals the stabilizer size of $q$ (`same_stabilizer`, `return_some`).
  Multiply by the class size (`diag_fiber`) and use the
  [orbit-stabilizer count](OrbitCensus.md) to get $t^5$ (`class_contribution`).
  This includes the kernel and holds even for the zero vector. Summing in
  the opposite order (`scale_swap`) proves `scale_burnside` and its
  natural-number version `nat_scale_burnside`. [pcc:unverified]

## Support polynomials

Let $w(z)$ count nonzero coordinates. For each tuple $(s,g)$ an edge cycle
is good if its multipliers $u v_i v_j$ have product one. A good cycle has
$t$ possible nonzero seeds, and any other cycle must vanish. Taking the
weight $X^{w(z)}$ and applying the [cycle formula](SupportPolynomial.md)
gives the following identity in $\mathbb N[X]$. [pcc:unverified]

$$
\sum_g \prod_{C\ \mathrm{good\ for}\ (s,g)} (1+tX^{|C|})
=t^5 P_s(X),\qquad P_s(X)=\sum_{z\in D_s} X^{w(z)}.
$$

[ScalePolynomials.lean](ScalePolynomials.lean) proves this in `scale_polynomial`.
The coefficient of $X^n$ in $P_s$ counts invariant classes of weight $n$ (`invariant_coeff`).
Relabelling by $a$ gives a weight-preserving bijection from $D_s$ to
$D_{a^{-1}sa}$ (`transportFixed` and `move_size`). Both sides therefore
depend only on the vertex cycle type (`invariant_conjugacy` and `scale_conjugacy`). [pcc:unverified]

At the identity every class contributes. Applying `class_census` to
each coefficient gives `identity_coeff` and `identity_polynomial`. [pcc:unverified]

$$
P_1(X)=1+6X+15X^2+20X^3+(12+3t)X^4+6tX^5+t^2X^6.
$$

Finally, sum over the 24 permutations and use the [joint orbit identity](WeightedBurnside.md).
Cancel the nonzero constant $t^5$ in $\mathbb N[X]$ to get `all_invariants`.
This step works also in characteristics two and three. [pcc:unverified]

$$
\sum_{s\in S_4} P_s(X)=24\sum_{O\ \mathrm{joint\ orbit}} X^{w(O)}.
$$

## Independent finite checks

[permutation_burnside.rs](permutation_burnside.rs) partitions all $Q^6$
vectors by varying one scale at a time. It tests membership in $D_s$ by
looking up the class of each permuted representative. Independently it
multiplies cycle factors for each tuple, propagates seeds around good
cycles and verifies each resulting vector against the six equations.
It compares the incidences for **each class** with the predicted zero or
$t^5$, and compares support counts for each permutation before grouping by
cycle type. Taking the least label among the 24 images counts joint orbits
directly for the final comparison. [pcc:unverified]

The extension fields use $i^2=i+1$ over $\mathbb F_2$ and $i^2=-1$ over
$\mathbb F_3$. All 144 permutation checks passed with identical output
under Rust 1.78.0 and 1.100.1. Each indented row gives the sorted vertex
cycle lengths followed by coefficients in degrees zero through six.
For example over the field of order nine, a transposition fixes eight
full-support classes and a double transposition fixes 64. These are
algebraic counts only. No cryptographic performance claim is made. [pcc:unverified]

<details>
<summary>Complete test output</summary>

```text
Q diagonal_classes tuples sum_by_weight
2 64 24 [24, 24, 48, 72, 48, 24, 24]
  [1, 1, 1, 1] [1, 6, 15, 20, 15, 6, 1]
  [1, 1, 2] [1, 2, 3, 4, 3, 2, 1]
  [1, 3] [1, 0, 0, 2, 0, 0, 1]
  [2, 2] [1, 2, 3, 4, 3, 2, 1]
  [4] [1, 0, 1, 0, 1, 0, 1]
3 76 768 [24, 24, 48, 72, 72, 48, 48]
  [1, 1, 1, 1] [1, 6, 15, 20, 18, 12, 4]
  [1, 1, 2] [1, 2, 3, 4, 4, 4, 2]
  [1, 3] [1, 0, 0, 2, 0, 0, 1]
  [2, 2] [1, 2, 3, 4, 6, 4, 4]
  [4] [1, 0, 1, 0, 2, 0, 2]
4 90 5832 [24, 24, 48, 72, 72, 48, 96]
  [1, 1, 1, 1] [1, 6, 15, 20, 21, 18, 9]
  [1, 1, 2] [1, 2, 3, 4, 3, 2, 3]
  [1, 3] [1, 0, 0, 2, 0, 0, 3]
  [2, 2] [1, 2, 3, 4, 9, 6, 9]
  [4] [1, 0, 1, 0, 1, 0, 3]
5 106 24576 [24, 24, 48, 72, 96, 72, 120]
  [1, 1, 1, 1] [1, 6, 15, 20, 24, 24, 16]
  [1, 1, 2] [1, 2, 3, 4, 4, 4, 4]
  [1, 3] [1, 0, 0, 2, 0, 0, 1]
  [2, 2] [1, 2, 3, 4, 12, 8, 16]
  [4] [1, 0, 1, 0, 2, 0, 4]
7 144 186624 [24, 24, 48, 72, 120, 96, 240]
  [1, 1, 1, 1] [1, 6, 15, 20, 30, 36, 36]
  [1, 1, 2] [1, 2, 3, 4, 4, 4, 6]
  [1, 3] [1, 0, 0, 2, 0, 0, 3]
  [2, 2] [1, 2, 3, 4, 18, 12, 36]
  [4] [1, 0, 1, 0, 2, 0, 6]
9 190 786432 [24, 24, 48, 72, 144, 120, 360]
  [1, 1, 1, 1] [1, 6, 15, 20, 36, 48, 64]
  [1, 1, 2] [1, 2, 3, 4, 4, 4, 8]
  [1, 3] [1, 0, 0, 2, 0, 0, 1]
  [2, 2] [1, 2, 3, 4, 24, 16, 64]
  [4] [1, 0, 1, 0, 2, 0, 8]
```

</details>

## Reproduction

From the repository root set `MATHLIB_PROJECT` to the absolute path of
the [pinned Lake project](README.md#reproduction). Use Lean 4.35.0 and
Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`. The commands below
rebuild the imports as well. The local replay used cached imports from
the previous proof and a fresh output directory for the three new modules.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum DiagonalPermutations.lean ScaleFibers.lean ScalePolynomials.lean permutation_permutation_burnside.rs BurnsidePolynomial.lean OrbitHistogram.lean OrbitSizes.lean
rustc -O --edition 2021 -D warnings permutation_burnside.rs -o "$build/permutation"
"$build/permutation"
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
    DiagonalPermutations ScaleFibers ScalePolynomials
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v DiagonalPermutations ScaleFibers ScalePolynomials
```

<details>
<summary>Source hashes, theorem audits and kernel replay</summary>

```text
25237c65fcbc8bb88e7d40e5c9b20983e6a6961dfc685602967e83a12dfc4a80  DiagonalPermutations.lean
e706769d045998f5bfa45edc53180344724de4ae4fdd281bed26a461f8bb5ae2  ScaleFibers.lean
30d3074030c8513316f0c330490b611adb1ff3f7e9d6049d833c30ac37252ffc  ScalePolynomials.lean
35f8349323ac4d0f62db7c49c35d1c01401e9f835cab69555b45dbd38ff0a839  permutation_burnside.rs
3327d513e589d5b148c1aeabbef444609afed54c68fcea72029300d8ab5139b7  BurnsidePolynomial.lean
f02e3c0e4e7a8857477c19712aeee8857085cf8ce8e06341b54a847b95279896  OrbitHistogram.lean
a5f46691565c77ba904350b5b711dfac3cfea2a0157784b29417eb46827b606f  OrbitSizes.lean

'ChebyshevLocal.diag_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.move_mk' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.move_one' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.move_mul' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.move_inv' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.move_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.invariant_conjugate' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.move_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.invariant_criterion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.diag_fiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.return_none' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.same_stabilizer' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.return_some' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.scale_swap' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.class_contribution' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.scale_burnside' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.nat_scale_burnside' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.scale_polynomial' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.invariant_conjugacy' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.scale_conjugacy' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.all_invariants' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.invariant_coeff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.identity_coeff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.identity_polynomial' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying ScalePolynomials
replaying ScaleFibers
replaying DiagonalPermutations
```

</details>
