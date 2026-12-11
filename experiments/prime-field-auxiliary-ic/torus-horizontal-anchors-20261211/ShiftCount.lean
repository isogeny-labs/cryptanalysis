-- Lean v4.35.0, Mathlib 56a005855ea17e0b0958f73ec801ae140b0a1679.
-- Run "lake env lean <path to ShiftCount.lean>" in that Mathlib project.
import Mathlib.NumberTheory.LegendreSymbol.QuadraticChar.Basic
import Mathlib.Tactic

/-!
The Rust test horizontal_lifts_and_twists_cover_every_smooth_shift checks
fixture selection for y² = x³ - 3x + b over F127. The traces ±1 and ±2 give
two copies of each level ±2. A full base requires both b+2 and b-2 to be
nonzero squares, since shifts ±2 give singular curves.

For distinct levels, summing (1 + χ(b + u))(1 + χ(b + v)) gives q - 1 by
the correlation identity. The two zero arguments contribute two in total
because χ(-1) = -1. Every remaining contribution is either four or zero.
This counts shifts before any subgroup-order conditions or timing tests.
-/

open Finset

namespace HorizontalAnchors

variable {F : Type*} [Field F] [Fintype F] [DecidableEq F]

/-- Correlation of two translates of the quadratic character. At the pole
of the fractional linear change of variables the extended map gives one,
whereas the original summand is zero. -/
theorem lift_shift_correlation (ho : ringChar F ≠ 2) (u v : F) :
    ∑ b : F, quadraticChar F (b + u) * quadraticChar F (b + v) =
      (if u = v then (Fintype.card F : ℤ) else 0) - 1 := by
  let f (b : F) := (b + u)⁻¹ * (v - u) + 1
  have h (b : F) : quadraticChar F (b + u) * quadraticChar F (b + v) =
      quadraticChar F (f b) - (if b = -u then (1 : ℤ) else 0) := by
    by_cases hb : b = -u
    · subst b
      simp [f]
    have hu : b + u ≠ 0 := fun hz => hb (eq_neg_of_add_eq_zero_left hz)
    rw [ite_eq_right hb, sub_zero, ← map_mul,
      show (b + u) * (b + v) = (b + u) ^ 2 * f b by
        unfold f
        field_simp
        ring, map_mul, quadraticChar_sq_one' hu, one_mul]
  simp_rw [h]
  rw [sum_sub_distrib]
  by_cases huv : u = v
  · subst v
    simp [f]
  · let e := (((Equiv.addRight u).trans (Equiv.inv F)).trans
      (Equiv.mulRight₀ (v - u) (sub_ne_zero.mpr (Ne.symm huv)))).trans (Equiv.addRight 1)
    have hs : ∑ b : F, quadraticChar F (f b) = 0 :=
      (Equiv.sum_comp e (quadraticChar F)).trans (quadraticChar_sum_zero ho)
    rw [hs]
    simp [huv]

/-- When -1 is a nonsquare, exactly (q-3)/4 shifts make both distinct
levels nonzero squares. For x³-3x on the four sextic traces take u=2,
v=-2. This excludes the two singular shifts automatically. -/
theorem both_levels_lift (ho : ringChar F ≠ 2) (hsign : quadraticChar F (-1) = -1)
    (u v : F) (hne : u ≠ v) :
    4 * ((univ.filter (fun b : F =>
      quadraticChar F (b + u) = 1 ∧ quadraticChar F (b + v) = 1)).card : ℤ)
      = (Fintype.card F : ℤ) - 3 := by
  let χ := quadraticChar F
  have hneg : χ (v - u) = -χ (u - v) := by
    rw [show v - u = (-1 : F) * (u - v) by ring, map_mul, hsign, neg_one_mul]
  have mask (b : F) :
      4 * (if χ (b + u) = 1 ∧ χ (b + v) = 1 then (1 : ℤ) else 0) =
      1 + χ (b + u) + χ (b + v) + χ (b + u) * χ (b + v) -
      (if b = -u then 1 + χ (v - u) else 0) -
      (if b = -v then 1 + χ (u - v) else 0) := by
    by_cases hu : b = -u
    · subst b
      rw [neg_add_cancel, show -u + v = v - u by ring, quadraticChar_zero,
        ite_eq_right (mt neg_inj.mp hne)]
      norm_num
    by_cases hv : b = -v
    · subst b
      rw [neg_add_cancel, show -v + u = u - v by ring, quadraticChar_zero, ite_eq_right hu]
      norm_num
    rw [ite_eq_right hu, ite_eq_right hv]
    have hu' : b + u ≠ 0 := fun h => hu (eq_neg_of_add_eq_zero_left h)
    have hv' : b + v ≠ 0 := fun h => hv (eq_neg_of_add_eq_zero_left h)
    rcases quadraticChar_dichotomy hu' with h₁ | h₁ <;>
      rcases quadraticChar_dichotomy hv' with h₂ | h₂ <;>
      rw [h₁, h₂] <;> norm_num
  have hz (w : F) : ∑ b : F, χ (b + w) = 0 :=
    (Equiv.sum_comp (Equiv.addRight w) χ).trans (quadraticChar_sum_zero ho)
  have hp : ∑ b : F, χ (b + u) * χ (b + v) = -1 := by
    rw [lift_shift_correlation ho, ite_eq_right hne, zero_sub]
  have h := sum_congr (s₁ := univ) rfl (fun b _ => mask b)
  rw [← mul_sum, sum_sub_distrib, sum_sub_distrib, sum_add_distrib, sum_add_distrib,
    sum_add_distrib, hz, hz, hp, hneg] at h
  simp only [sum_ite_eq', mem_univ, ite_true, sum_const, card_univ, nsmul_eq_mul,
    mul_one, ← sum_filter] at h
  change 4 * (↑(univ.filter (fun b : F => χ (b + u) = 1 ∧ χ (b + v) = 1)).card : ℤ) = _
  linarith

end HorizontalAnchors

#print axioms HorizontalAnchors.lift_shift_correlation
#print axioms HorizontalAnchors.both_levels_lift
