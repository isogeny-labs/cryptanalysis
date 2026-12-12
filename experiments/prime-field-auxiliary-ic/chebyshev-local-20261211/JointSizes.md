# Orbit sizes and fixing tuples on every support

Take a square-free quadratic with six coefficients in edge order
$01,02,03,12,13,23$ over a finite field of order $Q$. Write $t=Q-1$.
Apply a permutation of the four vertices followed by multiplication of
each coefficient by $u v_i v_j$ with all five scales nonzero.

The [classification](AllOrbits.md) identifies which vectors are equivalent.
Here we count the distinct vectors in each orbit and the **fixing tuples**
for a vector in it. A tuple includes a permutation and all five scales,
even if another tuple has the same action. The two counts multiply to
$24t^5$ in every characteristic. [pcc:unverified]

## Counts by graph

A labelling here means a distinct set of nonzero positions. Let $w$ be
the number of distinct values among a ratio and its reciprocal in the
two-product cases. Let $W$ be the [full-support width](PermutationOrbits.md).
The last two columns refer to one orbit and one vector, respectively.
[pcc:unverified]

| Index | Support | Labellings | Vectors in orbit | Fixing tuples |
| ---: | --- | ---: | ---: | ---: |
| 0 | Empty | 1 | $1$ | $24t^5$ |
| 1 | One edge | 6 | $6t$ | $4t^4$ |
| 2 | Adjacent edges | 12 | $12t^2$ | $2t^3$ |
| 3 | Matching | 3 | $3t^2$ | $8t^3$ |
| 4 | Star | 4 | $4t^3$ | $6t^2$ |
| 5 | Triangle | 4 | $4t^3$ | $6t^2$ |
| 6 | Path | 12 | $12t^3$ | $2t^2$ |
| 7 | Triangle with pendant edge | 12 | $12t^4$ | $2t$ |
| 8 | Four-cycle | 3 | $3wt^3$ | $8t^2/w$ |
| 9 | Diamond | 6 | $6wt^4$ | $4t/w$ |
| 10 | Complete | 1 | $Wt^4$ | $24t/W$ |

For the cycle and diamond, relabel to put the zero opposite product
last. Set $x=q_{01}q_{23}/(q_{02}q_{13})$. Then $w=1$ if $x^2=1$
and $w=2$ otherwise. In characteristic two only $x=1$ has width one.
For the complete graph, $W$ counts the distinct ordered triples of
opposite products up to common scaling after all permutations. Its
possible values are $1,2,3,6$.

For example, the diamond with coefficients $(1,1,1,0,1,2)$ over
$\mathbb F_5$ has ratio 2 with reciprocal 3. It has $6\cdot2\cdot4^4=3072$
vectors in its orbit and eight fixing tuples. Changing the last
coefficient to 1 halves the orbit size and doubles the stabilizer.
[pcc:unverified]

## Proof and Lean entry points

1. [JointStabilizers.lean](JointStabilizers.lean) constructs a bijection
   on the original tuples by postcomposition with any fixed tuple.
   Relabelling moves the four vertex scales with their vertices.
   If $p$ sends $q$ to $r$, then $p\circ h$ sends $q$ to $r$ exactly
   when $h$ fixes $q$, since $p$ acts injectively. Thus every target
   has the same number of preimages. Counting all tuples gives
   `joint_stabilizer`, including for the zero vector.
2. [LabelledSupports.lean](LabelledSupports.lean) counts the 64 binary
   masks by graph type using kernel reduction. The map taking a vector
   in an orbit to its mask has equally sized fibers. Indeed, any
   permutation sending one mask to another restricts to a bijection of
   the two fibers. Thus `split_support` reduces the problem to the
   number of vectors on a single canonical mask.
3. [OuterSizes.lean](OuterSizes.lean) uses the single class in each of
   rows 0–7. Every assignment of nonzero coefficients on a fixed mask
   occurs, giving $t^n$ choices for $n$ occupied positions. Full support
   stays full, so its orbit is exactly the one counted previously.
4. [ReciprocalSizes.lean](ReciprocalSizes.lean) decomposes the canonical
   cycle or diamond fiber into diagonal classes with ratios $x$ and
   $x^{-1}$. Each has $t^{n-1}$ vectors by the [diagonal formula](OrbitCensus.md).
   Equality of the ratios gives the same class. Otherwise the two
   classes are disjoint.
5. [JointSizeLaw.lean](JointSizeLaw.lean) combines the cases in
   `joint_counts`. The hypothesis on the permutation is supplied for
   every vector by `canonical_vector` in [SupportGraphs.lean](SupportGraphs.lean).
   The lemma `law_independent` shows why the choice does not affect the
   result.

## Direct enumeration

[joint_sizes.rs](joint_sizes.rs) selects the first unseen vector of
each orbit and applies every tuple, retaining repeated multiplier vectors.
The number of hits on the starting vector counts the fixing tuples
directly. The test checks every target has that multiplicity, orbits are
disjoint and exhaustive, and label counts match. It recomputes the size
prediction for every vector using sorted vertex degrees and opposite
products. The extension fields use $i^2=i+1$ over $\mathbb F_2$ and
$i^2=-1$ over $\mathbb F_3$.

Rust 1.78.0 and 1.100.1 gave identical output. The last two columns
report observed extrema among orbit representatives. [pcc:unverified]

```text
Q vectors orbits tuples_per_orbit min_fixed max_fixed
2 64 11 24 2 24
3 729 14 768 4 768
4 4096 16 5832 6 5832
5 15625 19 24576 8 24576
7 117649 26 186624 12 186624
9 531441 33 786432 16 786432
11 1771561 42 2400000 20 2400000
```

## Reproduction

From the repository root, set `MATHLIB_PROJECT` to the
[pinned Lake project](README.md#reproduction) with Lean v4.35.0 and
Mathlib commit `56a005855ea17e0b0958f73ec801ae140b0a1679`.
The commands build the local imports in order and replay the five new modules.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum JointStabilizers.lean LabelledSupports.lean OuterSizes.lean ReciprocalSizes.lean JointSizeLaw.lean joint_sizes.rs AllOrbitCounts.lean SupportGraphs.lean TwoProducts.lean
rustc -O --edition 2021 -D warnings joint_sizes.rs -o "$build/joint-sizes"
"$build/joint-sizes"
cd "$MATHLIB_PROJECT"
export LEAN_PATH="$build"
for module in LocalDimension Sharpness DualModel Sparse Layers Higher MiddleRank Spectrum \
    PairCounts SingularCounts TriangleCounts RankCounts Couplings WeightCounts LocalTotals DimensionCounts \
    SquareOperator ThirdRoots PlaneCounts JointRanks ProductSwap SupportSwap SupportCounts \
    DiagonalAction DiagonalInvariants FullOrbits PairFibers OrbitSizes OrbitHistogram \
    VariablePerms LabelStabilizers CombinedClasses PermutationCounts \
    EdgeRelabel SupportGraphs InversionClasses TwoProducts GraphFibers AllOrbitCounts \
    JointStabilizers LabelledSupports OuterSizes ReciprocalSizes JointSizeLaw
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v JointStabilizers LabelledSupports OuterSizes ReciprocalSizes JointSizeLaw
```

<details>
<summary>SHA-256 and Lean axiom output</summary>

```text
3ce54fb9cb3c0931fa0db1a0abef5333c8dce333f468508d70849419a287adee  JointStabilizers.lean
8fd9bbe00653a89d58070034a5322653b52976014760a2dd94a155d84875566a  LabelledSupports.lean
517b5b8b41659186c9fd33a1943d6dc19d9e960a0d84002e1376711536cc48fa  OuterSizes.lean
f40ce856106f0cc6a8ce31baba91b77cd486f59df5116e7768c81d649b20b7b2  ReciprocalSizes.lean
e1b5469ca480df16576f68597c8489b5bf5e205ffb4475301a2e4ce448f20ce5  JointSizeLaw.lean
a1fcd5fe383ef1a59317c5aa2537a9b2597ef15cf006c38ba4016269a6189170  joint_sizes.rs
8c1666b778d8863c309c69341377d099c6c8235cb5087145803aa3d40cf41a94  AllOrbitCounts.lean
c2c10715d65877de44a9cd2df4cc15031caf580205ecde7a3b1e44344743cb16  SupportGraphs.lean
50928a556bd0bbd1b52a2afe074bcc4d7856f7875c47c99dffc2674109c6344f  TwoProducts.lean
```

```text
'ChebyshevLocal.edge_weight_at' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.move_rescale' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.applyTuple_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.post_apply' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.tuple_fiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.joint_stabilizer' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixing_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.labelled_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.tuple_mask' depends on axioms: [propext]
'ChebyshevLocal.move_injective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.joint_size_congr' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.move_mask' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.target_fiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.small_joint_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.small_joint_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.full_joint_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.disjoint_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.double_diagonal_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.reciprocal_union' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.double_scale_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.reciprocal_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.double_joint_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.full_shape' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.two_product_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.size_law' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.joint_counts' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.law_independent' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>
