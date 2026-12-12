# Middle rank and the square of multiplication

[Distribution theorem](JointRanks.lean) · [Operator identities](SquareOperator.lean) · [Matrix checks](joint_ranks.rs)

Let $K$ be a finite field of odd order $Q$ and let
$D=K[Y_0,Y_1,Y_2,Y_3]/(Y_0^2,Y_1^2,Y_2^2,Y_3^2)$.
Fix arbitrary cubic and quartic coefficients. Set the constant and linear
coefficients to zero and vary the six quadratic coefficients of $g$.
Write $L$ for multiplication by $g$ on $D$ and $M$ for its degree-one to
degree-three block. The conditions $L^2=0$ and $\det M=0$ have **equal
counts**. They can disagree on individual inputs, even in characteristic
three. [pcc:unverified]

Set $t=Q-1$, $z=1+2t$, and let $k$ count the distinct field roots of
$r^2+r+1$. Thus $k=1$ in characteristic three. In other characteristics
$k=2$ if $3\mid Q-1$, and $k=0$ otherwise.

| Rank of $M$ | Count $J_r$ with $L^2=0$ | Count with $L^2\ne0$ | Local dimension for nonzero quadratic |
| ---: | --- | --- | ---: |
| 0 | $1$ | $0$ | depends on higher terms |
| 1 | $0$ | $0$ | impossible |
| 2 | $z^3-4t^3-1$ | $N_2-J_2$ | 12 |
| 3 | $4t^3+kt^4$ | $N_3-J_3$ | 11 |
| 4 | $3zt^3+t^4(Q-2-k)$ | $N_4-J_4$ | 10 |

Here the [unrestricted counts](RankCounts.md) are $N_2=6t+12t^2+7t^3$,
$N_3=t^3Q(Q+3)$ and $N_4=Q^6-1-N_2-N_3$.
The dimension column applies to the localized quotient at each
[admissible interior point](DimensionCounts.md). Varying the four cubic
coefficients and the quartic coefficient multiplies each entry by $Q^5$.
Each of dimensions 10, 11 and 12 thus splits into two cases according to
the nilpotency of multiplication before quotienting by $g$.
This result concerns finite-dimensional local algebra and makes no
cryptographic performance claim.

## Why the two totals agree

Define the opposite products of the quadratic coefficients by
$A=q_{23}q_{01}$, $B=q_{13}q_{02}$ and $C=q_{12}q_{03}$.
Only disjoint pairs can contribute to $g^2$, each in both orders. Therefore

$$
g^2=2(A+B+C)Y_0Y_1Y_2Y_3,\qquad g^3=0.
$$

Evaluating $L^2$ on one proves necessity of $A+B+C=0$. Multiplication by [pcc:unverified]
$g^2$ proves sufficiency. The cube of $L$ vanishes identically.

Each zero product lifts to $z$ ordered pairs and each nonzero product to
$t$. On the plane $A+B+C=0$ the origin contributes $z^3$. Exactly one
zero product leaves a free nonzero product and its negative, giving
$3zt^3$. For three nonzero products choose $B\ne0$ and $r=C/B$ outside
$\{0,-1\}$. Then $A=-B(1+r)$ and the contribution is $t^4(Q-2)$.
Their sum equals the [singular count](RankCounts.md) for the middle map.

## Intersection and ranks

The determinant on the plane, when $B\ne0$, becomes

$$
(A-B-C)^2-4BC=4B^2(r^2+r+1).
$$

If $B=0$ the determinant is $4C^2$. Thus only the origin and $k$
nonzero ratios contribute to the intersection, giving $z^3+kt^4$.
A root of $r^2+r+1$ is neither zero nor $-1$. In characteristic three
this polynomial is $(r-1)^2$. Otherwise the roots are exactly the elements
of order three in $K^\times$. Cauchy's theorem supplies one precisely
when three divides $Q-1$. Given one root $a$, factoring the polynomial
gives the second root $-1-a$. Equality of these roots would imply $3=0$.

At the origin in product space, a triangle of nonzero matrix entries
uses one edge from each opposite pair. Four disjoint triangle supports
give $4t^3$ inputs of rank three. The rest have rank two apart from the
unique zero vector. With three nonzero products every edge is present,
so singularity forces rank three. All other inputs on the plane have
rank four. For example, over the field of order three there are 120
inputs with $L^2=0$ and invertible $M$, and 120 singular inputs with
$L^2\ne0$.

## Lean proof map

All names are in `ChebyshevLocal`. The field assumption $2\ne0$ is used
in the square test and the determinant analysis.

| Source | Checked statements |
| --- | --- |
| [SquareOperator](SquareOperator.lean) | `square_layers`, `square_test`, `cube_zero` and `coupling_powers` work with the actual endomorphism of `Box4`, the iterated dual-number model of $D$. |
| [ThirdRoots](ThirdRoots.lean) | `third_exists`, `root_cases` and `root_bound` prove the field dependence and the bound $k\le Q-2$. |
| [PlaneCounts](PlaneCounts.lean) | `plane_sum` counts lifts, `balanced_total` counts the plane, `balanced_singular` counts the intersection, and `balanced_low` counts its triangle-free part. |
| [JointRanks](JointRanks.lean) | `joint_sum` transfers the operator condition, `joint_partition` uses `rank_partition` and proves equality with the singular tally, `joint_distribution` and `joint_complement` give both columns, and `joint_local` connects ranks two through four to the localized quotient. |

## Independent enumeration

For each field the Rust test enumerates all $Q^6$ quadratic vectors.
It sets the cubic coefficient missing variable $j$ to the field element
encoded by $(j+1)\bmod Q$, and the quartic to the element encoded by $Q-1$.
For order nine the encoding $a+3b$ represents $a+bi$ with $i^2=-1$ over
the field of order three. The program builds the full multiplication
matrix by monomial masks, multiplies matrices to test the square and cube,
and ranks the middle block by elimination. It uses no determinant or
opposite-product test to classify an input.

All 2,437,005 cubes vanished. Both histograms and all root counts matched
on Rust 1.78.0 and 1.100.1. The columns run from rank zero through four.
The second histogram counts nonzero squares. [pcc:unverified]

```text
F3 k=1 square_zero=[1, 0, 92, 48, 120] other=[0, 0, 24, 96, 348]
F5 k=0 square_zero=[1, 0, 472, 256, 2496] other=[0, 0, 192, 2304, 9904]
F7 k=2 square_zero=[1, 0, 1332, 3456, 12312] other=[0, 0, 648, 11664, 88236]
F9 k=1 square_zero=[1, 0, 2864, 6144, 50688] other=[0, 0, 1536, 49152, 421056]
F11 k=0 square_zero=[1, 0, 5260, 4000, 153000] other=[0, 0, 3000, 150000, 1456300]
```

## Reproduction

Use the [pinned project](README.md#reproduction) with Lean v4.35.0 and Mathlib
`56a005855ea17e0b0958f73ec801ae140b0a1679`. Set `MATHLIB_PROJECT` to its
absolute path and run from the repository root.

```bash
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum SquareOperator.lean ThirdRoots.lean PlaneCounts.lean JointRanks.lean joint_ranks.rs RankCounts.lean DimensionCounts.lean Layers.lean
rustc -O --edition 2021 -D warnings joint_ranks.rs -o "$build/joint"
"$build/joint"
cd "$MATHLIB_PROJECT"
export LEAN_PATH="$build"
for module in LocalDimension Sharpness DualModel Sparse Layers Higher MiddleRank Spectrum \
    PairCounts SingularCounts TriangleCounts RankCounts Couplings WeightCounts LocalTotals DimensionCounts \
    SquareOperator ThirdRoots PlaneCounts JointRanks
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v SquareOperator ThirdRoots PlaneCounts JointRanks
```

All four new modules compiled and passed kernel replay against their imports.

```text
700c48671b1cb1b561139aa1913fe995d788a29869b3f14ff383422c88a7194f  SquareOperator.lean
39ad78490382c2b1fc9e4151f4933447336356ea504cc4d7822f67287afcc32a  ThirdRoots.lean
d57bef570f3aef7d3d6bd5fe7103a3c1397e8a0f7dbe9ca1e6ae806aefc84d91  PlaneCounts.lean
de1773841f0881253b4dd8b2e59a8adecdeaca9b15b14ded5d1ad68b8e9aadbf  JointRanks.lean
510f1fd68c2a1aa0f3e517acf246c2afccf489fd4e6b5a6d8d7d924ad10d259e  joint_ranks.rs
96be18f45913d06671f1058dac4c217c66d8adf971f18453dafe08280d8535ed  RankCounts.lean
7827204b4dd4624f7039c3630096e9e5b409dbf37cc17ddf18d9200b41e1e337  DimensionCounts.lean
8a970f64354be63406c6babbbaaf1d8995019661dc02c1c1f12bb465ea9ab1e4  Layers.lean
```

<details>
<summary>Lean axiom reports for all 32 new theorems</summary>

```text
'ChebyshevLocal.square_layers' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.op_apply' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.layers_empty' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.square_test' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.cube_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.coupling_powers' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.cross_pack' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.third_nonzero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.third_cube' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.third_exists' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.root_cases' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.root_bound' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.section_conic' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.scaled_conic' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.plane_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_scale' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.sum_scales' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.lifts_inside' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.scale_total' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.balanced_total' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.scale_singular' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.zero_scale' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.balanced_singular' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.no_line' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.plane_low_point' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.balanced_low' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.joint_complement' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.joint_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.balanced_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.joint_partition' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.joint_distribution' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.joint_local' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>
