# Kernel and sharp symmetry bounds

Let $K$ be a finite field of order $Q$, $t=Q-1$ and $h=\gcd(2,t)$.
On the six coefficients of a square-free quadratic, permute the four
vertices and then multiply the coefficient on edge $ij$ by $u v_i v_j$,
where all five scales belong to $K^\times$.

The largest orbit contains **$12t^4$ vectors**. The minimum number of
tuples fixing one vector is **$2t$**. These extrema occur together,
precisely on the following vectors. [pcc:unverified]

| Support graph | Condition | Number of largest orbits |
| --- | --- | ---: |
| Triangle with a pendant edge | Always | 1 |
| Diamond (one missing edge) | Ratio $x$ satisfies $x^2\ne 1$ | $(t-h)/2$ |
| Two adjacent edges | $Q=2$ | $[t=1]$ |
| Path on four vertices | $Q=2$ | $[t=1]$ |

Here $[t=1]$ is one when $t=1$ and zero otherwise. For a diamond take
the two nonzero entries among $q_{01}q_{23}, q_{02}q_{13}, q_{03}q_{12}$
and divide one by the other. The condition is unchanged on taking the
reciprocal. Thus the total numbers of largest orbits and of vectors
in those orbits are

$$
L=1+(t-h)/2+2[t=1],\qquad 12t^4 L .
$$

## Why a common scale remains

A tuple in the kernel fixes **every** coefficient vector. Test on a
vector supported on one edge at a time. Nonzero multipliers preserve
the occupied position, so the permutation must fix every edge. Each
vertex is the common endpoint of two of its incident edges, forcing
the vertex permutation to be the identity.

Testing the all-ones vector gives $u v_i v_j=1$ for each pair.
For any two vertices compare their edges to a third vertex and cancel
the common nonzero factors. Thus every $v_i$ equals a common $c$ and
$u=c^{-2}$. Conversely, these scales fix all six entries. There are
exactly $t$ such tuples. [TupleKernel.lean](TupleKernel.lean) gives
the equivalence with $K^\times$ in `kernelEquiv`. Even a vector
attaining the minimum has twice as many fixing tuples as the kernel.

## Sharpness and equality

[SharpOrbits.lean](SharpOrbits.lean) applies the
[orbit sizes by graph](JointSizes.md) to a canonical relabelling.
For the first eight graphs the size is $m t^n$ for $m$ labelled
supports and $n$ occupied positions. Here $m\le 12$ and $n\le 4$.
The cases with $m=12$ are adjacent edges, the path and the triangle
with a pendant edge. Only the last has $n=4$. The two lower powers
tie it exactly when $t=1$.

A cycle gives at most $6t^3$. A diamond gives $6t^4$ for a self-inverse
ratio and $12t^4$ otherwise. The full-support width is at most six, so
its orbit has at most $6t^4$ vectors. The triangle with a pendant edge
attains the maximum over every field. Now apply the identity
$|\mathrm{orbit}|\cdot|\mathrm{fixing\ tuples}|=24t^5$.
Theorems `sharp_orbits`, `fixing_sharp`, `extremal_cases` and
`extremal_attained` give both bounds, every equality case and a witness.

[ExtremalDiamonds.lean](ExtremalDiamonds.lean) handles the diamond
contribution. Among the $t$ nonzero ratios, exactly $h$ are their own
inverses because $K^\times$ is cyclic. The others form distinct
reciprocal pairs. The weighted sum in `weighted_inverse` gives weight
two to a fixed point and weight one to each member of a pair, so
every class contributes twice. This includes characteristic two,
where only 1 is fixed.

[ExtremalCounts.lean](ExtremalCounts.lean) sums over the eleven graph
types. Each largest class has exactly $12t^4$ preimages among the
vectors. See `largest_classes`, `largest_vectors` and `fewest_fixers`.
For example, over the field of order three every ratio is self-inverse,
so the triangle with a pendant edge is the sole extremal type.

## Direct checks

[extrema.rs](extrema.rs) tests every tuple on the six basis vectors
and compares the resulting kernel with the description above. For the
orbit check it enumerates all tuples from one representative per orbit,
counts distinct images and returns to the starting vector, then finds
both extrema. Only afterwards does it compare membership for every
vector with the degree sequence and opposite-product test. Field
arithmetic uses $i^2=i+1$ over $\mathbb F_2$ and $i^2=-1$ over
$\mathbb F_3$ for the two extensions.

Rust 1.78.0 and 1.100.1 produced identical output. [pcc:unverified]

```text
Q kernel max_orbit min_fixed max_orbits max_vectors
2 1 12 2 3 36
3 2 192 4 1 192
4 3 972 6 2 1944
5 4 3072 8 2 6144
7 6 15552 12 3 46656
9 8 49152 16 4 196608
11 10 120000 20 5 600000
```

## Reproduction

From the repository root, set `MATHLIB_PROJECT` to the
[pinned Lake project](README.md#reproduction) with Lean v4.35.0 and
Mathlib commit `56a005855ea17e0b0958f73ec801ae140b0a1679`.
The commands build the local imports in order and replay the four new modules.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum TupleKernel.lean SharpOrbits.lean ExtremalDiamonds.lean ExtremalCounts.lean extrema.rs JointSizeLaw.lean JointStabilizers.lean InversionClasses.lean
rustc -O --edition 2021 -D warnings extrema.rs -o "$build/extrema"
"$build/extrema"
cd "$MATHLIB_PROJECT"
export LEAN_PATH="$build"
for module in LocalDimension Sharpness DualModel Sparse Layers Higher MiddleRank Spectrum \
    PairCounts SingularCounts TriangleCounts RankCounts Couplings WeightCounts LocalTotals DimensionCounts \
    SquareOperator ThirdRoots PlaneCounts JointRanks ProductSwap SupportSwap SupportCounts \
    DiagonalAction DiagonalInvariants FullOrbits PairFibers OrbitSizes OrbitHistogram \
    VariablePerms LabelStabilizers CombinedClasses PermutationCounts \
    EdgeRelabel SupportGraphs InversionClasses TwoProducts GraphFibers AllOrbitCounts \
    JointStabilizers LabelledSupports OuterSizes ReciprocalSizes JointSizeLaw \
    TupleKernel SharpOrbits ExtremalDiamonds ExtremalCounts
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v TupleKernel SharpOrbits ExtremalDiamonds ExtremalCounts
```

<details>
<summary>SHA-256 and Lean axiom output</summary>

```text
6a2c58d4aa5d410bcd18e5138dfdbb54089ea7e8b5f046d0ad50e295b15e8a4b  TupleKernel.lean
80c948e5f584a1b3ce5d99296aba7a5af47bb8ef90c85df48282953d34a97eab  SharpOrbits.lean
df26ea1795e14abb54f964b2f93184ed73ae98386ce8633775f2b9745e81d9c4  ExtremalDiamonds.lean
093007c3095ee452f0a9ed1f8f709c2729e3a747b0b0ed8bd9bcb322a4c0a2f5  ExtremalCounts.lean
722ecfcf05539dc6cb6bca4f3febc221c9d27b1989018e997a1341d2239c5a05  extrema.rs
e1b5469ca480df16576f68597c8489b5bf5e205ffb4475301a2e4ce448f20ce5  JointSizeLaw.lean
3ce54fb9cb3c0931fa0db1a0abef5333c8dce333f468508d70849419a287adee  JointStabilizers.lean
983a692c304a7de70fa6d6bb710c4c8bae6ea4d8b523f94bd5c32fc59086c74b  InversionClasses.lean
```

```text
'ChebyshevLocal.edge_faithful' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.trivial_indices' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.trivial_scales' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.constant_scales' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.central_trivial' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.kernel_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.kernel_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.partial_bound' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.sharp_orbits' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixing_sharp' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.extremal_cases' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.extremal_attained' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.largest_mk' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.weighted_inverse' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.diamond_largest' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.diamond_extrema' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.largest_on_graph' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.extreme_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.largest_classes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.extreme_fiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.largest_vectors' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fewest_fixers' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>
