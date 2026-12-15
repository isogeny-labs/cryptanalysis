import Lean

/-!
# Formal Algebraic Identities for Stage-3 Prime-Field Split-Graph Relation Solving:
# `L(5O)` Arity-4 Quartic-Quotient Horner, Complete 16-Sign Pigeonhole Reduction,
# and Montgomery Batch-Inverted Shifted `qq-horner-pseudogcd`

Verified in core Lean 4 (`leanprover/lean4:v4.35.0-rc4`) with zero `sorry` and zero custom axioms:

1. `L(5O)` Riemann-Roch arity-4 (`S_5`) monic quartic quotient `Q^(4)_{u,v,w}(T)`:
   - Exact polynomial division `(T + u)^2 (T^3 + a T + b) - ((T - r)(v T + w) - s(r + u))^2 = (T - r) Q^(4)(T)`
     with degree-2 coefficients `(c_3, c_2, c_1, c_0)` in `(u, v, w)`.
   - Curve-membership soundness at every root `x ≠ -u` of `Q^(4)(x) = 0`.
   - Split-graph norm divisibility `h(x)^2 = x^3 + a x + b` under same-sign ordinate matching.
   - Exact 1-step Horner remainder at `d = 3` and analytic linear elimination `h_3 u = h_3 (v^2 - r) + h_2`.
2. Montgomery simultaneous batch inversion and shared-denominator shifted secant construction:
   - Single-inversion 2-element and 3-element prefix-product simultaneous inversion identities.
   - Shared denominator `r - x_k` for paired opposite shifts `R + P_k` and `R - P_k`.
3. Arity-3 (`8`-sign) and Arity-4 (`16`-sign) pigeonhole sign classifications and additive log equivalences.
4. Window-reseeded (`W = 32`) Gray-code trial index decomposition bound.
-/

namespace PrimeM4Ratchet

open Lean.Grind

/-- Exact `L(5O)` arity-4 monic quartic quotient identity over any commutative ring `K`:
    whenever `s^2 = r^3 + a * r + b`, `(t - r)` divides
    `(t + u)^2 * (t^3 + a * t + b) - ((t - r) * (v * t + w) - s * (r + u))^2`
    with monic degree-4 quotient `t^4 + c3*t^3 + c2*t^2 + c1*t + c0` whose coefficients
    have total degree at most `2` in `(u, v, w)`. -/
theorem rr_m4_quartic_quotient_identity {K : Type} [CommRing K]
    (t r s a b u v w : K)
    (hcurve : s ^ 2 = r ^ 3 + a * r + b) :
    (t + u) ^ 2 * (t ^ 3 + a * t + b) - ((t - r) * (v * t + w) - s * (r + u)) ^ 2 =
      (t - r) *
        (t ^ 4 +
         (2 * u + r - v ^ 2) * t ^ 3 +
         (u ^ 2 + 2 * r * u + r ^ 2 + a + r * v ^ 2 - 2 * v * w) * t ^ 2 +
         (r * u ^ 2 + 2 * (r ^ 2 + a) * u + s ^ 2 + 2 * r * v * w - w ^ 2 +
          2 * s * r * v + 2 * s * u * v) * t +
         ((r ^ 2 + a) * u ^ 2 + 2 * s ^ 2 * u + r * s ^ 2 + r * w ^ 2 +
          2 * s * r * w + 2 * s * u * w)) := by
  grind

/-- At any root `x` of `Q^(4)_{u,v,w}(x) = 0` with `x + u ≠ 0` and `(x + u) * y = (x - r)(v*x + w) - s*(r + u)`
    over a field `K`, the recovered point `(x, y)` lies on the elliptic curve `y^2 = x^3 + a*x + b`. -/
theorem rr_m4_root_on_curve {K : Type} [Field K]
    (x y r s a b u v w : K)
    (hcurve : s ^ 2 = r ^ 3 + a * r + b)
    (hxu : x + u ≠ 0)
    (hy : (x + u) * y = (x - r) * (v * x + w) - s * (r + u))
    (hq : x ^ 4 +
          (2 * u + r - v ^ 2) * x ^ 3 +
          (u ^ 2 + 2 * r * u + r ^ 2 + a + r * v ^ 2 - 2 * v * w) * x ^ 2 +
          (r * u ^ 2 + 2 * (r ^ 2 + a) * u + s ^ 2 + 2 * r * v * w - w ^ 2 +
           2 * s * r * v + 2 * s * u * v) * x +
          ((r ^ 2 + a) * u ^ 2 + 2 * s ^ 2 * u + r * s ^ 2 + r * w ^ 2 +
           2 * s * r * w + 2 * s * u * w) = 0) :
    y ^ 2 = x ^ 3 + a * x + b := by
  have hfac := rr_m4_quartic_quotient_identity x r s a b u v w hcurve
  have hscaled : (x + u) ^ 2 * (y ^ 2 - (x ^ 3 + a * x + b)) = 0 := by grind
  grind

/-- Same-sign split-graph norm soundness at arity `m = 4`: if `Q^(4)_{u,v,w}(x) = 0`, `x + u ≠ 0`,
    `eps^2 = 1`, and `(x + u) * eps * hx = (x - r)(v*x + w) - s*(r + u)`, then `hx^2 = x^3 + a*x + b`. -/
theorem rr_m4_same_sign_split_norm {K : Type} [Field K]
    (x hx eps r s a b u v w : K)
    (hcurve : s ^ 2 = r ^ 3 + a * r + b)
    (heps : eps ^ 2 = 1)
    (hxu : x + u ≠ 0)
    (hmatch : (x + u) * (eps * hx) = (x - r) * (v * x + w) - s * (r + u))
    (hq : x ^ 4 +
          (2 * u + r - v ^ 2) * x ^ 3 +
          (u ^ 2 + 2 * r * u + r ^ 2 + a + r * v ^ 2 - 2 * v * w) * x ^ 2 +
          (r * u ^ 2 + 2 * (r ^ 2 + a) * u + s ^ 2 + 2 * r * v * w - w ^ 2 +
           2 * s * r * v + 2 * s * u * v) * x +
          ((r ^ 2 + a) * u ^ 2 + 2 * s ^ 2 * u + r * s ^ 2 + r * w ^ 2 +
           2 * s * r * w + 2 * s * u * w) = 0) :
    hx ^ 2 = x ^ 3 + a * x + b := by
  have hy := rr_m4_root_on_curve x (eps * hx) r s a b u v w hcurve hxu hmatch hq
  grind

/-- Exact 1-step Horner division of `(t + u) * (h3*t^3 + h2*t^2 + h1*t + h0)` modulo
    `t^4 + c3*t^3 + c2*t^2 + c1*t + c0` at graph degree `d = 3`. -/
theorem rr_m4_d3_one_step_horner_identity {K : Type} [CommRing K]
    (t u h3 h2 h1 h0 c3 c2 c1 c0 : K) :
    (t + u) * (h3 * t ^ 3 + h2 * t ^ 2 + h1 * t + h0) =
      h3 * (t ^ 4 + c3 * t ^ 3 + c2 * t ^ 2 + c1 * t + c0) +
      ((h2 + u * h3 - h3 * c3) * t ^ 3 +
       (h1 + u * h2 - h3 * c2) * t ^ 2 +
       (h0 + u * h1 - h3 * c1) * t +
       (u * h0 - h3 * c0)) := by
  grind

/-- At graph degree `d = 3` (`eps ≠ 0`, `h3 ≠ 0`), substituting `c3 = 2*u + r - v^2` into the
    `t^3` Horner remainder `eps*(h2 + u*h3 - h3*c3) = 0` eliminates `u` analytically as a pure
    quadratic in `v` (`h3 * u = h3 * (v^2 - r) + h2`), independent of `w`. -/
theorem rr_m4_d3_analytic_u_elimination {K : Type} [Field K]
    (eps h3 h2 u v r : K)
    (heps : eps ≠ 0)
    (hh3 : h3 ≠ 0) :
    eps * (h2 + u * h3 - h3 * (2 * u + r - v ^ 2)) = 0 ↔
      h3 * u = h3 * (v ^ 2 - r) + h2 := by
  constructor <;> intro h <;> grind

/-- Two-element Montgomery simultaneous batch inversion over any field `K`:
    from one inversion `inv12 * (x1 * x2) = 1`, `inv1 = x2 * inv12` and `inv2 = x1 * inv12`
    satisfy `inv1 * x1 = 1 ∧ inv2 * x2 = 1`. -/
theorem montgomery_batch_inv_two {K : Type} [Field K]
    (x1 x2 inv12 : K)
    (hinv : inv12 * (x1 * x2) = 1) :
    (x2 * inv12) * x1 = 1 ∧ (x1 * inv12) * x2 = 1 := by
  grind

/-- Three-element Montgomery prefix-product batch inversion over any field `K`:
    from one inversion `inv123 * ((x1 * x2) * x3) = 1`, prefix/suffix multiplications recover
    exact inverses of `x1`, `x2`, and `x3` with zero additional inversions. -/
theorem montgomery_batch_inv_three {K : Type} [Field K]
    (x1 x2 x3 inv123 : K)
    (hinv : inv123 * ((x1 * x2) * x3) = 1) :
    let inv3 := (x1 * x2) * inv123
    let inv12 := x3 * inv123
    let inv2 := x1 * inv12
    let inv1 := x2 * inv12
    inv1 * x1 = 1 ∧ inv2 * x2 = 1 ∧ inv3 * x3 = 1 := by
  dsimp
  grind

/-- Shared secant denominator for paired opposite shifts `R + P_k` and `R - P_k`:
    both secant slopes use the single inverse `inv_dx` of `r - xk`. -/
theorem shifted_m2_shared_secant_denom {K : Type} [Field K]
    (r s xk yk inv_dx : K)
    (hinv : inv_dx * (r - xk) = 1) :
    ((s - yk) * inv_dx) * (r - xk) = s - yk ∧
    ((s + yk) * inv_dx) * (r - xk) = s + yk := by
  grind

/-- Exhaustive 8-case arity-3 pigeonhole sign decomposition: every `(s1, s2, s3) ∈ Bool^3` is either
    all-equal (`(+,+,+)` / `(-,-,-)`) or has a unique minority slot leaving two equal signs. -/
theorem pigeonhole_m3_minority_or_same (s1 s2 s3 : Bool) :
    (s1 = s2 ∧ s2 = s3) ∨
    (s2 = s3 ∧ s1 ≠ s2) ∨
    (s1 = s3 ∧ s2 ≠ s1) ∨
    (s1 = s2 ∧ s3 ≠ s1) := by
  cases s1 <;> cases s2 <;> cases s3 <;> decide

/-- Exhaustive 16-case arity-4 sign partition: every `(s1, s2, s3, s4) ∈ Bool^4` either contains
    a 3-element equal-sign subset (10 branches: `(4,0)/(0,4)/(3,1)/(1,3)`, reducible by a 1-point
    shift to same-sign `m = 3`) or is balanced `(2,2)` (6 branches: exactly two `true` and two `false`,
    reducible by a same-sign base-pair shift to 1-branch `m = 2`). -/
theorem pigeonhole_m4_sixteen_partition (s1 s2 s3 s4 : Bool) :
    ((s1 = s2 ∧ s2 = s3) ∨
     (s1 = s2 ∧ s2 = s4) ∨
     (s1 = s3 ∧ s3 = s4) ∨
     (s2 = s3 ∧ s3 = s4)) ∨
    ((if s1 then 1 else 0) + (if s2 then 1 else 0) +
     (if s3 then 1 else 0) + (if s4 then 1 else 0) = 2) := by
  cases s1 <;> cases s2 <;> cases s3 <;> cases s4 <;> decide

/-- Additive discrete-log shift equivalence for 1-point and 2-point arity-4 reductions over any
    commutative ring `R` (modeling `Z / r Z`). -/
theorem m4_shifted_reduction_group_identity {R : Type} [CommRing R]
    (s1 s2 s3 s4 l1 l2 l3 l4 lR : R) :
    (s1 * l1 + s2 * l2 + s3 * l3 + s4 * l4 = lR ↔
      s1 * l1 + s2 * l2 + s3 * l3 = lR - s4 * l4) ∧
    (s1 * l1 + s2 * l2 + s3 * l3 + s4 * l4 = lR ↔
      s1 * l1 + s2 * l2 = lR - (s3 * l3 + s4 * l4)) := by
  constructor <;> constructor <;> intro h <;> grind

/-- Window-reseeded (`W = 32`) Gray-code trial index bound: for any window `w` and intra-window
    step `g < 32`, `32 * w + g < 32 * (w + 1)` and `(32 * w + g) / 32 = w ∧ (32 * w + g) % 32 = g`. -/
theorem window_reseeded_gray_budget_bound (w g : Nat) (hg : g < 32) :
    32 * w + g < 32 * (w + 1) ∧
    (32 * w + g) / 32 = w ∧
    (32 * w + g) % 32 = g := by
  omega

#print axioms rr_m4_quartic_quotient_identity
#print axioms rr_m4_root_on_curve
#print axioms rr_m4_same_sign_split_norm
#print axioms rr_m4_d3_one_step_horner_identity
#print axioms rr_m4_d3_analytic_u_elimination
#print axioms montgomery_batch_inv_two
#print axioms montgomery_batch_inv_three
#print axioms shifted_m2_shared_secant_denom
#print axioms pigeonhole_m3_minority_or_same
#print axioms pigeonhole_m4_sixteen_partition
#print axioms m4_shifted_reduction_group_identity
#print axioms window_reseeded_gray_budget_bound

end PrimeM4Ratchet
