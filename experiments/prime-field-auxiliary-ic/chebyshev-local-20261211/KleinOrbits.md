# Klein four-group orbits and three-way splitting

Let $K$ have finite order $Q$. Write $t=Q-1$ and $g=\gcd(3,t)$.
A six-vector assigns one coefficient to each edge of four labelled
vertices. Its weight is the number of nonzero coefficients. Allow
a vertex permutation followed by multiplication of each edge $ij$
by $u v_i v_j$, where all five scales are nonzero.

Restrict the vertex permutation to the Klein four-group $V$ fixing
each perfect matching as a set. The resulting classes refine the
[even classes](EvenOrbits.md). Each even class contains **one or three**
Klein classes. In the triple case the vertex cycle $(1\,2\,3)$ rotates
the three classes. [pcc:unverified]

| Weight | Klein classes | Even classes staying intact | Even classes splitting into triples |
| ---: | ---: | ---: | ---: |
| 0 | $1$ | $1$ | $0$ |
| 1 | $3$ | $0$ | $1$ |
| 2 | $6$ | $0$ | $2$ |
| 3 | $8$ | $2$ | $2$ |
| 4 | $3+3t$ | $0$ | $1+t$ |
| 5 | $3t$ | $0$ | $t$ |
| 6 | $t^2$ | $g$ | $(t^2-g)/3$ |

All other weights contribute zero. The last two columns count even
classes. Each entry in the last column contributes three times its
value to the first count. [pcc:unverified]

## Counting Klein classes

[KleinGroup.lean](KleinGroup.lean) defines `keepsPairs` using the induced
action on pairs of opposite edges. Its subgroup consists of the identity
and $(01)(23),(02)(13),(03)(12)$. The proof checks the vertex
permutation table in Lean and shows containment in the alternating
group. In particular, fixing a matching allows exchanging its two edges.
[pcc:unverified]

[KleinBurnside.lean](KleinBurnside.lean) first quotients by all scales,
then by $V$. The theorem `klein_vector_iff` identifies this quotient
with the original tuple action. The map from permutations to images
of a fixed diagonal class has fibers of size equal to the stabilizer
order at each image. These sizes sum to four in each orbit. Interchanging
the sums over permutations and fixed classes gives `klein_burnside`
for any additive weight on the quotient. For the original tuples
`klein_vector_burnside` gives the factor $4t^5$. [pcc:unverified]

[KleinPolynomial.lean](KleinPolynomial.lean) uses weight $X^j$ on
support size $j$. If $D$ and $B$ denote the identity and double
transposition rows of the [fixed-class table](FivePolynomials.md),
the polynomial $P_V$ obeys
$$
4P_V=D+3B,\qquad
P_V=1+3X+6X^2+8X^3+(3+3t)X^4+3tX^5+t^2X^6.
$$
The proof cancels in the natural coefficient polynomial ring, so it
also applies in characteristics two and three. [pcc:unverified]

## Why triples occur

[KleinRotation.lean](KleinRotation.lean) shows that $r=(1\,2\,3)$
normalizes $V$ and every even permutation lies in $V,rV$ or $r^2V$.
Thus $r$ acts on the Klein quotient by a well-defined map $R$ with
$R^3=1$. The theorem `klein_fiber_iff` identifies the entire fiber
above the even image of $a$ with $\{a,Ra,R^2a\}$. If $Ra\ne a$,
applying $R$ to any proposed equality involving $R^2a$ gives a
contradiction. Therefore the three classes are distinct. [pcc:unverified]

[KleinSplitting.lean](KleinSplitting.lean) counts even classes of
weight $j$ with singleton and triple fibers as $U_j$ and $T_j$.
Write $E_j$ for the even class count and $V_j$ for the Klein class
count. Counting the two sides of the forgetful map gives
$$
E_j=U_j+T_j,\qquad V_j=U_j+3T_j.
$$
At full support $3E_6=t^2+2g$ and $V_6=t^2$. This forces $U_6=g$
and $3T_6=t^2-g$. The theorem `klein_split_histogram` gives both
columns for every natural weight. [pcc:unverified]

## Independent checks

[klein_orbits.rs](klein_orbits.rs) builds the two partitions by
generator traversal with individual scales. For $V$ it uses two
double transpositions, and for the alternating group it uses
$(012),(013)$. A separate enumeration filters all permutations by
their action on opposite edges or their inversion parity. For each
representative it applies all allowed permutations and all five scales,
checking both containment and coverage of the generator partition.
Every vector is tested for support weight and compatibility with the
forgetful map and rotation. The program compares each fiber with
the complete cycle, counts cube roots of unity directly and checks
each row of the table. [pcc:unverified]

Rust 1.78.0 and 1.100.1 agreed on 669,604 vectors and 42,720,528
representative–tuple pairs. The extension fields use $i^2=i+1$ over
the binary field and $i^2=-1$ over the ternary field. [pcc:unverified]

```text
Q vectors klein even singles triples rep_tuple_pairs
2 64 28 12 4 8 256
3 729 37 15 4 11 10496
4 4096 48 20 6 14 104976
5 15625 61 23 4 19 532480
7 117649 93 35 6 29 6158592
9 531441 133 47 4 43 35913728
```

## Reproduction

Use Lean 4.35.0 and Mathlib `56a005855ea17e0b0958f73ec801ae140b0a1679`.
Set `MATHLIB_PROJECT` to the absolute path of the
[pinned Lake project](README.md#reproduction) and run from the repository
root. The commands rebuild dependencies. Local replay used cached
imports and a fresh output directory for the five new modules. [pcc:unverified]

```sh
set -eu
study="$PWD/experiments/prime-field-auxiliary-ic/chebyshev-local-20261211"
build=$(mktemp -d)
cd "$study"
sha256sum KleinGroup.lean KleinBurnside.lean KleinPolynomial.lean KleinRotation.lean KleinSplitting.lean klein_orbits.rs EvenExtremeCounts.lean EvenPolynomial.lean FivePolynomials.lean
rustc -O --edition 2021 -D warnings klein_orbits.rs -o "$build/klein_orbits"
"$build/klein_orbits"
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
    EvenVectorSizes ParityStabilizers EvenSizeLaw \
    EvenSharp EvenKernel EvenExtremeCounts \
    KleinGroup KleinBurnside KleinPolynomial KleinRotation KleinSplitting
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v KleinGroup KleinBurnside KleinPolynomial KleinRotation KleinSplitting
```

<details>
<summary>SHA-256 checksums, theorem audits and kernel replay</summary>

```text
d0862f7c85c19d88ec91eae2164c6f9e93d5353e880dd16519722284ddec3f7c  KleinGroup.lean
e3b0f445228355dba68c6bbc649891ec374ab6fe6ef7ec9a3e9767c2856a36ed  KleinBurnside.lean
f7d26c6c676a8434e104e00b8ffb8fe9779e5a8d4cbec8b0913d71debbffe322  KleinPolynomial.lean
10c4d060dcb61cb91aa92b1eb8c2a2d5d21b3eab240ea3d442fbf69c62f434e5  KleinRotation.lean
4227b93ff2df64707205e1591538f81c66348999ae1584a1c5344dd3c5b91e6e  KleinSplitting.lean
9b0593704ce5c2c3fb08fec8b4bde806c427492855c6d7b5af3cc4ab1f95d275  klein_orbits.rs
553ebf0170fb2d6c8844c14a03ea7eb18ea8426585ca038cf50a971586dc2ced  EvenExtremeCounts.lean
bbae8fc04f6b73b605013ad278a08806d676c60366b71a68a3e8c020a0917bb6  EvenPolynomial.lean
9a9fa197292a5f46807d94be57afeaf4bec71630dd677a7215f5a85072961ced  FivePolynomials.lean

'ChebyshevLocal.keeps_rows' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.keeps_cases' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.keeps_mul' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_mem' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_even' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_rows' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_card' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_equivalence' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_eq' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_vector_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_invariant' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_weight_mk' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_image_fiber' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_mass' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_swap' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_burnside' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_vector_burnside' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_row_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_fixed_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_polynomial' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_coefficient' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_expansion' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_histogram' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.turn_even' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.turn_cube' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.turn_normalizes' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.turn_cosets' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.forget_klein_surjective' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.forget_klein_weight' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_coset_move' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.rotate_klein_cube' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.rotate_klein_forget' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_fiber_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.rotate_distinct' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_multiplicity' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_one_or_three' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_partition' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_even_partition' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_weighted_partition' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_entries_solve' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.klein_split_histogram' depends on axioms: [propext, Classical.choice, Quot.sound]
replaying KleinSplitting
replaying KleinRotation
replaying KleinPolynomial
replaying KleinBurnside
replaying KleinGroup
```

</details>
