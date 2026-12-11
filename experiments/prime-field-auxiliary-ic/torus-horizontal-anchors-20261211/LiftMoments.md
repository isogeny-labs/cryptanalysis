# Canonical lift counts on a curve and its aligned twist

For a finite set $A$ of abscissas, let $h(x)=x^3-3x$ and $q$ be the size of a finite field of characteristic greater than three. Write $L_c(b)$ for the number of $x$ in $A$ such that $c(b+h(x))$ is a square, including zero. The Rust convention counts a lift once by keeping the smaller ordinate. For $c=1$ this describes the original curve. For a nonsquare $d$, its twist has coefficients $(-3d^2,bd^3)$ and the abscissa $dx$ has right-hand side $d^3(b+h(x))$. Thus $c=d^3$ describes the aligned twist. Multiplication by $d$ is injective.

The side-by-side identity $L_1(b)+L_{d^3}(b)=|A|+Z(b)$ counts the $Z(b)$ zero right-hand sides on both curves. In particular a sign choice never doubles the number of columns.

## Exact sums

Let $n=|A|$, $\chi$ be the quadratic character with $\chi(0)=0$, and define

$$
C=\sum_{x,y\in A}[h(x)=h(y)],\qquad D=\sum_{x,y\in A}\chi(h(x)-h(y)).
$$

$C$ includes ordered pairs and the diagonal. It is the sum of squared level sizes. $D$ vanishes by pairing reversed terms when $\chi(-1)=-1$. The following identities sum over **all** shifts for any nonzero $c,e$. Write $s=\chi(c)$ and $t=\chi(e)$.

$$
2\sum_b L_c(b)=n(q+1),
$$

$$
4\sum_b L_c(b)L_e(b)=(q+2)n^2+C+st(qC-n^2)+(s+t)D.
$$

Taking $c=e$ gives $(q+1)(n^2+C)+2sD$ on the right. Taking $c=1,e=d^3$ gives $(q+3)n^2-(q-1)C$. For **smooth shifts**, subtract each left-hand summand at $b=2,-2$ from the corresponding right-hand side, including the factor two or four. Divide the resulting unscaled sums by $q-2$ for the uniform raw moments on smooth shifts. The formulas include $A=\varnothing$.

For the proof, twice the lift indicator is $1+s\chi(b+h(x))+[b=-h(x)]$. Sum this expression for the first moment. For the product, each pair of levels $u,v$ contributes a character correlation $q[u=v]-1$ by the translated-character identity in [ShiftCount.lean](ShiftCount.lean). The two single zero indicators contribute two constant terms and two signed character differences. Their product contributes $[u=v]$. Summing over ordered pairs gives the displayed formulas. The singular shifts follow from $4(-3)^3+27b^2=27(b-2)(b+2)$.

## Proof map and reproduction

[Lean proof](LiftMoments.lean) uses the more general arbitrary level function for the sums. In namespace `LiftMoments`, `hit_formula` and `lifts_card` fix the counting convention. `first` and `joint` give all-shift sums. `smooth_iff`, `smooth_first`, `smooth_second` and `smooth_cross` check the exclusions and corrections. `twist_coordinates` and `paired_width` check alignment and shared zeros. All ten axiom reports list only `propext`, `Classical.choice` and `Quot.sound`.

Use Lean 4.35.0 and Mathlib revision `56a005855ea17e0b0958f73ec801ae140b0a1679`. Set `MATHLIB_PROJECT` to a Lake project with those dependencies. Run from the repository root.

```sh
study="$PWD/experiments/prime-field-auxiliary-ic/torus-horizontal-anchors-20261211"
build=$(mktemp -d)
(
  cd "$MATHLIB_PROJECT"
  lake env lean -R "$study" -o "$build/ShiftCount.olean" "$study/ShiftCount.lean"
  LEAN_PATH="$build" lake env lean -R "$study" "$study/LiftMoments.lean"
)
cargo test --locked --manifest-path crates/prime-field-auxiliary-ic/Cargo.toml --test lift_moments -- --nocapture
```

## Exhaustive F127 checks

The [Rust test](../../../crates/prime-field-auxiliary-ic/tests/lift_moments.rs) enumerates the split traces by subgroup powers and the norm-one traces by direct evaluation of the unnormalized Chebyshev recurrence. For every smooth shift it compares the crate's canonical points with explicit ordinate enumeration. With $d=-1$, odd split orders require the explicit negated set on the twist. Empty input is handled separately because the constructors require at least one coordinate. A nonempty input with no lift must return the specific empty-base error.

All 1,875 family and shift pairs plus 125 empty controls agreed on Rust 1.78.0 and 1.100.1. No counterexamples occurred. The table reports unscaled sums across 125 shifts, with $L=L_1$ and $T=L_{-1}$. The signed bias term vanishes in this field. The Lean proof covers the general case.

| Family | Size | ΣL | ΣT | ΣL² | ΣT² | ΣLT | Empty L | Empty T |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Split 3 | 2 | 124 | 126 | 248 | 252 | 0 | 63 | 62 |
| Split 6 | 4 | 250 | 250 | 748 | 748 | 252 | 31 | 31 |
| Split 9 | 5 | 310 | 318 | 1166 | 1212 | 393 | 31 | 30 |
| Split 18 | 10 | 628 | 628 | 3958 | 3958 | 2361 | 7 | 7 |
| Split 21 | 11 | 682 | 702 | 4622 | 4860 | 2934 | 6 | 6 |
| Split 42 | 22 | 1384 | 1384 | 17182 | 17182 | 13491 | 0 | 0 |
| Split 63 | 32 | 1984 | 2046 | 33728 | 35772 | 30255 | 0 | 0 |
| Split 126 | 64 | 4030 | 4030 | 134908 | 134908 | 125022 | 0 | 0 |
| Norm-one depth 1 | 2 | 125 | 125 | 187 | 187 | 63 | 31 | 31 |
| Norm-one depth 2 | 3 | 188 | 188 | 374 | 374 | 192 | 15 | 15 |
| Norm-one depth 3 | 5 | 314 | 314 | 934 | 934 | 645 | 2 | 2 |
| Norm-one depth 4 | 9 | 566 | 566 | 2798 | 2798 | 2331 | 0 | 0 |
| Norm-one depth 5 | 17 | 1070 | 1070 | 9502 | 9502 | 8823 | 0 | 0 |
| Norm-one depth 6 | 33 | 2078 | 2078 | 34814 | 34814 | 34287 | 0 | 0 |
| Norm-one depth 7 | 65 | 4094 | 4094 | 135102 | 135102 | 133087 | 0 | 0 |
| Empty | 0 | 0 | 0 | 0 | 0 | 0 | 125 | 125 |

The all-shift first sum for split order 9 is 320 on each side. Removing the two singular shifts leaves 310 and 318. The smooth-shift average depends on the alignment even when the all-shift means agree. These counts concern fixture selection before any subgroup-order or timing restrictions. [pcc:unverified]
