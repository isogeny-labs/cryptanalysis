import ShiftCount

/-! Canonical lift counts. The multiplier is 1 for the curve and d³ for the
twist evaluated at d*x. All counts and sums are exact integers. -/

open Finset

namespace LiftMoments

variable {F : Type*} [Field F] [Fintype F] [DecidableEq F]

noncomputable def hit (c u b : F) : ℤ :=
  if IsSquare (c * (b + u)) then 1 else 0

theorem hit_formula {c : F} (hc : c ≠ 0) (u b : F) :
    2 * hit c u b = 1 + quadraticChar F c * quadraticChar F (b + u) +
      (if b = -u then 1 else 0) := by
  unfold hit
  rw [← map_mul]
  by_cases h : b = -u
  · subst b
    simp [IsSquare.zero]
  have hn := mul_ne_zero hc (show b + u ≠ 0 from fun e => h (eq_neg_of_add_eq_zero_left e))
  simp only [ite_eq_right h, ← quadraticChar_one_iff_isSquare hn]
  rcases quadraticChar_dichotomy hn with he | he <;> rw [he] <;> norm_num

private theorem shift_sum (ho : ringChar F ≠ 2) (u : F) :
    ∑ b : F, quadraticChar F (b + u) = 0 :=
  (Equiv.sum_comp (Equiv.addRight u) (quadraticChar F)).trans (quadraticChar_sum_zero ho)

theorem one_level (ho : ringChar F ≠ 2) {c : F} (hc : c ≠ 0) (u : F) :
    2 * ∑ b : F, hit c u b = (Fintype.card F : ℤ) + 1 := by
  rw [mul_sum]
  simp_rw [hit_formula hc]
  rw [sum_add_distrib, sum_add_distrib, ← mul_sum, shift_sum ho]
  simp

theorem two_levels (ho : ringChar F ≠ 2) {c e : F} (hc : c ≠ 0) (he : e ≠ 0) (u v : F) :
    4 * ∑ b : F, hit c u b * hit e v b =
      (Fintype.card F : ℤ) + 2 + (if u = v then 1 else 0) +
      quadraticChar F c * quadraticChar F e *
        ((Fintype.card F : ℤ) * (if u = v then 1 else 0) - 1) +
      quadraticChar F c * quadraticChar F (u - v) +
      quadraticChar F e * quadraticChar F (v - u) := by
  let χ := quadraticChar F
  have expand (b : F) : 4 * (hit c u b * hit e v b) =
      1 + χ c * χ (b + u) + χ e * χ (b + v) + χ c * χ e * (χ (b + u) * χ (b + v)) +
      (if b = -u then 1 + χ e * χ (b + v) + (if b = -v then 1 else 0) else 0) +
      (if b = -v then 1 + χ c * χ (b + u) else 0) := by
    rw [show 4 * (hit c u b * hit e v b) = (2 * hit c u b) * (2 * hit e v b) by ring,
      hit_formula hc, hit_formula he]
    unfold χ
    split_ifs <;> ring
  rw [mul_sum]
  simp_rw [expand]
  unfold χ
  simp only [sum_add_distrib, sum_ite_eq', mem_univ, ite_true, sum_const, card_univ,
    nsmul_eq_mul, mul_one, ← mul_sum, shift_sum ho, mul_zero,
    HorizontalAnchors.lift_shift_correlation ho, neg_inj]
  rw [show -u + v = v - u by ring, show -v + u = u - v by ring]
  split_ifs <;> ring

variable {X : Type*} (A : Finset X) (h : X → F)

noncomputable def lifts (c b : F) : ℤ := ∑ x ∈ A, hit c (h x) b

noncomputable def collisions : ℤ :=
  ∑ x ∈ A, ∑ y ∈ A, if h x = h y then (1 : ℤ) else 0

noncomputable def bias : ℤ :=
  ∑ x ∈ A, ∑ y ∈ A, quadraticChar F (h x - h y)

theorem lifts_card (c b : F) :
    lifts A h c b = ((A.filter (fun x => IsSquare (c * (b + h x)))).card : ℤ) := by
  simp [lifts, hit]

theorem first (ho : ringChar F ≠ 2) {c : F} (hc : c ≠ 0) :
    2 * ∑ b : F, lifts A h c b = (A.card : ℤ) * (Fintype.card F + 1) := by
  unfold lifts
  rw [sum_comm, mul_sum]
  simp_rw [one_level ho hc]
  simp

theorem joint (ho : ringChar F ≠ 2) {c e : F} (hc : c ≠ 0) (he : e ≠ 0) :
    4 * ∑ b : F, lifts A h c b * lifts A h e b =
      (Fintype.card F + 2 : ℤ) * A.card ^ 2 + collisions A h +
      quadraticChar F c * quadraticChar F e *
        (Fintype.card F * collisions A h - (A.card : ℤ) ^ 2) +
      (quadraticChar F c + quadraticChar F e) * bias A h := by
  have expand (b : F) : lifts A h c b * lifts A h e b =
      ∑ x ∈ A, ∑ y ∈ A, hit c (h x) b * hit e (h y) b := by
    unfold lifts
    rw [sum_mul]
    simp only [mul_sum]
  simp_rw [expand]
  rw [sum_comm, mul_sum]
  simp_rw [show ∀ x : X, (∑ b : F, ∑ y ∈ A, hit c (h x) b * hit e (h y) b) =
    ∑ y ∈ A, ∑ b : F, hit c (h x) b * hit e (h y) b from fun _ => sum_comm]
  have reverse : (∑ x ∈ A, ∑ y ∈ A, quadraticChar F (h y - h x)) = bias A h := sum_comm
  have scale (x : X) : 4 * ∑ y ∈ A, ∑ b : F, hit c (h x) b * hit e (h y) b =
      ∑ y ∈ A, 4 * ∑ b : F, hit c (h x) b * hit e (h y) b := mul_sum _ _ _
  simp_rw [scale, two_levels ho hc he]
  simp only [sum_add_distrib, ← mul_sum, sum_sub_distrib, sum_const, nsmul_eq_mul, reverse]
  unfold bias collisions
  ring

/-- Remove exactly the two singular parameters of the a = -3 family. -/
def smooth (F : Type*) [Field F] [Fintype F] [DecidableEq F] : Finset F :=
  (univ.erase 2).erase (-2)

theorem smooth_iff (h₃ : (3 : F) ≠ 0) (b : F) :
    b ∈ smooth F ↔ 4 * (-3 : F) ^ 3 + 27 * b ^ 2 ≠ 0 := by
  have h27 : (27 : F) ≠ 0 := by
    rw [show (27 : F) = 3 ^ 3 by ring]
    exact pow_ne_zero _ h₃
  rw [show 4 * (-3 : F) ^ 3 + 27 * b ^ 2 = 27 * (b - 2) * (b - -2) by ring]
  simp only [smooth, mem_erase, mem_univ, and_true, mul_ne_zero_iff, sub_ne_zero]
  tauto

private theorem remove_singular (ho : ringChar F ≠ 2) (f : F → ℤ) :
    ∑ b ∈ smooth F, f b = ∑ b : F, f b - f 2 - f (-2) := by
  have hn : (-2 : F) ≠ 2 := by
    intro e
    have hz : (2 : F) * 2 = 0 := by linear_combination -e
    exact mul_ne_zero (Ring.two_ne_zero ho) (Ring.two_ne_zero ho) hz
  have hm : (-2 : F) ∈ univ.erase 2 := mem_erase.mpr ⟨hn, mem_univ _⟩
  unfold smooth
  have h₁ := sum_erase_add _ f (mem_univ (2 : F))
  have h₂ := sum_erase_add _ f hm
  linarith

theorem smooth_first (ho : ringChar F ≠ 2) {c : F} (hc : c ≠ 0) :
    2 * ∑ b ∈ smooth F, lifts A h c b =
      (A.card : ℤ) * (Fintype.card F + 1) - 2 * (lifts A h c 2 + lifts A h c (-2)) := by
  rw [remove_singular ho, mul_sub, mul_sub, first A h ho hc]
  ring

theorem smooth_second (ho : ringChar F ≠ 2) {c : F} (hc : c ≠ 0) :
    4 * ∑ b ∈ smooth F, lifts A h c b ^ 2 =
      (Fintype.card F + 1 : ℤ) * ((A.card : ℤ) ^ 2 + collisions A h) +
      2 * quadraticChar F c * bias A h -
      4 * (lifts A h c 2 ^ 2 + lifts A h c (-2) ^ 2) := by
  have hs := joint A h ho hc hc
  rw [← pow_two (quadraticChar F c), quadraticChar_sq_one hc] at hs
  rw [remove_singular ho]
  simp only [pow_two] at hs ⊢
  linear_combination hs

/-- Aligned twists evaluate at d*x. Each abscissa contributes one column
when the scaled right hand side is a square, even at zero. -/
theorem twist_coordinates (A : Finset F) (d b : F) :
    lifts A (fun x => x ^ 3 - 3 * x) (d ^ 3) b =
      ((A.filter (fun x => IsSquare ((d * x) ^ 3 + (-3 * d ^ 2) * (d * x) + b * d ^ 3))).card : ℤ) := by
  rw [lifts_card]
  congr 2
  apply filter_congr
  intro x _
  rw [show d ^ 3 * (b + (x ^ 3 - 3 * x)) =
    (d * x) ^ 3 + (-3 * d ^ 2) * (d * x) + b * d ^ 3 by ring]

/-- A zero right-hand side is counted on both sides. -/
theorem paired_width {d : F} (hd : ¬IsSquare d) (b : F) :
    lifts A h 1 b + lifts A h (d ^ 3) b =
      A.card + ((A.filter (fun x => b + h x = 0)).card : ℤ) := by
  have hn : d ≠ 0 := by rintro rfl; exact hd IsSquare.zero
  have hp (x : X) : hit 1 (h x) b + hit (d ^ 3) (h x) b =
      1 + (if b + h x = 0 then (1 : ℤ) else 0) := by
    have h₁ := hit_formula one_ne_zero (h x) b
    have h₂ := hit_formula (pow_ne_zero 3 hn) (h x) b
    rw [map_one] at h₁
    rw [map_pow, quadraticChar_neg_one_iff_not_isSquare.mpr hd] at h₂
    simp only [← eq_neg_iff_add_eq_zero]
    linarith
  unfold lifts
  rw [← sum_add_distrib]
  simp_rw [hp]
  simp [sum_add_distrib]

theorem smooth_cross (ho : ringChar F ≠ 2) {d : F} (hd : ¬IsSquare d) :
    4 * ∑ b ∈ smooth F, lifts A h 1 b * lifts A h (d ^ 3) b =
      (Fintype.card F + 3 : ℤ) * (A.card : ℤ) ^ 2 -
      (Fintype.card F - 1 : ℤ) * collisions A h -
      4 * (lifts A h 1 2 * lifts A h (d ^ 3) 2 + lifts A h 1 (-2) * lifts A h (d ^ 3) (-2)) := by
  have hn : d ≠ 0 := by rintro rfl; exact hd IsSquare.zero
  have hs := joint A h ho one_ne_zero (pow_ne_zero 3 hn)
  rw [map_one, map_pow, quadraticChar_neg_one_iff_not_isSquare.mpr hd] at hs
  rw [remove_singular ho]
  linear_combination hs

end LiftMoments

#print axioms LiftMoments.hit_formula
#print axioms LiftMoments.lifts_card
#print axioms LiftMoments.first
#print axioms LiftMoments.joint
#print axioms LiftMoments.smooth_iff
#print axioms LiftMoments.smooth_first
#print axioms LiftMoments.smooth_second
#print axioms LiftMoments.twist_coordinates
#print axioms LiftMoments.paired_width
#print axioms LiftMoments.smooth_cross
