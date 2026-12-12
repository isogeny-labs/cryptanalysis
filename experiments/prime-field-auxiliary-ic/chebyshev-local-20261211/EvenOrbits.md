# Orbits under rescaling and even permutations

Let $K$ be a finite field of order $Q$. Put $t=Q-1$ and $d=\gcd(3,t)$.
Label the edges of the complete graph on four vertices by a vector
$q\in K^6$. For a vertex permutation $s$ and five nonzero scales
$g=(u,v_0,v_1,v_2,v_3)$, write

$$
(T_{s,g}q)_{ij}=u v_i v_j q_{s(i)s(j)}.
$$

Allow only even $s$. The number of orbits with exactly $j$ nonzero
entries is the coefficient of $X^j$ in [pcc:unverified]

$$
A(X)=1+X+2X^2+4X^3+(1+t)X^4+tX^5+\frac{t^2+2d}{3}X^6.
$$

For example, over the field of order four the counts in degrees zero
through six are $1,1,2,4,4,3,5$. Summing gives 20 orbits.
The sign used here is the sign of a permutation with values in
the units of the integers. It still distinguishes the two parities
in characteristic two. [pcc:unverified]

## The quotient

Write $D$ for the [diagonal classes](DiagonalOrbits.md) obtained by
using only the identity permutation. Every vertex relabelling permutes
$D$ because it also permutes the vertex scales. Denote the image of
$x\in D$ under $s$ by $x\cdot s$. Reading each edge at its new indices
gives $(x\cdot s)\cdot u=x\cdot(su)$.

On $D$, identify $x$ with $x\cdot s$ for $s\in A_4$, the kernel of
the sign. The identity, inverse and product laws give an equivalence
relation. Write $[x]_+$ for its class. For vectors $q,r$, equality
of their images in this quotient is equivalent to an even $s$ taking
the diagonal class of $q$ to that of $r$. By the definition of diagonal
equivalence, this is exactly the existence of an even $s$ and scales $g$
with $T_{s,g}q=r$. The number of nonzero edges is well defined on
the quotient.

## Weighted Burnside formula

For any function $f$ on $D/A_4$ with values in an additive commutative
monoid, the following equality uses repeated addition. [pcc:unverified]

$$
\sum_{s\in A_4}\ \sum_{x\in D:\,x\cdot s=x} f([x]_+)
=12 \sum_{a\in D/A_4} f(a).
$$

To see this, fix a class $a$ and a representative $x$. Partition the
12 even permutations by the image $y=x\cdot s$. If $x\cdot u=y$,
left multiplication by $u$ maps the stabilizer of $y$ bijectively to
the permutations sending $x$ to $y$. Thus the stabilizer sizes of the
distinct $y$ in $a$ sum to 12. Grouping the left side by $a$ gives
the formula. The [five-scale identity](PermutationBurnside.md) also
gives the vector version. With $\pi(q)$ denoting the even orbit of
$q$, we obtain [pcc:unverified]

$$
\sum_{s\in A_4}\sum_g\sum_{q:\,T_{s,g}q=q} f(\pi(q))
=12t^5\sum_{a\in D/A_4} f(a).
$$

## Extracting the polynomial

Take the weight $X^j$ for an orbit of support size $j$. The even
permutations comprise the identity, three double transpositions and
eight three-cycles. Their [closed rows](FivePolynomials.md) give
the following sum. [pcc:unverified]

$$
\begin{aligned}
R_0+3R_2+8R_3
&=12(1+X+2X^2+4X^3+(1+t)X^4+tX^5)\\
&\quad+4(t^2+2d)X^6.
\end{aligned}
$$

If $3$ divides $t$, then $d=3$ and $t^2+2d$ is divisible by three.
Otherwise $t^2\equiv1\pmod3$ and $d=1$, giving the same divisibility.
The expression is therefore $12A(X)$ in $\mathbb N[X]$. Cancelling
the nonzero constant 12 in this polynomial semiring proves the
displayed distribution, including in characteristics two and three.
[pcc:unverified]

## Lean proof map

- [EvenClasses.lean](EvenClasses.lean) defines the sign kernel and
  proves `even_equivalence`, `even_eq`, `even_vector_iff` and
  `even_weight_mk` over any field. The finite permutation calculations
  `even_rep`, `even_row_iff`, `even_rows` and `even_card` identify the
  three rows and their multiplicities.
- [EvenBurnside.lean](EvenBurnside.lean) gives the stabilizer bijection
  `even_image_fiber`. For finite fields, `even_mass` and `even_swap`
  yield `even_burnside` and `even_vector_burnside` for arbitrary weights.
- [EvenPolynomial.lean](EvenPolynomial.lean) checks `triple_evenFull`
  and `even_row_sum` for every natural $t$. For finite fields,
  `even_fixed_sum` and `even_polynomial` identify the orbit polynomial.
  `even_coefficient`, `even_expansion` and `even_histogram` give the
  counts at every degree, including zero above degree six. [pcc:unverified]

## Independent checks

[even_orbits.rs](even_orbits.rs) checks that the permutations generated
by $(012)$ and $(013)$ coincide with the even permutations selected by
inversion parity. It builds orbits by applying the two generators and
changing one scale at a time. A second traversal uses only the scales.
The program applies all even permutations to each resulting diagonal
class, uses the least image label as the orbit representative, and
compares the two partitions on every vector. It checks the sum of
stabilizer sizes separately for each orbit and the polynomial at each
degree. The extension fields use $i^2=i+1$ over the field of order two
and $i^2=-1$ over the field of order three.

Rust 1.78.0 and 1.100.1 returned identical output. The partitions agreed
on all 669,604 vectors across the six fields. The final two arrays are
the orbit histogram and the sum of fixed-class counts in degrees zero
through six. These are algebraic counts only. No cryptographic
performance claim is made. [pcc:unverified]

```text
Q vectors diagonal_classes even_orbits histogram summed_fixed_classes
2 64 64 12 [1, 1, 2, 4, 2, 1, 1] [12, 12, 24, 48, 24, 12, 12]
3 729 76 15 [1, 1, 2, 4, 3, 2, 2] [12, 12, 24, 48, 36, 24, 24]
4 4096 90 20 [1, 1, 2, 4, 4, 3, 5] [12, 12, 24, 48, 48, 36, 60]
5 15625 106 23 [1, 1, 2, 4, 5, 4, 6] [12, 12, 24, 48, 60, 48, 72]
7 117649 144 35 [1, 1, 2, 4, 7, 6, 14] [12, 12, 24, 48, 84, 72, 168]
9 531441 190 47 [1, 1, 2, 4, 9, 8, 22] [12, 12, 24, 48, 108, 96, 264]
```

## Reproduction

Use Lean 4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
From the repository root set `MATHLIB_PROJECT` to the absolute path of
the [pinned Lake project](README.md#reproduction). These commands
rebuild the imports. Local replay used cached imports and a fresh
output directory for the three new modules.

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum EvenClasses.lean EvenBurnside.lean EvenPolynomial.lean even_orbits.rs FivePolynomials.lean DiagonalPermutations.lean ScaleFibers.lean
rustc -O --edition 2021 -D warnings even_orbits.rs -o "$build/even_orbits"
"$build/even_orbits"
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
    EvenClasses EvenBurnside EvenPolynomial
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v EvenClasses EvenBurnside EvenPolynomial
```

<details>
<summary>SHA-256, theorem audits and kernel replay</summary>

```text
cb4823597f9c477196f82ddbf10d8c4e4f0ef69696832e5be0c919ca36328c53  EvenClasses.lean
ecd0d5c14788fadfd7a183466ec0cc9b9d00dffa120d48bc74adf32dcdeb43da  EvenBurnside.lean
bbae8fc04f6b73b605013ad278a08806d676c60366b71a68a3e8c020a0917bb6  EvenPolynomial.lean
0004d75e207428ad592ab3e0b10445a2ceeeeffdab9f6c562cbe27267da504f9  even_orbits.rs
9a9fa197292a5f46807d94be57afeaf4bec71630dd677a7215f5a85072961ced  FivePolynomials.lean
25237c65fcbc8bb88e7d40e5c9b20983e6a6961dfc685602967e83a12dfc4a80  DiagonalPermutations.lean
e706769d045998f5bfa45edc53180344724de4ae4fdd281bed26a461f8bb5ae2  ScaleFibers.lean

'ChebyshevLocal.even_mem' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_equivalence' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_vector_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_invariant' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_weight_mk' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_rep' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_row_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_rows' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_image_fiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_mass' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_swap' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_burnside' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_vector_burnside' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.triple_evenFull' depends on axioms: [propext, Quot.sound]
'ChebyshevLocal.even_row_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_fixed_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_polynomial' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_coefficient' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_expansion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.even_histogram' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying EvenPolynomial
replaying EvenBurnside
replaying EvenClasses
```

</details>
