# All quadratic coefficient orbits under rescaling and permutation

Let $K$ be a finite field of order $Q$. Give the six coefficients of a
square-free quadratic in four variables the edge order $01,02,03,12,13,23$.
Allow zeros, including the zero vector. We identify vectors under arbitrary
vertex permutations and rescalings $q_{ij}\mapsto u v_i v_j q_{ij}$ by
five nonzero elements of $K$.

Write $t=Q-1$, $h=\gcd(2,t)$ and $d=\gcd(3,t)$. Set

$$
I=(t+h)/2,\qquad F=(t^2+3t+2d)/6.
$$

The counts by number of nonzero entries, starting at zero, are
$(1,1,2,3,1+I,I,F)$. Their sum is **$8+t+h+F$**. All arithmetic here
is in the integers. These formulas include characteristic two and
characteristic three. [pcc:unverified]

## How to identify an orbit

Draw an edge for each nonzero coefficient. Relabel the four vertices to
match a row of the table. The last column counts orbits across all
labellings of that graph. [pcc:unverified]

| Lean index | Support graph | Representative mask | Orbits |
| ---: | --- | --- | ---: |
| 0 | Empty | `000000` | 1 |
| 1 | One edge | `100000` | 1 |
| 2 | Two adjacent edges | `110000` | 1 |
| 3 | Perfect matching | `100001` | 1 |
| 4 | Star | `111000` | 1 |
| 5 | Triangle and isolated vertex | `110100` | 1 |
| 6 | Path on four vertices | `110001` | 1 |
| 7 | Triangle with pendant edge | `111001` | 1 |
| 8 | Four-cycle | `110011` | $I$ |
| 9 | Diamond (one missing edge) | `111011` | $I$ |
| 10 | Complete graph | `111111` | $F$ |

Compute the opposite products $A=q_{01}q_{23}$, $B=q_{02}q_{13}$
and $C=q_{03}q_{12}$ after relabelling.

* In the first eight rows at most one product is nonzero. The support
  alone determines the orbit.
* For the cycle and diamond, $A,B$ are nonzero and $C=0$.
  Record the unordered pair $\{A/B,B/A\}$.
* For the complete graph, record $(A,B,C)$ up to permutation and
  common nonzero scaling, as in the [full-support proof](PermutationOrbits.md).

For instance, over $\mathbb F_7$ the ratio classes are $\{1\}$,
$\{6\}$, $\{2,4\}$ and $\{3,5\}$. Each gives one cycle orbit and one
diamond orbit. The four-edge count includes one further orbit for the
triangle with a pendant edge. [pcc:unverified]

## Proof

[EdgeRelabel.lean](EdgeRelabel.lean) shows that relabelling preserves
diagonal equivalence. Thus a permutation followed by a rescaling
defines an equivalence relation, `jointOrbit`. Its quotient
`JointClasses` is taken on the actual six-vectors.

[SupportGraphs.lean](SupportGraphs.lean) distinguishes the graphs by
edge count, number of complete opposite pairs and presence of a
degree-three vertex. Lean checks that each of the 64 patterns can be
sent to its representative by a permutation and that every relabelling
of a representative has the same graph index. The finite checks in
`normalize_graph` and `shape_canonical` use kernel reduction. The
lemma `weight_mk` connects the index to the number of nonzero entries.

For a fixed labelled support with $m$ complete opposite pairs,
the [diagonal count](OrbitCensus.md) is $t^{\max(m-1,0)}$.
This gives a single class on each canonical support in the first eight
rows. Relabelling reaches every support of the same type.

For the cycle and diamond, the [diagonal criterion](DiagonalAction.lean)
reduces a vector to $(1,1,b,0,1,x)$, with $x=A/B$ and $b=0$ or $1$
respectively. A permutation taking one such vector to another up to
rescaling must preserve the zero product and can at most exchange the
two nonzero ones. Swapping vertices 1 and 2 realizes the exchange and
rescaling then gives the representative for $x^{-1}$.
[TwoProducts.lean](TwoProducts.lean) proves both directions for
arbitrary vectors with the indicated masks in `double_criterion`.
[pcc:unverified]

[InversionClasses.lean](InversionClasses.lean) counts the quotient of
$K^\times$ by inversion. Every element contributes one, with one extra
for a fixed element, so every orbit contributes two. The fixed elements
are the $h$ solutions of $x^2=1$ in the cyclic group of order $t$.
The number of orbits is therefore $I$. In characteristic two $h=1$.

[GraphFibers.lean](GraphFibers.lean) establishes a singleton for each
of the first eight graph types, bijections from the inversion quotient
for the next two, and a bijection from the previous full-support quotient
for the last. [AllOrbitCounts.lean](AllOrbitCounts.lean) sums these
fibers. The main results are `graph_count`, `all_histogram` and `all_total`.

## Independent enumeration

[all_orbits.rs](all_orbits.rs) constructs a partition by scanning all
$Q^6$ vectors. For each unseen vector it applies all 24 vertex permutations
and every distinct multiplier vector arising from the $t^5$ scale tuples.
It checks that the resulting sets are disjoint and cover all vectors.
Afterwards it checks all 64 masks, groups the orbits independently by
sorted vertex degrees and checks that the two ratio classifications
give bijections. The extension fields use $i^2=i+1$ over $\mathbb F_2$
and $i^2=-1$ over $\mathbb F_3$.

Rust 1.78.0 and 1.100.1 produced identical output. [pcc:unverified]

```text
Q vectors [counts by weight 0 to 6] total
2 64 [1, 1, 2, 3, 2, 1, 1] 11
3 729 [1, 1, 2, 3, 3, 2, 2] 14
4 4096 [1, 1, 2, 3, 3, 2, 4] 16
5 15625 [1, 1, 2, 3, 4, 3, 5] 19
7 117649 [1, 1, 2, 3, 5, 4, 10] 26
9 531441 [1, 1, 2, 3, 6, 5, 15] 33
11 1771561 [1, 1, 2, 3, 7, 6, 22] 42
```

## Reproduction

From the repository root, set `MATHLIB_PROJECT` to the
[pinned Lake project](README.md#reproduction) with Lean v4.35.0 and
Mathlib commit `56a005855ea17e0b0958f73ec801ae140b0a1679`.
These commands build the local imports in order and replay the six new
modules.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum EdgeRelabel.lean SupportGraphs.lean InversionClasses.lean TwoProducts.lean GraphFibers.lean AllOrbitCounts.lean all_orbits.rs PermutationCounts.lean OrbitHistogram.lean DiagonalAction.lean
rustc -O --edition 2021 -D warnings all_orbits.rs -o "$build/all-orbits"
"$build/all-orbits"
cd "$MATHLIB_PROJECT"
export LEAN_PATH="$build"
for module in LocalDimension Sharpness DualModel Sparse Layers Higher MiddleRank Spectrum \
    PairCounts SingularCounts TriangleCounts RankCounts Couplings WeightCounts LocalTotals DimensionCounts \
    SquareOperator ThirdRoots PlaneCounts JointRanks ProductSwap SupportSwap SupportCounts \
    DiagonalAction DiagonalInvariants FullOrbits PairFibers OrbitSizes OrbitHistogram \
    VariablePerms LabelStabilizers CombinedClasses PermutationCounts \
    EdgeRelabel SupportGraphs InversionClasses TwoProducts GraphFibers AllOrbitCounts
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v EdgeRelabel SupportGraphs InversionClasses TwoProducts GraphFibers AllOrbitCounts
```

<details>
<summary>SHA-256 and Lean axiom output</summary>

```text
850bba2f4d9b23201a7ec355894c3d16e7dbaa8a39b2c59c746856fb4f867ffc  EdgeRelabel.lean
c2c10715d65877de44a9cd2df4cc15031caf580205ecde7a3b1e44344743cb16  SupportGraphs.lean
983a692c304a7de70fa6d6bb710c4c8bae6ea4d8b523f94bd5c32fc59086c74b  InversionClasses.lean
50928a556bd0bbd1b52a2afe074bcc4d7856f7875c47c99dffc2674109c6344f  TwoProducts.lean
31d1970e8fa352fa311c77735e77c8463db1c397d89ba85c9d8e414009abce96  GraphFibers.lean
8c1666b778d8863c309c69341377d099c6c8235cb5087145803aa3d40cf41a94  AllOrbitCounts.lean
83a50562191ed30d5f6f0f6a9bfd2658bbecc866cd1804044e59f6e5d63364a8  all_orbits.rs
53e32bcc11721feaccb91c0f9e85ba7fbb0c684f96da32c48874e536031b56d6  PermutationCounts.lean
f02e3c0e4e7a8857477c19712aeee8857085cf8ce8e06341b54a847b95279896  OrbitHistogram.lean
11e440f5f586d411f08d707bd9828c6d34df853a5b7adae6b5c884105227316e  DiagonalAction.lean
```

```text
'ChebyshevLocal.edgeAt_perm' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.edgeIndex_mul' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.permSix_mul' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.permSix_one' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.opp_perm' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.opp_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.related_perm' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.joint_equivalence' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.joint_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.perm_class' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.related_class' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.distinct_perm' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.perm_of_distinct' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.normalize_graph' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.shape_canonical' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.shape_graph' depends on axioms: [propext]
'ChebyshevLocal.shape_weight' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.bits_set' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.bits_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.mask_value' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.bits_perm' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.canonical_vector' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.vector_shape_perm' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.class_shape_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.weight_mk' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.inverse_equiv' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.invClass_eq' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.square_unit_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.inverse_weight' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.inverse_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.double_opps' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.double_necessary' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.double_invert' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.double_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.double_bits' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.double_normal' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.double_criterion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fiber_rep' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.shape_of_bits' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.small_exponent' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.small_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.double_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.full_bits' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.full_bijective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.graph_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.graph_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.all_census' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.all_histogram' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.twice_inverse' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.all_total' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>
