import SpectrumCodes

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def realizeRow (b t : ℕ) (r : SizeCode) : ℕ × ℕ × ℕ :=
  let s := r.2.1 * t^r.2.2
  (r.1,s,b*t^5/s)

def kleinSpectrum (t : ℕ) := kleinRows.map (realizeRow 4 t)
def matchingSpectrum (t : ℕ) := (matchingRows (decide (1 < t))).map (realizeRow 8 t)

theorem realization (b t m : ℕ) (S : EdgeSet) :
    realizeRow b t (maskRow S m) =
      (S.card,kleinSizeAt t S * m,b*t^5/(kleinSizeAt t S * m)) := by
  simp only [realizeRow,maskRow,kleinSizeAt,mul_right_comm (kleinWidth S) m]

theorem label_positive {t : ℕ} (ht : 0 < t) (k : ℕ) : 0 < matchingLabelCount t k := by
  unfold matchingLabelCount
  split_ifs
  · decide
  · exact Nat.gcd_pos_of_pos_left _ (by decide)
  · exact ht

theorem label_gap {t : ℕ} (ht : 0 < t) {k : ℕ} (hk : k ≤ 3) :
    matchingLabelCount t k < t^(k-1) ↔
      (k = 2 ∧ Nat.gcd 2 t < t) ∨ (k = 3 ∧ 1 < t) := by
  interval_cases k <;> simp [matchingLabelCount]
  constructor
  · intro h
    by_contra! he
    have h1 : t = 1 := by omega
    simp [h1] at h
  · intro h
    simpa using (Nat.pow_lt_pow_right h (by decide : 1 < 2))

theorem intact_mass_pos {t : ℕ} (ht : 0 < t) (S : EdgeSet) :
    0 < matchingMaskLaw t S ↔ balancedEdges S := by
  unfold matchingMaskLaw
  split
  · rename_i h
    exact iff_of_true (Nat.mul_pos (pow_pos ht _) (label_positive ht _)) h
  · rename_i h
    exact iff_of_false (by omega) h

theorem double_mass_pos {t : ℕ} (ht : 0 < t) (S : EdgeSet) :
    0 < t^S.card - matchingMaskLaw t S ↔
      permitsDouble (decide (Nat.gcd 2 t < t)) (decide (1 < t)) S := by
  rw [Nat.sub_pos_iff_lt,matchingMaskLaw,permitsDouble]
  by_cases h : balancedEdges S
  · obtain ⟨hk,hc⟩ := complete_bounds S
    have he : t^S.card = t^(S.card-(completePairs S-1)) * t^(completePairs S-1) := by
      rw [← pow_add,Nat.sub_add_cancel (by omega)]
    simp only [h,ite_true,not_true_eq_false,false_or,decide_eq_true_eq]
    rw [he,mul_lt_mul_iff_right₀ (pow_pos ht _),label_gap ht hk]
  · simp [h,pow_pos ht]

theorem hit_pos (n s f w r g : ℕ) :
    0 < hit n s f w r g ↔ (w,r,g) = (n,s,f) := by
  simp [hit]
  split <;> simp_all

theorem positive_factors (a b : ℕ) : 0 < a*b ↔ 0 < a ∧ 0 < b := by simp

theorem klein_term_pos {t : ℕ} (ht : 0 < t) (n s f : ℕ) (S : EdgeSet) :
    0 < kleinContribution t n s f S ↔ realizeRow 4 t (maskRow S 1) = (n,s,f) := by
  rw [realization,mul_one]
  simp [kleinContribution,pow_pos ht,hit_pos]

theorem matching_term_pos {t : ℕ} (ht : 0 < t) (n s f : ℕ) (S : EdgeSet) :
    0 < matchingContribution t n s f S ↔
      (n,s,f) ∈ (matchingRowsAt (decide (Nat.gcd 2 t < t)) (decide (1 < t)) S).image
        (realizeRow 8 t) := by
  simp only [matchingContribution,Nat.add_pos_iff_pos_or_pos,positive_factors,
    intact_mass_pos ht,double_mass_pos ht,hit_pos,matchingRowsAt,image_union,mem_union]
  split_ifs <;> simp_all [realization,eq_comm]

#print axioms realization
#print axioms label_positive
#print axioms label_gap
#print axioms intact_mass_pos
#print axioms double_mass_pos
#print axioms hit_pos
#print axioms positive_factors
#print axioms klein_term_pos
#print axioms matching_term_pos

end ChebyshevLocal
