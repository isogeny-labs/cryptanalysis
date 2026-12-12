# Diagonal torus orbits on every support

[Pair counts](PairFibers.lean) · [Orbit and stabilizer sizes](OrbitSizes.lean) · [Histogram](OrbitHistogram.lean) · [Independent check](orbit_census.rs)

Let $K$ be a field of finite order $Q$, including even order, and write
$t=Q-1$. The [diagonal action](DiagonalOrbits.md) has five nonzero scales.
It sends $q_{ij}$ to $u v_i v_j q_{ij}$ on the six coefficients in order
$01,02,03,12,13,23$. Fix the **exact** set $S$ of nonzero positions. Put
$n=|S|$ and let $m$ count the opposite pairs contained in $S$, among
$(01,23),(02,13),(03,12)$. Set $e=\max(m-1,0)$.

| Quantity | Value |
| --- | ---: |
| Vectors with support $S$ | $t^n$ |
| Orbits on $S$ | $t^e$ |
| Size of each orbit on $S$ | $t^{n-e}$ |
| Size of each stabilizer in the five scales | $t^{5-(n-e)}$ |

These formulas apply to all 64 supports. The total number of orbits is
$54+9t+t^2$. [pcc:unverified]

For the empty support, the zero vector has orbit size one and every scale
tuple fixes it. For full support, $n=6$ and $m=3$, giving $t^2$ orbits of
size $t^4$ with stabilizer size $t$. Over the field of order two all
orbits are singletons, one per support.

## Counting the orbit of a vector

By the [orbit criterion](DiagonalAction.lean), the target must have the same
zero positions, and its three opposite products must be obtained from the
source products by one common factor $a\in K^\times$.

First fix $a$. An empty pair has one target. A pair with one active position
has $t$ possible targets because the sole nonzero entry is free. A complete
pair also has $t$ targets because after choosing one nonzero entry the product
determines the other. There are $n-m$ pairs with at least one entry present.
Their independent choices give $t^{n-m}$ targets for this factor.

* If $m=0$, every product is zero and every factor gives the same targets.
  Taking $a=1$ already gives the entire orbit.
* If $m>0$, a complete pair determines $a$ uniquely from the source and
  target products. The $t$ sets are disjoint, so the orbit has $t^{n-m+1}$
  elements.

Both cases give $t^{n-e}$. The $t^n$ vectors on the support partition into
orbits of this size. This yields $t^e$ orbits.

For any image $r=gq$, left multiplication by $g$ bijects the stabilizer
of $q$ with the set of scale tuples carrying $q$ to $r$. The action has
$t^5$ scale tuples. Dividing by the orbit size gives $t^{5-(n-e)}$. The
parentheses matter for natural-number subtraction when $n=6$.

## Grouping by support size

| Nonzero entries | Supports | Reason | Orbits |
| ---: | ---: | --- | ---: |
| 0 | 1 | At most one complete pair | $1$ |
| 1 | 6 | At most one complete pair | $6$ |
| 2 | 15 | At most one complete pair | $15$ |
| 3 | 20 | At most one complete pair | $20$ |
| 4 | 15 | Three supports contain two complete pairs, the other twelve contain one | $12+3t$ |
| 5 | 6 | Each has two complete pairs | $6t$ |
| 6 | 1 | All three pairs are complete | $t^2$ |

## What Lean counts

The quotient `Classes K` uses the equivalence relation defined by
existence of an actual scale tuple. Its support function is well defined
because the action preserves every zero position. The theorem
`class_census` sums an arbitrary natural-valued function of support size
over this quotient. Indicators yield the seven entries above, and the
constant one yields the total.

| File | Checked steps in `ChebyshevLocal` |
| --- | --- |
| [PairFibers](PairFibers.lean) | `pair_budget` counts occupied pairs. `fiber_count` and `exact_count` count the targets for a fixed multiplier. `common_unique`, `no_products` and `orbit_choices` handle the two cases. |
| [OrbitSizes](OrbitSizes.lean) | `orbit_size`, `stabilizer_fiber`, `orbit_stabilizer`, `orbit_bound` and `stabilizer_size` give the two sizes and the exponent bound. `supportParam` and `vectors_on` parametrize the supported vectors. `support_fiber`, `card_fibers` and `counts_on` count the quotient classes on a support. |
| [OrbitHistogram](OrbitHistogram.lean) | `maskEquiv`, `bitSet_mem`, `mask_data` and `mask_census` sum over six Boolean positions. `class_census`, `size_histogram` and `count_all_orbits` transfer the result to the quotient. |

## Direct enumeration and fixed points

For each first unseen vector, Rust applies every one of the $t^5$ scale tuples
and counts distinct images. The stabilizer count includes every tuple that
returns the representative, even when different tuples give identical
multipliers. Each new orbit must be disjoint from those already found.
The program checks every orbit size, every representative's stabilizer,
all 64 support totals and the support-size histogram.

A second count sums the number of vectors fixed by each scale tuple.
If $h$ edge multipliers equal one, the other positions must be zero and
there are $Q^h$ fixed vectors. Counting pairs of a vector and a group
element fixing it gives $t^5$ pairs per orbit. Thus the fixed-point sum
must equal $t^5$ times the enumerated orbit count.

For order nine the encoding $a+3b$ represents $a+bi$ with $i^2=-1$ over
the field of order three. Both Rust 1.78.0 and 1.100.1 covered 2,437,069
vectors, 824 orbit representatives and 31,856,704 applications of the
action per run, with zero mismatches. The entries run from zero through
six nonzero coefficients. [pcc:unverified]

```text
F2 orbits=64 histogram=[1, 6, 15, 20, 15, 6, 1] fixed_sum=64 actions=64
F3 orbits=76 histogram=[1, 6, 15, 20, 18, 12, 4] fixed_sum=2432 actions=2432
F5 orbits=106 histogram=[1, 6, 15, 20, 24, 24, 16] fixed_sum=108544 actions=108544
F7 orbits=144 histogram=[1, 6, 15, 20, 30, 36, 36] fixed_sum=1119744 actions=1119744
F9 orbits=190 histogram=[1, 6, 15, 20, 36, 48, 64] fixed_sum=6225920 actions=6225920
F11 orbits=244 histogram=[1, 6, 15, 20, 42, 60, 100] fixed_sum=24400000 actions=24400000
```

This is a finite-field orbit count. It makes no cryptographic performance
claim.

## Reproduction

Use the [pinned Lake project](README.md#reproduction), Lean v4.35.0 and Mathlib
`56a005855ea17e0b0958f73ec801ae140b0a1679`. Set `MATHLIB_PROJECT` to its
absolute path and run from the repository root.

```bash
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum PairFibers.lean OrbitSizes.lean OrbitHistogram.lean orbit_census.rs DiagonalAction.lean PairCounts.lean SupportCounts.lean
rustc -O --edition 2021 -D warnings orbit_census.rs -o "$build/census"
"$build/census"
cd "$MATHLIB_PROJECT"
export LEAN_PATH="$build"
for module in LocalDimension Sharpness DualModel Sparse Layers Higher MiddleRank Spectrum \
    PairCounts SingularCounts TriangleCounts RankCounts Couplings WeightCounts LocalTotals DimensionCounts \
    SquareOperator ThirdRoots PlaneCounts JointRanks ProductSwap SupportSwap SupportCounts \
    DiagonalAction DiagonalInvariants FullOrbits PairFibers OrbitSizes OrbitHistogram
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v PairFibers OrbitSizes OrbitHistogram
```

All three new modules compiled and passed kernel replay against their imports.
Source SHA-256 values follow.

```text
36dcb95e3210c0d53414dbac82dea5d526ce4522da0a734c57bfa0fdc51ba77a  PairFibers.lean
a5f46691565c77ba904350b5b711dfac3cfea2a0157784b29417eb46827b606f  OrbitSizes.lean
f02e3c0e4e7a8857477c19712aeee8857085cf8ce8e06341b54a847b95279896  OrbitHistogram.lean
b909c0933d0583efac23813e4a796142da15a49a64fd3b8ed06875003e975638  orbit_census.rs
11e440f5f586d411f08d707bd9828c6d34df853a5b7adae6b5c884105227316e  DiagonalAction.lean
c9a92808c3b3797faca0438cf0c794034d5b116a36f37e574a79668a36674e72  PairCounts.lean
d19adb66bde52fa7fcab6cb4bb67e66c1fa3a2f3d254ef583c134d065a5c30bf  SupportCounts.lean
```

<details>
<summary>Lean axiom reports for 23 theorems and two equivalences</summary>

```text
'ChebyshevLocal.pair_budget' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.common_unique' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.no_products' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fiber_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.exact_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.orbit_choices' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.supportParam' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.card_fibers' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.orbit_bound' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.stabilizer_fiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.orbit_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.orbit_stabilizer' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.stabilizer_size' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.related_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.support_fiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fill_positions' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.vectors_on' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.counts_on' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.maskEquiv' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.bitSet_mem' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.mask_data' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.mask_census' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.class_census' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.size_histogram' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.count_all_orbits' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>
