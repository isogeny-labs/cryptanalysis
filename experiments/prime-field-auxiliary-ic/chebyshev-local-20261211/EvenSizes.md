# Sizes and stabilizers for even vertex orbits

Let $K$ be a finite field of order $Q$ and put $t=Q-1$. Each tuple
permutes the four vertices, then multiplies edge $ij$ by $u v_i v_j$.
All five scales are units. Parity refers to the vertex permutation,
including in characteristic two. Count tuples with multiplicity even
when they act identically on all vectors.

Write $J$ for the [joint orbit size](JointSizeLaw.lean) and $F=24t^5/J$
for the total number of tuples fixing the vector $q$. The
[direct splitting test](DirectSplit.md) selects the row. [pcc:unverified]

| Test | Even orbit size $A$ | Even fixing tuples $E$ | Odd fixing tuples $O$ |
| --- | ---: | ---: | ---: |
| Split | $J/2$ | $F$ | $0$ |
| Unsplit | $J$ | $F/2$ | $F/2$ |

In both cases $AE=12t^5$. The divisions are exact in the natural numbers.
These are counts of vectors and tuples for a finite group action. [pcc:unverified]

## Derivation

[EvenVectorSizes.lean](EvenVectorSizes.lean) defines `evenOf`, `EvenVectors`
and `evenVectorSize`. Write $a$ for the even class of $q$ and $a'$ for
its image under the swap of vertices zero and one. By `vector_partition`
a vector lies in the joint orbit precisely when its even class is $a$
or $a'$. The equivalence `flipVectors` sends each vector to its relabelling
by that swap. Its inverse uses the same swap. When the classes differ,
`split_disjoint` makes their union disjoint and the equivalence gives
equal cardinalities. Otherwise `unsplit_intact` identifies the joint
orbit with just one fiber. Thus `joint_even_product` gives $J=dA$,
where $d$ is the number of even classes above the joint class.

[ParityStabilizers.lean](ParityStabilizers.lean) counts each sign separately.
An odd fixing tuple exists exactly when $d=1$, by `single_vector_iff`.
In that case choose such a tuple $p$. Postcomposition by $p$ permutes
the entire tuple space. It reverses the sign, and
$p(h(q))=q$ iff $h(q)=q$ by injectivity and $p(q)=q$. Restricting this
bijection gives `pairFixers` and $E=O$. In the split case
`split_fixer_even` forces each fixer to be even. The sign partition
gives $F=E+O$, so the [joint product](JointStabilizers.lean) $JF=24t^5$
reduces to $2AE=24t^5$ in either row. [pcc:unverified]

[EvenSizeLaw.lean](EvenSizeLaw.lean) gives `even_size_law` and
`parity_fixing_law` for any permutation putting the support into the
standard graph labelling. They use `directSplit` and `sizeLaw`, so
evaluating the formulas requires no orbit enumeration. [pcc:unverified]

## Independent checks

[even_sizes.rs](even_sizes.rs) generates two partitions independently
using adjacent swaps for the joint action and the cycles $(012),(013)$
for the even action. Both traversals allow individual scales.
Every vector is checked for compatibility with the swap between fibers.
For each even representative the program compares the observed joint
size with a count of distinct relabelled supports and projective opposite
products times the diagonal class size. It also checks the splitting test,
both orbit sizes, both products and both parity counts by applying
all $24t^5$ tuples. Inversion parity is computed directly. The extension
fields use $i^2=i+1$ over the binary field and $i^2=-1$ over the ternary
field. [pcc:unverified]

Rust 1.78.0 and 1.100.1 produced identical output. The last two columns
sum the counts over one representative per even orbit. The checks cover
669,604 vectors and 44,187,840 representative–tuple pairs. [pcc:unverified]

```text
Q vectors joint even split_joint tuples_tested even_fixed odd_fixed
2 64 11 12 1 288 48 44
3 729 14 15 1 11520 570 554
4 4096 16 20 4 116640 3564 3372
5 15625 19 23 4 565248 13700 13460
7 117649 26 35 9 6531840 98766 97710
9 531441 33 47 14 36962304 407560 405224
```

## Reproduction

Use Lean 4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
Set `MATHLIB_PROJECT` to the absolute path of the
[pinned Lake project](README.md#reproduction) and run from the repository
root. The commands rebuild dependencies. Local checks used cached imports
and a fresh output directory for the three new modules. [pcc:unverified]

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum EvenVectorSizes.lean ParityStabilizers.lean EvenSizeLaw.lean even_sizes.rs SplitVectors.lean OrbitSplitting.lean JointSizeLaw.lean JointStabilizers.lean
rustc -O --edition 2021 -D warnings even_sizes.rs -o "$build/even_sizes"
"$build/even_sizes"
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
    EvenVectorSizes ParityStabilizers EvenSizeLaw
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v EvenVectorSizes ParityStabilizers EvenSizeLaw
```

<details>
<summary>SHA-256 checksums, theorem audits and kernel replay</summary>

```text
5b674d5549b4b2753535cdc00d427c93a6b9e96595e6f7d0686ffb1b5fbdddf1  EvenVectorSizes.lean
c864736f4342fb36928e2ae3419052e757be86ff40721907c59633868c6c36d6  ParityStabilizers.lean
ffbb25024c68787f1242279c207cadbc8b8e98e8029188cf5bc5a5d489f29a24  EvenSizeLaw.lean
24575d618a5e2b830a3998c8c36912eeebb377dafaf23df0e55983c7c74d68a0  even_sizes.rs
1416d61594598a7118f3ae7f73dce8c7761935cd874900d0e04ef08f1705cec1  SplitVectors.lean
8f2b6abd54e9810b5019daeb540d9b788b83fc88211af677c58140301c2a4f31  OrbitSplitting.lean
e1b5469ca480df16576f68597c8489b5bf5e205ffb4475301a2e4ce448f20ce5  JointSizeLaw.lean
3ce54fb9cb3c0931fa0db1a0abef5333c8dce333f468508d70849419a287adee  JointStabilizers.lean

'ChebyshevLocal.flip_vectors_apply' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_same_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.vector_partition' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_disjoint' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.unsplit_intact' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_vector_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.unsplit_vector_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.joint_even_product' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_fixer_even' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_odd_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.unsplit_fix_equal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixing_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_all_even' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_stabilizer' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_fixing_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.unsplit_halves' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_size_law' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.parity_fixing_law' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying EvenSizeLaw
replaying ParityStabilizers
replaying EvenVectorSizes
```

</details>
