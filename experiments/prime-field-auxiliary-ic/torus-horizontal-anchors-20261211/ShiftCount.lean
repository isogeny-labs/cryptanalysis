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

section Tangents

variable {K : Type*} [Field K]

/-- Over a smooth curve y² = x³ - 3x + b, a horizontal line through
the tangent abscissa x meets the cubic again at a distinct abscissa w.
The equal-height and zero-derivative conditions eliminate b and y. -/
def tangentPair (x w : K) : Prop :=
  x ≠ w ∧ 3 * x ^ 2 - 3 = 0 ∧ w ^ 3 - 3 * w = x ^ 3 - 3 * x

theorem classify_tangent_pair (h₃ : (3 : K) ≠ 0) {x w : K} :
    tangentPair x w ↔ (x = 1 ∧ w = -2) ∨ (x = -1 ∧ w = 2) := by
  constructor
  · rintro ⟨hne, hd, he⟩
    have hs : x ^ 2 = 1 := by
      apply mul_left_cancel₀ h₃
      linear_combination hd
    have hf : (w - x) ^ 2 * (w + 2 * x) = 0 := by
      linear_combination he - 3 * (w - x) * hs
    have hw := (mul_eq_zero.mp hf).resolve_left (pow_ne_zero 2 (sub_ne_zero.mpr hne.symm))
    rcases sq_eq_one_iff.mp hs with hx | hx
    · exact Or.inl ⟨hx, by rw [hx] at hw; linear_combination hw⟩
    · exact Or.inr ⟨hx, by rw [hx] at hw; linear_combination hw⟩
  · rintro (⟨rfl, rfl⟩ | ⟨rfl, rfl⟩)
    · exact ⟨fun h => h₃ (by linear_combination h), by ring, by ring⟩
    · exact ⟨fun h => h₃ (by linear_combination -h), by ring, by ring⟩

private theorem sextic_roots (t : K) :
    (t ^ 3 - 3 * t) ^ 2 = 4 ↔ t = 1 ∨ t = -2 ∨ t = -1 ∨ t = 2 := by
  have hf : (t ^ 3 - 3 * t) ^ 2 - 4 =
      (t - 1) ^ 2 * (t + 2) * (t + 1) ^ 2 * (t - 2) := by ring
  rw [← sub_eq_zero, hf, ← sub_neg_eq_add t (2 : K), ← sub_neg_eq_add t (1 : K)]
  simp only [mul_eq_zero, pow_eq_zero_iff (by decide : 2 ≠ 0), sub_eq_zero]
  tauto

/-- The field must contain a primitive cube root for the split order-six
trace construction in the Rust test. -/
theorem split_sextic_traces (ω : K) (hω : ω ^ 2 + ω + 1 = 0) (t : K) :
    (∃ a b : K, a * b = 1 ∧ a ^ 6 = 1 ∧ t = a + b) ↔ (t ^ 3 - 3 * t) ^ 2 = 4 := by
  constructor
  · rintro ⟨a, b, hab, ha, rfl⟩
    have hb : b ^ 6 = 1 := by
      have hp := congrArg (fun x : K => x ^ 6) hab
      simpa only [mul_pow, ha, one_mul, one_pow] using hp
    have hp : a ^ 3 * b ^ 3 = 1 := by rw [← mul_pow, hab, one_pow]
    have ht : (a + b) ^ 3 - 3 * (a + b) = a ^ 3 + b ^ 3 := by
      linear_combination 3 * (a + b) * hab
    rw [ht]
    linear_combination ha + hb + 2 * hp
  · intro ht
    have hc : ω ^ 3 = 1 := by linear_combination (ω - 1) * hω
    have hs : ω ^ 6 = 1 := by rw [show ω ^ 6 = (ω ^ 3) ^ 2 by ring, hc, one_pow]
    rcases (sextic_roots t).mp ht with rfl | rfl | rfl | rfl
    · exact ⟨-ω, -(ω ^ 2), by linear_combination hc, by linear_combination hs,
        by linear_combination hω⟩
    · exact ⟨-1, -1, by ring, by ring, by ring⟩
    · exact ⟨ω, ω ^ 2, by linear_combination hc, hs, by linear_combination -hω⟩
    · exact ⟨1, 1, by ring, by ring, by ring⟩

/-- Matching both distinct horizontal tangencies fixes the entire support,
independently of the method used to find them. -/
theorem same_horizontal_support (h₃ : (3 : K) ≠ 0) (ω : K) (hω : ω ^ 2 + ω + 1 = 0)
    {x w y z : K} (h₁ : tangentPair x w) (h₂ : tangentPair y z) (hxy : x ≠ y) (t : K) :
    (t = x ∨ t = w ∨ t = y ∨ t = z) ↔
      ∃ a b : K, a * b = 1 ∧ a ^ 6 = 1 ∧ t = a + b := by
  rw [split_sextic_traces ω hω, sextic_roots]
  rcases (classify_tangent_pair h₃).mp h₁ with ⟨rfl, rfl⟩ | ⟨rfl, rfl⟩ <;>
    rcases (classify_tangent_pair h₃).mp h₂ with ⟨rfl, rfl⟩ | ⟨rfl, rfl⟩ <;> tauto

end Tangents

section CubicFibers

variable {K : Type*} [Field K]

/-- Factoring the whole cubic keeps repeated intersections at exceptional
levels. The set of roots is exhaustive because all three factors are linear. -/
theorem cubic_level_factorization (ω : K) (hω : ω ^ 2 + ω + 1 = 0)
    (a b : K) (hab : a * b = 1) (x : K) :
    x ^ 3 - 3 * x - (a ^ 3 + b ^ 3) =
      (x - (a + b)) * (x - (ω * a + ω ^ 2 * b)) * (x - (ω ^ 2 * a + ω * b)) := by
  have hc : ω ^ 3 = 1 := by linear_combination (ω - 1) * hω
  have hp : (ω * a + ω ^ 2 * b) * (ω ^ 2 * a + ω * b) = (a + b) ^ 2 - 3 := by
    linear_combination (a ^ 2 + b ^ 2 + ω * a * b) * hc + a * b * hω - 3 * hab
  have hs : (ω * a + ω ^ 2 * b) + (ω ^ 2 * a + ω * b) = -(a + b) := by
    linear_combination (a + b) * hω
  linear_combination 3 * (a + b) * hab -
    (x - (a + b)) * hp + x * (x - (a + b)) * hs

/-- For orders divisible by three, the trace set is a union of complete
cubic fibers. The levels are traces of cubes in the original subgroup. -/
theorem trace_iff_complete_cubic_fiber (ω : K) (hω : ω ^ 2 + ω + 1 = 0)
    (n : ℕ) (hn : 3 ∣ n) (x : K) :
    (∃ a b : K, a * b = 1 ∧ a ^ n = 1 ∧ x = a + b) ↔
      ∃ a b : K, a * b = 1 ∧ a ^ n = 1 ∧ x ^ 3 - 3 * x = a ^ 3 + b ^ 3 := by
  constructor
  · rintro ⟨a, b, hab, ha, rfl⟩
    exact ⟨a, b, hab, ha, by linear_combination 3 * (a + b) * hab⟩
  · rintro ⟨a, b, hab, ha, hlevel⟩
    have hc : ω ^ 3 = 1 := by linear_combination (ω - 1) * hω
    have hnω : ω ^ n = 1 := by
      obtain ⟨k, hk⟩ := hn
      rw [hk, pow_mul, hc, one_pow]
    have hr := (cubic_level_factorization ω hω a b hab x).symm.trans (sub_eq_zero.mpr hlevel)
    simp only [mul_eq_zero, sub_eq_zero] at hr
    rcases hr with (h | h) | h
    · exact ⟨a, b, hab, ha, h⟩
    · refine ⟨ω * a, ω ^ 2 * b, ?_, ?_, h⟩
      · rw [show ω * a * (ω ^ 2 * b) = ω ^ 3 * (a * b) by ring, hc, hab, one_mul]
      · rw [mul_pow, hnω, ha, one_mul]
    · refine ⟨ω ^ 2 * a, ω * b, ?_, ?_, h⟩
      · rw [show ω ^ 2 * a * (ω * b) = ω ^ 3 * (a * b) by ring, hc, hab, one_mul]
      · rw [mul_pow, ← pow_mul, mul_comm 2 n, pow_mul, hnω, ha, one_pow, one_mul]

end CubicFibers

end HorizontalAnchors

#print axioms HorizontalAnchors.lift_shift_correlation
#print axioms HorizontalAnchors.both_levels_lift
#print axioms HorizontalAnchors.classify_tangent_pair
#print axioms HorizontalAnchors.split_sextic_traces
#print axioms HorizontalAnchors.same_horizontal_support
#print axioms HorizontalAnchors.cubic_level_factorization
#print axioms HorizontalAnchors.trace_iff_complete_cubic_fiber
