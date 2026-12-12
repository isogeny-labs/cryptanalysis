# Full-support orbits under diagonal rescaling and variable permutation

Let $K$ be a finite field of order $Q$, $t=Q-1$ and $d=\gcd(3,t)$.
Consider the six **nonzero** coefficients $q_{ij}$ of a square-free quadratic
in four variables, in order $01,02,03,12,13,23$. Allow all variable
permutations and all rescalings $q_{ij}\mapsto u v_i v_j q_{ij}$ with
$u,v_0,\ldots,v_3\in K^\times$. The number of orbits is

$$
\frac{t^2+3t+2d}{6}.
$$

Define the **width** of an orbit as the number of [diagonal classes](DiagonalOrbits.md)
it contains. The table counts orbits of actual six-vectors. [pcc:unverified]

| Width | Number of orbits | Six-vectors per orbit |
| ---: | ---: | ---: |
| 1 | $1$ | $t^4$ |
| 2 | $(d-1)/2$ | $2t^4$ |
| 3 | $t-1$ | $3t^4$ |
| 6 | $(t^2+3-3t-d)/6$ | $6t^4$ |

The divisions take place in the integers, including for fields of
characteristic two or three. The Lean formula groups the subtractions
as $(t^2+3)-(3t+d)$ to avoid early truncation in natural numbers.

## Reduction to three products

Write $A=q_{01}q_{23}$, $B=q_{02}q_{13}$ and $C=q_{03}q_{12}$.
Rescaling multiplies all three by $u^2v_0v_1v_2v_3$. Conversely,
the [diagonal criterion](DiagonalAction.lean) realizes every change
of the six nonzero coefficients that preserves the projective triple.
A permutation of vertices sends disjoint edges to disjoint edges.
Swapping vertices 1 and 2 exchanges $A,B$, while swapping 2 and 3
exchanges $B,C$. This realizes all six permutations of the triple.
[VariablePerms.lean](VariablePerms.lean) checks both directions on
indices and proves `combined_products` for the coefficient vectors. [pcc:unverified]

Normalize the triple to $(x,1,y)=(A/B,1,C/B)$. Every label $(x,y)$
occurs. After permuting entries, divide by the new middle entry.
[LabelStabilizers.lean](LabelStabilizers.lean) counts the permutations
fixing a label after this normalization.

* The three swaps fix the labels with $x=1$, $y=1$ or $x=y$, respectively.
* A three-cycle fixes exactly the labels with $y=x^2$ and $x^3=1$.
  Its inverse has the same fixed labels.
* The identity fixes every label.

Thus $(1,1)$ has width one. Each nontrivial cube root gives a label of
width two, paired with its inverse. Exactly two equal entries give width
three. All other labels have width six. [CombinedClasses.lean](CombinedClasses.lean)
identifies the fiber over each quotient element with its labels, then
recovers the original vectors by choosing four further nonzero coefficients
freely for each label.

## Counting the widths

Write $c_j$ for the number of orbits of width $j$. The cyclic group
$K^\times$ has $d$ cube roots of unity. Each swap fixes $t$ labels.
Counting the constant label, the fixed labels of a three-cycle, the
incidences with swaps and finally all labels gives

$$
\begin{aligned}
c_1&=1,\\
c_1+2c_2&=d,\\
3c_1+3c_3&=3t,\\
c_1+2c_2+3c_3+6c_6&=t^2.
\end{aligned}
$$

[PermutationCounts.lean](PermutationCounts.lean) proves these equations
in `width_equations` and solves them in `combined_distribution`.
For example, $Q=4$ gives a constant orbit, one exceptional orbit and two
width-three orbits. Their sizes sum to $(1+2+2\cdot3)3^4=729$. [pcc:unverified]

## Independent enumeration

[permutation_orbits.rs](permutation_orbits.rs) scans all $t^6$ vectors.
For each unseen vector it applies every one of the $t^5$ scale tuples and
records the diagonal class of each result. It applies all 24 vertex
permutations to class representatives, grouping by the resulting class IDs.
This suffices because relabeling vertices permutes the four vertex scales.
Only after grouping does it test the cube-root criterion. It also checks
that each permutation of the products occurs four times. The two extension
fields use $i^2=i+1$ over $\mathbb F_2$ and $i^2=-1$ over $\mathbb F_3$.

Rust 1.78.0 and 1.100.1 produced the same output. [pcc:unverified]

```text
Q vectors diagonal w1 w2 w3 w6 total
2 1 1 1 0 0 0 1
3 64 4 1 0 1 0 2
4 729 9 1 1 2 0 4
5 4096 16 1 0 3 1 5
7 46656 36 1 1 5 3 10
9 262144 64 1 0 7 7 15
11 1000000 100 1 0 9 12 22
```

## Reproduction

Start in the repository root. Set `MATHLIB_PROJECT` to the
[pinned Lake project](README.md#reproduction) with Lean v4.35.0 and
Mathlib commit `56a005855ea17e0b0958f73ec801ae140b0a1679`.
The commands build the local imports in order and replay the four new modules.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum VariablePerms.lean LabelStabilizers.lean CombinedClasses.lean PermutationCounts.lean permutation_orbits.rs FullOrbits.lean DiagonalAction.lean OrbitSizes.lean
rustc -O --edition 2021 -D warnings permutation_orbits.rs -o "$build/perms"
"$build/perms"
cd "$MATHLIB_PROJECT"
export LEAN_PATH="$build"
for module in LocalDimension Sharpness DualModel Sparse Layers Higher MiddleRank Spectrum \
    PairCounts SingularCounts TriangleCounts RankCounts Couplings WeightCounts LocalTotals DimensionCounts \
    SquareOperator ThirdRoots PlaneCounts JointRanks ProductSwap SupportSwap SupportCounts \
    DiagonalAction DiagonalInvariants FullOrbits PairFibers OrbitSizes OrbitHistogram \
    VariablePerms LabelStabilizers CombinedClasses PermutationCounts
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v VariablePerms LabelStabilizers CombinedClasses PermutationCounts
```

<details>
<summary>SHA-256 and Lean axiom output</summary>

```text
8c6113644b4c97760ea79f02eeee68a2b43c8f98b2396ca166cdc304934aa403  VariablePerms.lean
6a92cbafe406e759662c472f501020dc16adac4755073e4af43b161649d27342  LabelStabilizers.lean
2eaa144f8020051a0589494613f25a27f9732962bf319946bc5b3e0561855e1e  CombinedClasses.lean
53e32bcc11721feaccb91c0f9e85ba7fbb0c684f96da32c48874e536031b56d6  PermutationCounts.lean
5c1461cf8d6e40071989ebdaa29572fda8ea5a84002dafb30c300c948eda344a  permutation_orbits.rs
f4ffaa5f3cda8c6486f0b140aa6c48075e24916e551b6dd66a898548565c3ea6  FullOrbits.lean
11e440f5f586d411f08d707bd9828c6d34df853a5b7adae6b5c884105227316e  DiagonalAction.lean
a5f46691565c77ba904350b5b711dfac3cfea2a0157784b29417eb46827b606f  OrbitSizes.lean
```

```text
'ChebyshevLocal.perm_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.induced_perm' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.lift_perm' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.products_reindex' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.units_proportional' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.combined_products' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.norm_entry' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.normalize_permute' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.relabel_one' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.relabel_mul' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.ratio_permute' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.combined_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.peer_equivalence' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.trans_first' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.trans_last' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.trans_outer' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixed_cycle' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixed_inverse' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixed_other_cycle' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.stabilizer_formula' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.label_fiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.label_size_mul' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.cycle_shape' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.label_partition' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.combinedSetoid' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.combinedParameters' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.size_congr' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.width_label' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.label_in_class' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.width_fiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.widths_allowed' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.combined_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.tick_nat' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.width_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.width_total' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.tick_unit' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.cube_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.cyclic_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.equal_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.repeated_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.width_equations' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.combined_distribution' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>
