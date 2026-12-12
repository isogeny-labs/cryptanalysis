# Distribution of local dimensions

[Lean theorem](DimensionCounts.lean) · [Coefficient model](Couplings.lean) · [Independent checks](dimension_counts.rs)

Let $K$ be a finite field of odd order $Q$ and write $t=Q-1$. Define
$P_0(T)=T$ and $P_{s+1}(T)=2P_s(T)^2-1$. At any fixed point
$x\in K^4$ with $P_s(x_i)=1$ and $x_i^2\ne 1$ for all four coordinates,
choose a polynomial $g$ in the centered variables $Y_i$ by assigning a
coefficient to every nonempty square-free monomial. Repeated coordinates
are allowed. There are $Q^{15}$ choices, including the zero polynomial.

We count each choice once according to the dimension over $K$ of

$$
A_g=K[Y_0,Y_1,Y_2,Y_3]_{(Y_0,Y_1,Y_2,Y_3)}
  /(P_s(x_i+Y_i)-1\ (0\le i<4),\ g).
$$

The distribution is independent of the depth and point under these
hypotheses. All other dimensions have count zero. [pcc:unverified]

| Dimension | Number of choices | At $Q=3$ |
| ---: | --- | ---: |
| 6 | $(4t^3+t^4)Q^{11}$ | 8,503,056 |
| 7 | $6t^3Q^{10}$ | 2,834,352 |
| 8 | $4tQ^{11}+6t^2Q^{10}$ | 2,834,352 |
| 10 | $N_4Q^5$ | 113,724 |
| 11 | $N_3Q^5$ | 34,992 |
| 12 | $N_2Q^5$ | 28,188 |
| 14 | $(Q^4-1)Q$ | 240 |
| 15 | $t$ | 2 |
| 16 | $1$ | 1 |
| **Total** | $Q^{15}$ | **14,348,907** |

Here $N_2=6t+12t^2+7t^3$, $N_3=t^3Q(Q+3)$ and
$N_4=Q^6-1-N_2-N_3$ are the [quadratic rank counts](RankCounts.md).
Dividing the second column by $Q^{15}$ gives probabilities for independent
uniform coefficients. The hypotheses apply, for example, at $s=2$ and
$x=(0,0,0,0)$ over every such field. The recurrence takes zero to $-1$
and then to one. These counts concern multiplicity at a fixed point and
imply no cryptographic performance result.

## Counting argument

Group the coefficients into four linear, six quadratic, four cubic and
one quartic. The [linear classification](Sparse.md) applies when at least
one linear coefficient is nonzero. For exactly $k$ such coefficients there
are $\binom{4}{k}t^k$ linear parts.

* Three or four give dimension 6 with all eleven higher coefficients free.
* Two pick out one particular quadratic coefficient, on the complementary
  pair of variables. Its $t$ nonzero values give dimension 7 and its zero
  value gives dimension 8. Ten other coefficients remain free.
* One gives dimension 8 with all eleven higher coefficients free.

With zero linear part, the [higher classification](Higher.md) gives
dimension $14-r$ for nonzero quadratic part of middle rank $r$. Each
rank occurs with the frequency $N_r$ above and the last five coefficients
are arbitrary. With both linear and quadratic parts zero, a nonzero cubic
gives dimension 14. There are $Q^4-1$ such cubics and $Q$ possible quartics.
If the cubic also vanishes, a nonzero quartic gives dimension 15. Only the
zero polynomial gives dimension 16 in this family.

## What Lean checks

All declarations below are in `ChebyshevLocal`.

| File | Proof steps |
| --- | --- |
| [Couplings](Couplings.lean) | `read_slot`, `coupling_inj` and `square_free_iff` prove that the data parametrize precisely the polynomials supported on the fifteen masks. `coupling_lin`, `coupling_layers` and `mix_index` recover the coefficients used by the local classifications. |
| [WeightCounts](WeightCounts.lean) | `wide_weight` and `weight_order` identify the linear cases. `sum_weight` counts their supports and `sum_entry` isolates a specified quadratic coordinate. |
| [LocalTotals](LocalTotals.lean) | `localDim` is the cardinal rank of the actual localized quotient. `higher_sum` uses the rank distribution, `sparse_total` counts the complementary entry, and `fixed_linear` and `fixed_higher` apply the classification at the chosen point. |
| [DimensionCounts](DimensionCounts.lean) | `residual_sum` counts the cubic and quartic cases. `dimension_sum` sums any natural-valued function of the dimension. Applying indicators gives `dimension_frequencies`. Applying the constant one gives `law_total` using `total_inputs`. `excluded` rules out every other cardinal. |

## Independent matrix checks

At the interior point the [square-zero model](README.md) has basis indexed
by the sixteen subsets of the four variables. Multiplying by $g$ gives a
square matrix, so its nullity equals the dimension of the quotient by $g$.
Both implementations build this matrix directly. Neither uses the linear,
triangle or determinant tests to compute nullities.

* Over $\mathbb F_3$ a ternary counter visits every input. In row $R$ the
  coefficient of mask $M\subseteq R$ goes in column $R\setminus M$.
  A pair of disjoint bit masks represents entries $+1$ and $-1$. The
  elimination normalizes each leading sign and adds the negative pivot.
* Over $\mathbb F_9=\mathbb F_3[i]/(i^2+1)$ the program checks all $2^{15}$
  supports with one coefficient assignment each. Starting with coefficients
  one on the support, rescale the four variables by $i,1+i,2+i,1+2i$
  respectively and multiply the whole polynomial by $1+i$. These invertible
  changes preserve nullity. A separate dense elimination over the extension
  field is compared with the original binary input over $\mathbb F_3$.
  This checks every dimension and does not sample all $9^{15}$ couplings.

Both Rust 1.78.0 and 1.100.1 returned the following counts indexed from
dimension zero through sixteen. The complete prime-field histogram matched
and there were zero extension-field mismatches. [pcc:unverified]

```text
F3 inputs=14348907 histogram=[0, 0, 0, 0, 0, 0, 8503056, 2834352, 2834352, 0, 113724, 34992, 28188, 0, 240, 2, 1]
F9 supports=32768 histogram=[0, 0, 0, 0, 0, 0, 10240, 6144, 14336, 0, 864, 352, 800, 0, 30, 1, 1]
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
sha256sum Couplings.lean WeightCounts.lean LocalTotals.lean DimensionCounts.lean dimension_counts.rs RankCounts.lean Spectrum.lean Sparse.lean Higher.lean
rustc -O --edition 2021 -D warnings dimension_counts.rs -o "$build/dimensions"
"$build/dimensions"
cd "$MATHLIB_PROJECT"
export LEAN_PATH="$build"
for module in LocalDimension Sharpness DualModel Sparse Layers Higher MiddleRank Spectrum \
    PairCounts SingularCounts TriangleCounts RankCounts Couplings WeightCounts LocalTotals DimensionCounts
do
  lake env lean -R "$study" -o "$build/$module.olean" "$study/$module.lean"
done
lake env leanchecker -v Couplings WeightCounts LocalTotals DimensionCounts
```

The four new modules compiled and passed kernel replay against their imports.

```text
23e39a6b55ef7a3e40bc1cc7bade51d58bf3490ccfdb1eeb48a170a4b3b0ed32  Couplings.lean
65e812754bd9c42c8c5ab75950c736111305462049202ab29111159d19f3a173  WeightCounts.lean
1dc8958e9c7e21f6d5b1fe3238b349f6f3c63909228f131c714a98e2f41b138c  LocalTotals.lean
7827204b4dd4624f7039c3630096e9e5b409dbf37cc17ddf18d9200b41e1e337  DimensionCounts.lean
c1817ff3cd9d04df0fa474644be79897dfa681e405f8b1e73b3572398d737f30  dimension_counts.rs
96be18f45913d06671f1058dac4c217c66d8adf971f18453dafe08280d8535ed  RankCounts.lean
19556595fcec33327188d6d8bad71a66e600dd2912cdceaf99cf9a61cc23a112  Spectrum.lean
3570daf77d90161151308d9d2c6432bd84e22cb1e46c52216fd3763c25b62fef  Sparse.lean
8651101ff0022b8fae8b10225d6dbf0bec23d78719812084799e885c4b0dfb62  Higher.lean
```

<details>
<summary>Lean axiom reports for all 24 new theorems</summary>

```text
'ChebyshevLocal.exponent_inj' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.read_slot' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.coupling_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.coupling_layers' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.coupling_lin' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.coupling_inj' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.mix_index' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.square_free_iff' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.wide_weight' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.weight_zero' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.weight_order' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.sum_ne_bit' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.sum_weight' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.sum_entry' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.higher_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.sparse_total' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixed_linear' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.fixed_higher' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.residual_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.total_inputs' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.dimension_sum' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.law_total' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.dimension_frequencies' depends on axioms: [propext, Classical.choice, Quot.sound]
'ChebyshevLocal.excluded' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>
