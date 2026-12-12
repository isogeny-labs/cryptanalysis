# Largest orbits under even vertex permutations

Let $K$ be a finite field of order $Q$ and set $t=Q-1$. An even
permutation of four vertices relabels the six coefficients. Each
coefficient on edge $ij$ is then multiplied by $u v_i v_j$, with all
five scales nonzero. Use the graph of nonzero coefficients as the support.

The maximum even orbit size is **$12t^4$**. The minimum number of even
tuples fixing one vector is **$t$**. Both extrema occur precisely on
the following supports, with arbitrary nonzero coefficients on their
edges. [pcc:unverified]

| Support | Sorted degrees | Fields | Largest even orbits |
| --- | --- | --- | ---: |
| Triangle with a pendant edge | $1,2,2,3$ | All | 1 |
| Two adjacent edges | $0,1,1,2$ | $Q=2$ only | 1 |

Thus $L=1+[Q=2]$ even orbits are largest and $12t^4 L$ vectors
belong to them. In particular the binary field has $24$ such vectors.
The extra orbit requires the field itself to have two elements.
[pcc:unverified]

## Why these supports

[EvenSharp.lean](EvenSharp.lean) combines the
[sharp joint bound](Extrema.md) and [even sizes](EvenSizes.md).
An even orbit is either a full joint orbit or half of it. Consequently
it reaches the joint bound exactly when that bound holds with equality
and the joint orbit stays intact. This is `even_sharp`.

For the triangle with a pendant edge, two adjacent edges and the path
on four vertices, there is at most one complete pair of opposite edges.
By `sparse_extreme_split` only the path splits among these three shapes.
The path and the adjacent edges reach the joint bound only over the
binary field. A diamond reaches it only when the two nonzero opposite
products $a,b$ satisfy $(a/b)^2\ne1$. Since $b\ne0$, this says
$a^2\ne b^2$, exactly the splitting condition by `diamond_split_ratio`.
The path and the eligible diamonds therefore drop out. In the graph
table, `even_extreme_cases` leaves shape $7$ and, just for $Q=2$,
shape $2$. [pcc:unverified]

## Kernel and equality

[EvenKernel.lean](EvenKernel.lean) defines `evenKernel` by quantifying
over all vectors. Every tuple fixing every vector has the identity
permutation by the [joint kernel calculation](TupleKernel.lean).
Hence each such tuple is even. The kernel consists exactly of
$$
(\mathrm{id},c^{-2},c,c,c,c),\qquad c\in K^\times .
$$
These are $t$ distinct tuples. An even stabilizer contains the kernel.
At size $t$, the inclusion is a bijection of finite sets, so every even
fixer belongs to the kernel. Conversely equality of those sets gives
the minimum. This argument counts tuples even when different ones
give the same transformation.

With $A$ the even orbit size and $E$ the even fixing count, the identity
$AE=12t^5$ and $A\le12t^4$ give $E\ge t$. Positivity makes both equality
conditions equivalent. The theorem `even_extreme_kernel` combines these
facts, and `even_extreme_attained` fills a triangle with a pendant
edge with unit coefficients to attain both bounds. [pcc:unverified]

## Counting the orbits

[EvenExtremeCounts.lean](EvenExtremeCounts.lean) uses `small_count`
to count one joint class per eligible graph shape. The shapes are
disjoint. The lemma `selected_fibers` counts preimages when the fiber
size is constant on the selected classes. Apply it to the forgetful
map with fiber size one, then to the map from vectors to even classes
with fiber size $12t^4$. This yields `largest_even_classes`,
`largest_even_vectors` and `minimal_even_vectors`. [pcc:unverified]

## Independent checks

[even_extrema.rs](even_extrema.rs) constructs orbits by flood-fill
with the cycles $(012),(013)$ and individual scales. It compares the
observed maximum with the degree test on every vector. Separately, it
enumerates permutations by inversion parity and all five scales. It
finds the common kernel by testing the six basis vectors and compares
its full set of tuple identifiers to the predicted family. It then
tests equality of each representative's stabilizer with the kernel
and checks the sizes, minimum, and both counts. The extension fields
use $i^2=i+1$ over the binary field and $i^2=-1$ over the ternary field.
[pcc:unverified]

Rust 1.78.0 and 1.100.1 agreed on all 669,604 vectors and 22,093,920
representative–tuple pairs. The final column excludes basis checks.
[pcc:unverified]

```text
Q vectors orbits max_size min_fix largest vectors_at_max rep_tuple_pairs
2 64 12 12 1 2 24 144
3 729 15 192 2 1 192 5760
4 4096 20 972 3 1 972 58320
5 15625 23 3072 4 1 3072 282624
7 117649 35 15552 6 1 15552 3265920
9 531441 47 49152 8 1 49152 18481152
```

## Reproduction

Use Lean 4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
Set `MATHLIB_PROJECT` to the absolute path of the
[pinned Lake project](README.md#reproduction) and run from the repository
root. These commands rebuild the dependencies. The local replay used
cached imports and a fresh output directory for the three new modules.
[pcc:unverified]

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum EvenSharp.lean EvenKernel.lean EvenExtremeCounts.lean even_extrema.rs EvenSizeLaw.lean EvenVectorSizes.lean SharpOrbits.lean TupleKernel.lean SplitProducts.lean
rustc -O --edition 2021 -D warnings even_extrema.rs -o "$build/even_extrema"
"$build/even_extrema"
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
    EvenSharp EvenKernel EvenExtremeCounts
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v EvenSharp EvenKernel EvenExtremeCounts
```

<details>
<summary>SHA-256 checksums, theorem audits and kernel replay</summary>

```text
3627b9aaee5bee7aa7adfb942ad86dce7dd1e6dfefdc73db4a13814dee4d8214  EvenSharp.lean
c056db129f782404a6a677edbb2acdaa6ef2ceb156e5e409e91b1283bdc306a3  EvenKernel.lean
553ebf0170fb2d6c8844c14a03ea7eb18ea8426585ca038cf50a971586dc2ced  EvenExtremeCounts.lean
16d76f06063b1cfd789aa639c467c256df23f36a4b57d8cf3e66d79ce9b21872  even_extrema.rs
ffbb25024c68787f1242279c207cadbc8b8e98e8029188cf5bc5a5d489f29a24  EvenSizeLaw.lean
5b674d5549b4b2753535cdc00d427c93a6b9e96595e6f7d0686ffb1b5fbdddf1  EvenVectorSizes.lean
80c948e5f584a1b3ce5d99296aba7a5af47bb8ef90c85df48282953d34a97eab  SharpOrbits.lean
6a2c58d4aa5d410bcd18e5138dfdbb54089ea7e8b5f046d0ad50e295b15e8a4b  TupleKernel.lean
3e61a9c0159a21a32a7f81290046ae6dcf50e8bb3406ef1d031a33dfbbf5abda  SplitProducts.lean

'ChebyshevLocal.sparse_extreme_split' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.diamond_split_ratio' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_sharp' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_extreme_cases' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_kernel_trivial' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_kernel_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_kernel_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_minimal_kernel' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_fixing_sharp' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_extreme_kernel' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_extreme_attained' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.selected_fibers' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_largest_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.extreme_unsplit' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.extreme_support_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.largest_even_classes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.largest_even_vectors' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.minimal_even_vectors' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying EvenExtremeCounts
replaying EvenKernel
replaying EvenSharp
```

</details>
