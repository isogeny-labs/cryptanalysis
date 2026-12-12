# Fixed diagonal classes on each support

Let $K$ have finite order $Q$, and write $t=Q-1$, $h=\gcd(2,t)$ and
$d=\gcd(3,t)$. A vector has one entry for each edge of the complete
graph on four vertices. A diagonal class identifies vectors related by
$q_{ij}\mapsto u v_i v_j q_{ij}$ with all five scales nonzero.
Its support $S$ is the set of edges with nonzero entries.

Fix a vertex permutation $s$. It induces a permutation $p$ of the
three pairs of opposite edges $(01,23),(02,13),(03,12)$. A pair is
**complete** if both of its edges belong to $S$. Write $k$ for the
number of complete pairs. Let $N_s(S)$ count diagonal classes with
support exactly $S$ that are fixed by $s$.

If $s$ moves $S$, then $N_s(S)=0$. Otherwise $p$ permutes the complete
pairs among themselves, and the count is as follows. [pcc:unverified]

| Complete pairs | Action on those pairs | $N_s(S)$ |
|---|---|---|
| Zero or one | Unique possible action | $1$ |
| Two | Both fixed | $t$ |
| Two | Exchanged | $h$ |
| Three | Identity | $t^2$ |
| Three | Transposition | $t$ |
| Three | Three-cycle | $d$ |

For example, take $S=\{01,23,02,13\}$. Swapping vertices 1 and 2
exchanges the two complete pairs. Over the field of order nine this
leaves two fixed classes, with ratios $1$ and $-1$. Over the field
of order four only ratio $1$ remains. The identity fixes all eight
and all three classes, respectively. [pcc:unverified]

## Proof

**Support and the endpoint cases.** Rescaling preserves every zero.
Consequently a fixed class must have invariant support. On an invariant
support, the images of the two edges of a complete pair are again
present. The [diagonal orbit count](OrbitCensus.md) gives
$t^{\max(k-1,0)}$ classes on $S$. For $k\le1$ the sole class is fixed.
If $k=3$ the support contains all six edges, so the
[full-support result](FixedFull.md) gives the last three rows.

**Two complete pairs.** Denote them by $i,j$ and write $A_i,A_j$
for their two nonzero edge products. Rescaling multiplies both by
$u^2 v_0 v_1 v_2 v_3$. Hence $x=A_i/A_j$ is constant on a diagonal
class. For each unit $x$, give one edge in pair $i$ value $x$, every
other present edge value one, and the absent edges value zero.
These representatives give $t$ distinct classes. The orbit count
above gives exactly $t$ classes on the mask, so the list is exhaustive.
In particular, the possible fifth edge contributes no extra parameter.

If $p$ fixes the two pairs, the ratio is unchanged. If it exchanges
them, the ratio becomes $x^{-1}$. Its fixed points satisfy $x^2=1$.
There are exactly $h$ such units because the multiplicative group of
the finite field is cyclic. This argument includes characteristic two.

**Polynomial.** Partition the invariant classes by their support. Every
class on a given mask has the same weight $|S|$, so in $\mathbb N[X]$
the [fixed-permutation polynomial](PermutationBurnside.md) is [pcc:unverified]

$$
P_s(X)=\sum_{S\subseteq E(K_4)} N_s(S)X^{|S|}.
$$

The sum of fixed-vector polynomials over the five scales for this
permutation is $t^5P_s(X)$. Here $K_4$ denotes the complete graph.

## Lean proof map

The action statements hold over any field. The counts, surjectivity
of the ratio representatives and polynomial formulas require finiteness.
All declarations below were checked. [pcc:unverified]

- [StableMasks.lean](StableMasks.lean) relates the cardinality of
  `livePairs` to `completePairs` and proves invariance in `live_stable`.
  The support action gives `mask_unstable`. The declarations `mask_switch`,
  `mask_small`, `all_pairs` and `mask_full` handle the endpoint cases. [pcc:unverified]
- [MaskRatios.lean](MaskRatios.lean) builds the representatives.
  `marked_support` and `marked_opp` give their support and products.
  `marked_injective` and `marked_bijective` justify the parametrization.
  `pair_exchange` and `marked_action` identify the permutation on labels.
- [MaskPolynomial.lean](MaskPolynomial.lean) counts fixed labels using
  `square_unit_count` in `mask_two`. The main theorem `fixed_mask_formula`
  identifies `maskCount` with the table `maskNumber`. The declarations
  `invariant_by_masks`, `mask_polynomial` and `scale_mask_polynomial`
  give the polynomial identities.

## Direct checks

[fixed_masks.rs](fixed_masks.rs) partitions all $Q^6$ vectors by
traversing the changes of one scale at a time. The partition uses
neither the complete pairs nor their ratios. For every vertex
permutation it checks that every vector maps to the same class as
the image of its representative. It counts fixed classes on each mask
before grouping by support size and compares both the individual
counts and the polynomial with the table. The extension fields use
$i^2=i+1$ over $\mathbb F_2$ and $i^2=-1$ over $\mathbb F_3$.

Rust 1.78.0 and 1.100.1 gave identical output. All 9,216 comparisons
passed across 64 masks, 24 permutations and six fields. The coverage
columns count moved masks, stable masks with zero and one complete pair
separately, then the remaining five rows of the table in order.
The final array sums the coefficients in degrees zero through six
over all vertex permutations. This is a finite-field counting result
only. No cryptographic performance claim is made. [pcc:unverified]

```text
Q vectors classes case_coverage summed_coefficients
2 64 64 [1272, 120, 72, 24, 24, 4, 12, 8] [24, 24, 48, 72, 48, 24, 24]
3 729 76 [1272, 120, 72, 24, 24, 4, 12, 8] [24, 24, 48, 72, 72, 48, 48]
4 4096 90 [1272, 120, 72, 24, 24, 4, 12, 8] [24, 24, 48, 72, 72, 48, 96]
5 15625 106 [1272, 120, 72, 24, 24, 4, 12, 8] [24, 24, 48, 72, 96, 72, 120]
7 117649 144 [1272, 120, 72, 24, 24, 4, 12, 8] [24, 24, 48, 72, 120, 96, 240]
9 531441 190 [1272, 120, 72, 24, 24, 4, 12, 8] [24, 24, 48, 72, 144, 120, 360]
```

## Reproduction

Use Lean 4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
From the repository root set `MATHLIB_PROJECT` to the absolute path of the
[pinned Lake project](README.md#reproduction). The commands also rebuild
the imports. Local replay used cached imports and a fresh output directory
for the three new modules.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum StableMasks.lean MaskRatios.lean MaskPolynomial.lean fixed_masks.rs VertexCycleTable.lean FixedFullCounts.lean ScalePolynomials.lean OrbitSizes.lean InversionClasses.lean
rustc -O --edition 2021 -D warnings fixed_masks.rs -o "$build/fixed_masks"
"$build/fixed_masks"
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
    StableMasks MaskRatios MaskPolynomial
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v StableMasks MaskRatios MaskPolynomial
```

<details>
<summary>SHA-256, theorem audits and kernel replay</summary>

```text
97166dd550111dcfdef8677b8c6dd90019b3b49cd94bb6aeefe0ec68f695f680  StableMasks.lean
249ef89cf1885ff4cd81fa8365f463a809d83ff33f7cf038d698e05b7a5959a6  MaskRatios.lean
028b729d735dc44b6010983f593ce9cd72a8918624e09e1efc10a8a834fee38b  MaskPolynomial.lean
4a9b9f46ee6c6213d2d11ae1747d762ef5daefdf87c9fabd4fc7c790c91cb5a0  fixed_masks.rs
128943a16ba486a590bc916c015b22f5579a10981f3c22710cf21259a97f9ff6  VertexCycleTable.lean
04591d39c7ce4464e478d16dba017bf19273bb54a80e1c4e0ec415bb13936f99  FixedFullCounts.lean
30d3074030c8513316f0c330490b611adb1ff3f7e9d6049d833c30ac37252ffc  ScalePolynomials.lean
a5f46691565c77ba904350b5b711dfac3cfea2a0157784b29417eb46827b606f  OrbitSizes.lean
983a692c304a7de70fa6d6bb710c4c8bae6ea4d8b523f94bd5c32fc59086c74b  InversionClasses.lean

'ChebyshevLocal.live_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.live_stable' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.all_pairs' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.support_move' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.stable_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.mask_unstable' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.mask_switch' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.mask_small' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.mask_full' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.marked_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.marked_opp' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.marked_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.marked_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.pair_exchange' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.marked_action' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.mask_two' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixed_mask_formula' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.invariant_by_masks' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.mask_polynomial' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.scale_mask_polynomial' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying MaskPolynomial
replaying MaskRatios
replaying StableMasks
```

</details>
