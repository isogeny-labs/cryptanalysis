# Which orbits split under even permutations?

Assign a coefficient $q_{ij}$ to each of the six edges on four labelled
vertices over a field $K$. A diagonal rescaling multiplies it by
$u v_i v_j$ for five nonzero scales $u,v_0,v_1,v_2,v_3$. A **joint orbit**
allows both rescaling and arbitrary vertex permutations. An **even
orbit** allows rescaling and only even permutations.

Each joint orbit consists of one or two even orbits. It stays single
exactly when some odd permutation $s$ and some scales satisfy
[pcc:unverified]

$$
u v_i v_j q_{s(i)s(j)}=q_{ij}\qquad\text{for every edge }ij.
$$

For a split orbit, every odd relabelling exchanges its two even orbits.
These statements hold also in characteristic two. Parity is determined
in the permutation group over the integers.

If $K$ is finite of order $Q$, put $t=Q-1$, $h=\gcd(2,t)$ and
$d=\gcd(3,t)$. The polynomial counting **split joint orbits** by
number of nonzero coordinates is [pcc:unverified]

$$
B(X)=X^3+\frac{t-h}{2}(X^4+X^5)+\frac{t^2+2d-3t}{6}X^6.
$$

For example, over the field of order nine the counts at degrees three
through six are $1,3,3,7$. Thus 14 of 33 joint orbits split, giving
$33+14=47$ even orbits. [pcc:unverified]

## The two possible fibers

Let $D$ be the set of [diagonal classes](DiagonalOrbits.md) and write
$x\cdot s$ for relabelling $x\in D$ by $s$. The natural map
$\pi:D/A_4\to D/S_4$ forgets the parity restriction. It is onto and
preserves the number of nonzero entries.

If $s,u$ have equal sign, then $s^{-1}u$ is even. Hence $x\cdot s$
and $x\cdot u$ determine the same even orbit. Fix the transposition
$\tau=(01)$ and write $F([x]_+)=[x\cdot\tau]_+$, where $[x]_+$ is
the even orbit of $x$. Changing $x$ by an even permutation first
leaves the result unchanged, since the composite permutation is still
odd. Applying $F$ twice returns the original even orbit.

Every permutation is even or odd, so the fiber of $\pi$ through $a$
is exactly $\{a,F(a)\}$. These elements agree precisely when some
even $v$ sends $x\cdot\tau$ back to $x$. In that case $\tau v$ is
an odd stabilizer of $x$. Conversely any odd stabilizer gives
$F([x]_+)=[x]_+$. Fixing the diagonal class of a vector is equivalent
to returning the relabelled vector to itself by rescaling. This proves
the criterion for any representative. [pcc:unverified]

## Counting the split orbits

Use $A(X)$ for the [even orbit polynomial](EvenOrbits.md) and $J(X)$
for the [joint orbit polynomial](WeightedBurnside.md). Each joint
orbit contributes its monomial once to $A$ and a second time exactly
when it splits. Consequently $A(X)=J(X)+B(X)$ in $\mathbb N[X]$.
Comparing the known distributions gives [pcc:unverified]

| Degree | Joint orbits | Even orbits | Split joint orbits |
|---|---:|---:|---:|
| 0 | $1$ | $1$ | $0$ |
| 1 | $1$ | $1$ | $0$ |
| 2 | $2$ | $2$ | $0$ |
| 3 | $3$ | $4$ | $1$ |
| 4 | $1+(t+h)/2$ | $1+t$ | $(t-h)/2$ |
| 5 | $(t+h)/2$ | $t$ | $(t-h)/2$ |
| 6 | $(t^2+3t+2d)/6$ | $(t^2+2d)/3$ | $(t^2+2d-3t)/6$ |

Both divisions are exact. The integer $h$ has the same parity as $t$
and is at most $t$ for $t>0$. Also $t^2+2d$ is divisible by three,
since either $3$ divides $t$ or $t^2\equiv 1\pmod{3}$ and $d=1$.
Adding or subtracting $3t$ preserves divisibility by three and gives
an even numerator because $t^2$ has the parity of $t$. Finally,
$t^2+2d\ge 3t$ follows from $t^2\ge 3t$ for $t\ge3$ and direct
evaluation at one and two. The Lean proof uses addition and
coefficientwise cancellation, so natural-number subtraction cannot
hide an underflow.

## Lean proof map

- [OddRelabelling.lean](OddRelabelling.lean) constructs `forgetEven`
  over any field. The declarations `equal_sign_move`, `odd_action`,
  `odd_involution` and `forget_fiber_iff` characterize every fiber.
  `odd_fixed_iff` and `odd_vector_iff` identify fixed points.
- [OrbitSplitting.lean](OrbitSplitting.lean) gives `parity_count`,
  `parity_cases`, `single_iff`, `split_iff` and `single_vector_iff`.
  `split_exchange` and `split_odd_pair` describe the involution.
  For finite fields `split_partition` groups the even-orbit sum by
  the fibers of `forgetEven`.
- [SplitPolynomial.lean](SplitPolynomial.lean) proves `split_two_exact`,
  `six_full` and `split_full_exact`. For positive $t$, `split_identity`
  proves the polynomial identity. For every finite field,
  `split_enumerator` identifies the explicit polynomial with the sum
  over split joint orbits. `split_coefficient` and `split_histogram`
  give the counts at all degrees, including zero above six. [pcc:unverified]

## Independent finite checks

[orbit_splitting.rs](orbit_splitting.rs) constructs three partitions
of all $Q^6$ vectors in separate traversals. Each uses changes of one
scale at a time. The even traversal adds $(012)$ and $(013)$, and
the joint traversal adds the three adjacent transpositions.
The program groups even classes by their joint image and tests the
fiber sizes. For every vector, it applies all twelve odd permutations,
selected by inversion parity. It checks that each image belongs to
the predicted even class and that an odd image has the same diagonal
label exactly in the single case. The histogram is tallied directly
from the fiber sizes before checking the formulas.

The extension fields use $i^2=i+1$ over the field of order two and
$i^2=-1$ over the field of order three. Rust 1.78.0 and 1.100.1
gave identical output. All checks passed on 669,604 vectors and
8,035,248 odd images per run. The final column lists degrees zero
through six. The results concern finite-field algebra only.
No cryptographic performance claim is made. [pcc:unverified]

```text
Q vectors diagonal even joint split_histogram
2 64 64 12 11 [0, 0, 0, 1, 0, 0, 0]
3 729 76 15 14 [0, 0, 0, 1, 0, 0, 0]
4 4096 90 20 16 [0, 0, 0, 1, 1, 1, 1]
5 15625 106 23 19 [0, 0, 0, 1, 1, 1, 1]
7 117649 144 35 26 [0, 0, 0, 1, 2, 2, 4]
9 531441 190 47 33 [0, 0, 0, 1, 3, 3, 7]
```

## Reproduction

Use Lean 4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
From the repository root set `MATHLIB_PROJECT` to the absolute path
of the [pinned Lake project](README.md#reproduction). These commands
rebuild the imports. The local replay used cached imports and a
fresh output directory for the three new modules.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum OddRelabelling.lean OrbitSplitting.lean SplitPolynomial.lean orbit_splitting.rs EvenPolynomial.lean EvenClasses.lean BurnsidePolynomial.lean
rustc -O --edition 2021 -D warnings orbit_splitting.rs -o "$build/orbit_splitting"
"$build/orbit_splitting"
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
    OddRelabelling OrbitSplitting SplitPolynomial
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v OddRelabelling OrbitSplitting SplitPolynomial
```

<details>
<summary>SHA-256, theorem audits and kernel replay</summary>

```text
68e44a408fcb680982b735dfb29889e2b9ee69f63ef986976b24f3533ff3eeed  OddRelabelling.lean
8f2b6abd54e9810b5019daeb540d9b788b83fc88211af677c58140301c2a4f31  OrbitSplitting.lean
e67bb48bd90b478601af2a24a24de929a43c2330cd3b98aef8c2ca4bd589ce6a  SplitPolynomial.lean
0618bfc2c3cfecb561dc0de935ce4fcee74b59adedc15044ecf78a3d47b321f0  orbit_splitting.rs
bbae8fc04f6b73b605013ad278a08806d676c60366b71a68a3e8c020a0917bb6  EvenPolynomial.lean
cb4823597f9c477196f82ddbf10d8c4e4f0ef69696832e5be0c919ca36328c53  EvenClasses.lean
3327d513e589d5b148c1aeabbef444609afed54c68fcea72029300d8ab5139b7  BurnsidePolynomial.lean

'ChebyshevLocal.forget_move' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.forget_vector' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.forget_surjective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.forget_weight' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.forget_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.equal_sign_move' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.odd_sign' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.odd_action' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.odd_involution' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.odd_forget' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.forget_fiber_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.odd_fixed_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.odd_vector_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.parity_count' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.parity_cases' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.single_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.single_vector_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_exchange' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_odd_pair' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.parity_indicator' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_partition' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_two_exact' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.six_full' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.split_full_exact' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.split_two_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_full_sum' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.split_identity' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_expansion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_enumerator' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_coefficient' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.split_histogram' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying SplitPolynomial
replaying OrbitSplitting
replaying OddRelabelling
```

</details>
