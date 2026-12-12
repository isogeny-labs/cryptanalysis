# Fixed vectors of a weighted permutation

Let $\sigma$ permute a finite index set $I$. Give each index a nonzero
weight $w_i$ in a field $K$. We seek all solutions of

$$
v_i=w_i v_{\sigma(i)}\qquad (i\in I).
$$

Include fixed indices as cycles of length one. Call a cycle $C$ **good**
when $\prod_{i\in C} w_i=1$. Let $g$ count the good cycles.
For a finite field of order $Q$ the counts are as follows. [pcc:unverified]

| Vectors | Count |
| --- | ---: |
| All fixed vectors | $Q^g$ |
| Full-support fixed vectors, all cycles good | $(Q-1)^g$ |
| Full-support fixed vectors, some cycle bad | $0$ |

Both the seed construction and its inverse work over any field. For
empty $I$ there is one empty vector, which has full support vacuously.

## One turn around a cycle

Choose a representative $r$ on a cycle of length $m$. Put
$P_j=\prod_{k=0}^{j-1}w_{\sigma^k(r)}$ with $P_0=1$.
Following the equations yields

$$
v_r=P_j v_{\sigma^j(r)},\qquad v_r=P_m v_r.
$$

All $P_j$ are nonzero. If $P_m\ne1$, the representative value must be
zero and hence so must every value on the cycle. Otherwise take any
$a_C\in K$ and assign $v_{\sigma^j(r)}=a_C/P_j$ for $0\le j<m$.
The last equation holds because $P_m=1$. On the forced-zero cycles
use the same rule with $a_C=0$. Reading off the values at the good
representatives recovers all the free parameters. A cycle with nonzero
seed is nonzero everywhere. This gives the two counts with no restriction
on the characteristic, even when it divides a cycle length.

## Examples over the field of order five

Take $\sigma=(0)(1\,2)$. The singleton product is $w_0$ and the other
product is $w_1 w_2$. [pcc:unverified]

| Weights | Products modulo five | All fixed | Full support |
| --- | --- | ---: | ---: |
| $(1,2,3)$ | $(1,1)$ | 25 | 16 |
| $(2,2,3)$ | $(2,1)$ | 5 | 0 |
| $(2,2,2)$ | $(2,4)$ | 1 | 0 |

For the middle row the vectors are exactly $(0,2b,b)$ for $b\in K$.

## Lean proof map

1. [CyclePositions.lean](CyclePositions.lean) uses `SameCycle` classes
   so that singleton cycles are included. The minimal period gives a
   bijective traversal of each class. The lemma `segment_whole` identifies
   the product along this traversal with the product over the class.
2. [WeightedSolutions.lean](WeightedSolutions.lean) proves
   `bad_cycle_zero` and constructs `fixedParameters`, a bijection from
   the fixed vectors to functions from good cycles to the field. The
   lemma `spread_through` verifies the return step at the period boundary.
3. [WeightedCounts.lean](WeightedCounts.lean) uses nonzero seeds for
   `fullParameters`. Theorems `weighted_count` and `weighted_full_count`
   give the finite counts.
4. [EdgeFixedCounts.lean](EdgeFixedCounts.lean) specializes to the
   [quadratic coefficient action](JointSizes.md). For a vertex permutation
   $s$, the six indices are unordered pairs $ij$ in order
   $01,02,03,12,13,23$. The output at $ij$ reads the input at
   $s(i)s(j)$ and multiplies it by $u v_i v_j$, where the $v_i$ here
   are the four vertex scales. The product test uses cycles of this
   **edge permutation**. Theorems `tuple_fixed_count` and
   `tuple_full_fixed_count` count fixed six-vectors for any given tuple. [pcc:unverified]

## Independent enumeration

[weighted_cycles.rs](weighted_cycles.rs) first checks the three worked
examples. For each general case it enumerates every vector and tests each
coordinate equation directly, comparing the two counts with a separate
cycle walk. For lengths zero through the listed maximum it takes every
permutation and every nonzero weight assignment. A separate loop covers
all vertex permutations and five-scale tuples over the four listed
fields. The extensions use $i^2=i+1$ over $\mathbb F_2$ and $i^2=-1$
over $\mathbb F_3$.

Rust 1.78.0 and 1.100.1 produced identical output. [pcc:unverified]

```text
Q max_length general_cases
2 4 34
3 4 443
4 4 2128
5 4 6565
9 3 3209
Q six_edge_tuples
2 24
3 768
4 5832
5 24576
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
sha256sum CyclePositions.lean WeightedSolutions.lean WeightedCounts.lean EdgeFixedCounts.lean weighted_cycles.rs ExtremalCounts.lean JointStabilizers.lean EdgeRelabel.lean
rustc -O --edition 2021 -D warnings weighted_cycles.rs -o "$build/weighted-cycles"
"$build/weighted-cycles"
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
    CyclePositions WeightedSolutions WeightedCounts EdgeFixedCounts
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v CyclePositions WeightedSolutions WeightedCounts EdgeFixedCounts
```

<details>
<summary>SHA-256 and Lean axiom output</summary>

```text
a8e0983c1688a5caafb86bc197fd7a4e5de6715cef79836bde1ef995ae967746  CyclePositions.lean
b4c97d50171546dd8f7991fb17ad5c65636155ac62ba4be58689ef6a23ae6c21  WeightedSolutions.lean
078b7291355a3ac9c8ff04455dbe567df628b922136656dc20d2b3bb85e8dfa1  WeightedCounts.lean
6af7f105157f3eb8cd2fd728bc0eb409582a37c19cea7e3824dbcc1737b13eba  EdgeFixedCounts.lean
7f28aaf1d2707a61a971cc18c87208ffe69c5ae609427429a39e13d1eeb94407  weighted_cycles.rs
093007c3095ee452f0a9ed1f8f709c2729e3a747b0b0ed8bd9bcb322a4c0a2f5  ExtremalCounts.lean
3ce54fb9cb3c0931fa0db1a0abef5333c8dce333f468508d70849419a287adee  JointStabilizers.lean
850bba2f4d9b23201a7ec355894c3d16e7dbaa8a39b2c59c746856fb4f867ffc  EdgeRelabel.lean
```

```text
'ChebyshevLocal.cycle_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.cycle_out' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.cycle_iterate' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.cycle_close' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.cycle_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.cycle_positive' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.cycle_reach' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.cycle_index_spec' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.cycle_index_at' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.segment_whole' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.singleton_weight' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixedParameters' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.segment_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixed_walk' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.bad_seed' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.bad_cycle_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.spread_before' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.spread_out' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.spread_through' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.spread_fixed' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fullParameters' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.full_requires_good' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.spread_nonzero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.bad_full_empty' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.weighted_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.weighted_full_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.tuple_fixed_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.tuple_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.tuple_fixed_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.tuple_full_fixed_count' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>
