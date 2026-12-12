# Local dimension at a four-coordinate Chebyshev fiber

[Lean proof](LocalDimension.lean) · [Tracking PR](https://github.com/isogeny-labs/cryptanalysis/pull/2602)

See the [dimension spectrum](Spectrum.md), [quadratic rank counts](RankCounts.md), [dimension distribution](DimensionCounts.md), [joint counts](JointRanks.md) and [support-preserving involution](SupportSwap.md).
For diagonal rescaling, see the [orbit classification](DiagonalOrbits.md) and [orbit and stabilizer counts](OrbitCensus.md).
For variable permutations and rescaling, see the [full-support proof](PermutationOrbits.md), [classification on every support](AllOrbits.md) and [orbit sizes and fixing tuples](JointSizes.md).
The [sharp symmetry bounds](Extrema.md) describe the kernel and all largest orbits.
For vectors fixed by a given tuple, see the [weighted permutation formula](WeightedCycles.md) and [support polynomial](SupportPolynomial.md).
The [weighted Burnside identity](WeightedBurnside.md) sums these polynomials over all tuples.
The [fixed-permutation identity](PermutationBurnside.md) counts invariant diagonal classes for each vertex permutation separately.
The [full-support coefficient](FixedFull.md) depends on the permutation of the three perfect matchings.
The [formula for each support](FixedMasks.md) gives the entire polynomial by counting complete pairs of opposite edges.
The [five explicit polynomials](FivePolynomials.md) give all coefficients by vertex cycle type.
For the alternating group, see the [even-permutation orbit polynomial](EvenOrbits.md).
The [orbit splitting criterion](OrbitSplitting.md) counts which joint orbits become two even orbits.
The [direct splitting test](DirectSplit.md) uses the support graph and three opposite-edge products.
The [split-vector distribution](SplitVectors.md) counts individual vectors on each support.
The [even orbit sizes](EvenSizes.md) determine how many even and odd tuples fix each vector.
The [sharp bounds for even orbits](EvenExtrema.md) classify the vectors whose even stabilizer equals the common kernel.
The [Klein four-group orbit polynomial](KleinOrbits.md) counts how even orbits split when each perfect matching is preserved.
The [direct Klein criterion](KleinCriterion.md) tests a vector using its support and opposite products and gives counts by weight.
The [joint-to-Klein refinement](KleinRefinement.md) combines both splitting tests and counts vectors by the number of Klein classes.
The [fixed Klein classes](KleinFixed.md) give joint orbit counts and the rotation and reflection histograms.
The [orbits preserving one perfect matching](MatchingOrbits.md) are the reflection quotient of the Klein classes.
The [direct matching test](MatchingCriterion.md) uses support and product equalities to distinguish singletons from pairs.
The [Klein and matching orbit sizes](MatchingSizes.md) give exact vector counts and the number of permutation-and-scale tuples fixing each vector.
The [largest Klein and matching orbits](MatchingExtrema.md) classify and count all vectors whose stabilizer equals the common kernel.
The [joint distributions](MatchingDistributions.md) count vectors and quotient classes by weight, orbit size and fixing-tuple count.
The [tables of occupied triples](MatchingSpectrum.md) list all possible sizes and fixing counts at each weight.
The [cross-weight classification](SizeCoincidences.md) groups the weights giving the same numerical orbit size or fixing count.
The [normalized parameters](EffectiveTuples.md) distinguish actual maps and count the distinct maps fixing each vector.
The [effective group law](EffectiveGroup.md) gives the split projection, conjugation formula and semidirect product isomorphism.
The [center classification](EffectiveCenter.md) identifies all central maps and the centralizer of the diagonal subgroup.
The [involution counts](EffectiveInvolutions.md) classify maps squaring to the identity over each vertex permutation.
The [diagonal conjugacy classes](DiagonalConjugacy.md) group these maps into orbits and count the classes of exact order two.
The [normal forms](InvolutionNormalForms.md) give complete labels, representatives and explicit diagonal conjugators.
The [full conjugacy test](ProjectedConjugacy.md) covers involutions with nonidentity vertex projection and counts their classes.
The [classification of all involutions](AllInvolutionClasses.md) includes the diagonal kernel and gives the full conjugacy class totals.
The [class sizes and centralizer orders](InvolutionCentralizers.md) distinguish the vertex and diagonal contributions for each involution.
The [class-size histograms](InvolutionHistogram.md) give the exact multiplicities and identify all exceptional coincidences.
The [order-three classification](ProjectedThrees.md) gives labels, conjugators and class sizes for lifts of vertex three-cycles.
The [complete order-three counts](OrderThreeClasses.md) use vertex colorings to add all diagonal classes and elements.
The [inversion and subgroup counts](OrderThreeSubgroups.md) give inverse-stable classes and conjugacy classes of cyclic subgroups of order three.
The [strong reality classification](StrongReality.md) determines exactly when an element of order three has an inverting involution.
The [centralizer orbits of inverting involutions](CycleReversers.md) above three-cycles are indexed by two independent signs.
The [order-six subgroup classification](SixSubgroups.md) gives all nonabelian subgroups through a three-cycle lift and distinguishes them under full conjugation.
The [global order-six classification](SixNormalizers.md) gives subgroup conjugacy classes, distinct counts and normalizer orders above three-cycles.
The [normalizer decomposition](NormalizerSplitting.md) identifies the centralizer and gives the internal direct product over every field.
The [normalizer tower](NormalizerTower.md) recovers rotations from commutators and counts how many subgroups share a normalizer.
The [central twist classification](NormalizerJoins.md) describes intersections and direct products generated within a normalizer fiber.
The [subgroup interval](FiberInterval.md) classifies every subgroup between the rotations and the join of the full fiber.
The [Fano plane incidence table](FanoIncidence.md) identifies subgroup joins and intersections and the cyclic points of complementary pairs.
The [Fano symmetry group](FanoSymmetries.md) acts by all permutations of the four nonabelian points and has a Klein kernel on cyclic points.
The [interval conjugacy classification](IntervalConjugacy.md) recovers the rotations from squares and determines all stabilizers, centralizers and orbit counts.
The [join intersection formulas](JoinIntersections.md) distinguish the shared diagonals and the coset of common inverting involutions.
The [shared-coordinate criterion](JoinAdjacency.md) detects common inverting involutions above one projected rotation group and counts neighbors.
The [triple intersection criterion](JoinTriples.md) distinguishes simultaneous and pairwise inversion and counts common neighbors.
The [triangle extension criterion](JoinExtensions.md) separates coordinate lines from exceptional four-vertex cliques arising from signs.
The [maximal clique classification](MaximalCliques.md) identifies all maximal and maximum sets of pairwise adjacent joins.
The [clique counts](CliqueCounts.md) enumerate both maximal and maximum cliques per projected rotation group.
The [intrinsic line test](IntrinsicLines.md) recovers directions from adjacency and determines how automorphisms permute coordinate labels.
The [graph automorphism classification](JoinAutomorphisms.md) gives unique parameters, the converse action and the group order.
The [semidirect product](JoinSemidirect.md) describes composition, the regular translations and a vertex stabilizer.
The [invariant partition classification](InvariantPartitions.md) recovers each unit subgroup and detects the extra partitions from quotient cube roots.
The [refinement theorem](PartitionOrder.md) identifies the possible block sizes and orders the invariant partitions by divisibility.
The [partition lattice](PartitionLattice.md) gives the meet and composition laws and checks both distributive identities.
The [Chinese remainder theorem for classes](ClassIntersections.md) determines simultaneous compatibility, intersection size and uniqueness.
The [quotient tuple theorem](QuotientTuples.md) counts attainable label tuples and characterizes injectivity and surjectivity.
The [complementary pair theorem](ComplementPairs.md) identifies binary quotient bijections with ordered coprime factorizations.
The [labeled decomposition theorem](CartesianFamilies.md) classifies all bijective quotient families by assigning maximal prime powers to labels.
The [unlabeled decomposition theorem](UnlabeledFamilies.md) matches coordinate orbits to partitions of the prime divisors and identifies the stabilizers.
The [Burnside count](LabelBurnside.md) computes stabilizer orders, orbit sizes and the number of families fixed by a label permutation.
The [equitable partition theorem](EquitableBlocks.md) gives exact neighbor counts between all invariant blocks.
The [degree distribution](BlockHistograms.md) counts the target blocks at each external neighbor degree and identifies the exceptional groups.
The [weighted quotient graph](WeightedQuotient.md) identifies the matrix and the simple support graph using triples of unit cosets.
The [walk recurrence](QuotientWalks.md) counts walks into each block and gives a quadratic identity for the weighted quotient.
The [closed walk formulas](WalkFormulas.md) determine every weighted power and its trace at arbitrary length.
The [spectral decomposition](QuotientSpectrum.md) gives the rational projectors and a unique decomposition of each vector into eigenspace components.
The [eigenspace dimensions](QuotientDimensions.md) identify projector traces with rational ranks and classify the vanishing cases.
The [inverse formula](InverseEntries.md) gives both multiplication identities and the sign of every off-diagonal entry.
The [complete inverse sign law](InverseRowCounts.md) classifies the diagonal and counts positive and negative entries in each row.
The [minimal polynomial](MinimalPolynomial.md) identifies which factors occur and classifies all three possible degrees.
The [characteristic polynomial](CharacteristicPolynomial.md) gives the exact multiplicities and explains why the determinant is always positive.
The [Laplacian adjugate](LaplacianCofactors.md) gives the kernel and the common positive value of every signed cofactor.
The [Green matrix](GreenMatrix.md) is the unique centered inverse and gives the effective resistance between any two distinct blocks.
The [voltage transfer identity](VoltageTransfer.md) relates two-row determinants to potential differences and two-vertex principal minors.
The [three-vertex deletion formula](TripleDeletion.md) expresses principal minors in terms of three pairwise resistances and gives a positive lower bound.
The [complementary determinant identity](PrincipalComplements.md) covers arbitrary nonempty deletions and proves independence of the ground. [pcc:unverified]
The [Dirichlet energy identity](DirichletEnergy.md) gives positive definiteness after any nonempty deletion and positivity of all grounded response determinants.
The [Dirichlet principle](HarmonicExtension.md) gives uniqueness, strict energy minimality and boundary bounds for the harmonic extension.
The [harmonic measure matrix](HarmonicMeasure.md) averages boundary values and obeys both projection laws for nested sets.
The [Dirichlet-to-Neumann matrix](BoundaryFlux.md) maps boundary values to flux and gives the energy of the harmonic extension.
The [nested boundary comparison](NestedFlux.md) identifies the energy increase and gives two conditions for equality.
The [single-vertex update](SinglePivot.md) gives both rank-one differences and the exact energy increase from the new flux.
The [pivot product formula](PivotDeterminant.md) identifies each inverse column and gives the determinant ratio for any insertion order.
The [deletion determinant inequality](PivotSquare.md) gives log-submodularity on overlapping boundaries and an exact square for two new vertices.
The [equality criterion](DeletionEquality.md) distinguishes zero and strict determinant differences by the response between the two nonshared parts.
The [graph separation criterion](GraphSeparation.md) characterizes equality by connectivity after deleting the common boundary.
The [harmonic support theorem](HarmonicSupport.md) identifies reachable boundary values and gives exact conditions for attaining their extrema.

Let $K$ be any field with $2\ne0$. Write $P_0(T)=T$ and $P_{s+1}=2P_s^2-1$.
Fix $s\ge0$ and four elements $x_i$ with $P_s(x_i)=1$ and $x_i^2\ne1$.
Repeated coordinates are allowed. Use centered coordinates $Y_i$ and any polynomial
$g\in K[Y_0,Y_1,Y_2,Y_3]$ with $g(0)=0$. An equation in the original coordinates
is expressed here by substituting $x_i+Y_i$ for each coordinate.

**Theorem.** The following local algebra has vector-space dimension at least six over $K$. [pcc:unverified]

$$
A= K[Y_0,Y_1,Y_2,Y_3]_{(Y_0,Y_1,Y_2,Y_3)}
  / (P_s(x_i+Y_i)-1\ (0\le i<4),\ g).
$$

The Lean conclusion uses cardinal-valued `Module.rank`, so the proof needs no prior finiteness assumption.
The bound counts multiplicity at a single rational point. It implies neither six distinct points
nor a bound on computation time. No cryptographic performance claim follows.

## Proof and declaration map

All names below belong to `ChebyshevLocal`. The proofs use the actual localization at
the submonoid of polynomials with nonzero constant term.

1. **Exact ramification.** The recurrence gives
   $(T^2-1)(P_s')^2=4^s(P_s^2-1)$ and
   $(T^2-1)P_s''+TP_s'=4^sP_s$ by induction.
   At each specified root the first derivative vanishes and the second is nonzero.
   The polynomial is nonconstant of degree $2^s$, so division yields
   $P_s(T)-1=(T-x_i)^2 H_i(T)$ with $H_i(x_i)\ne0$.
   See `eval_towerPoly`, `degree_towerPoly`, `tower_derivative_identities`,
   `tower_critical_points`, `tower_fiber_multiplicity` and `factor_at_root`.
2. **Local equations.** Translation gives $Y_i^2 H_i(x_i+Y_i)$. Its second factor is
   a unit after localization. Multiplying by these units preserves the ideal even
   with the extra generator $g$. See `at_origin`, `translated_factor` and `local_squares`.
   The endpoint restriction matters because simple roots give a different local ideal.
3. **Projection.** Retain the constant, the four linear coefficients and the six mixed
   quadratic coefficients. The eleven corresponding monomials map onto the coordinate
   basis by `jet_basis`, `jet_surjective` and `jet_dim`. Mixed partial derivatives
   at zero read these coefficients without dividing by factorials. Every multiple
   of a coordinate square projects to zero by `jet_square`.
4. **One coupling.** In the square-zero monomial basis indexed by subsets,
   multiplication by $g$ has entry $g_{I\setminus J}$ for $J\subseteq I$, zero otherwise.
   The proof implements its rows $|I|\le2$ directly via the product rule.
   Only the five columns $|J|\le1$ contribute because $g_\varnothing=0$.
   Explicitly, for a multiplier with constant $a$ and linear coefficients $b_i$,
   the projected product has constant zero, linear entries $a g_i$ and
   pair entries $a g_{ij}+b_i g_j+b_j g_i$.
   Thus the quotient of the eleven slots by this image has dimension at least
   $11-5=6$ by `jet_mul`, `jet_equations` and `target_bound`.
   This is the degree-two projection of the sixteen-dimensional square-zero
   calculation. Higher degrees are unnecessary for the lower bound.
5. **Denominators.** If $p$ represents zero in the local quotient then some
   $d$ with $d(0)\ne0$ has $dp$ in the polynomial ideal. Put
   $v=1-d/d(0)$. Multiplication by $(1+v+v^2)/d(0)$ changes $dp$ into
   $p-v^3p$, with the same eleven coefficients as $p$. Thus the projected
   class of $p$ vanishes by `jet_cube`, `invert_jet` and `local_kernel`.
6. **Rank.** This kernel inclusion gives a linear surjection from the polynomial
   image in $A$ to the quotient of the eleven slots. Extend it linearly to $A$.
   The extension need not be canonical or multiplicative. See `descend`,
   `square_surjection`, `square_rank` and `chebyshev_local_rank`.

## Concrete check

`example7` instantiates the theorem over $\mathbb F_7$ at $s=3$ and
$x=(0,2,5,0)$. Both $2$ and $5$ double to $0$, which doubles to $-1$,
then to $1$, a fixed value. None of the four inputs squares to $1$.
The centered coupling is $Y_0+Y_1+Y_2+Y_3+Y_0Y_1$.
Lean checks the field, coordinates and vanishing condition. The Lean example checks the lower bound only.

The separate [Rust check](check.rs) expands the four translated polynomials
and checks that the endpoints $1$ and $6$ are simple roots. It constructs
the full multiplication matrix in the square-zero algebra by multiplying
bit masks for monomials. A repeated bit makes the product zero.
Modular row elimination checks controls of ranks 0, 16 and 8 for the zero,
unit and single-variable couplings. For the example it gives rank 10
and dimension 6. This arithmetic check suggests sharpness and carries no
general formal upper bound. [pcc:unverified]

## Reproduction

Use Lean `v4.35.0` with Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679` (v4.35.0).
The shared library reference is `aburan28/crypto-lean` at
`148f5dc389b341401e06d76abe7783c4ccf42f2e`. This file imports only Mathlib.
Set `MATHLIB_PROJECT` to a Lake project using that toolchain and Mathlib revision.
Start from the repository root.

```bash
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
sha256sum "$study/LocalDimension.lean"
rustc --edition 2021 -D warnings "$study/check.rs" -o "$build/check"
"$build/check"
cd "$MATHLIB_PROJECT"
export LEAN_PATH="$build"
lake env lean -R "$study" -o "$build/LocalDimension.olean" "$study/LocalDimension.lean"
lake env leanchecker --fresh LocalDimension
```

Both rustc 1.78.0 and 1.100.1 gave the following output for
`check.rs` at SHA-256 `9ab083772424ff9060f5206f3c78a3745c544ae18dcf2d02a1ffe947a8d27ef7`.

```text
x=0 first nonzero term 3 Y^2
x=2 first nonzero term 6 Y^2
x=5 first nonzero term 6 Y^2
x=0 first nonzero term 3 Y^2
multiplication rank 10, square-zero quotient dimension 6
```

The checked Lean source SHA-256 was `eae25bb0f4d8f2f2ea827b77a75dbea7488b31228028e3135326b83d04fff032`.
The build exited zero with all 24 axiom audits below.

<details>
<summary>Lean output</summary>

```text
'ChebyshevLocal.eval_towerPoly' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.degree_towerPoly' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.tower_derivative_identities' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.tower_critical_points' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.tower_fiber_multiplicity' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.factor_at_root' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.at_origin' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.translated_factor' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.jet_basis' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.jet_surjective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.jet_dim' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.jet_mul' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.jet_square' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.jet_cube' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.invert_jet' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.target_bound' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.local_squares' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.jet_equations' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.local_kernel' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.descend' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.square_surjection' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.square_rank' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.chebyshev_local_rank' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.example7' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>
