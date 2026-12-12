import ExternalWeights

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {D S : Subgroup Kˣ} {U : Subgroup ↥(productTriples K)}
variable (hc : IsConj h.val h.val⁻¹) {g : ℕ} [Fintype K]

open WalkMode

variable (hr : CoordinateRule U D S) (hu : Nat.card U = g * (Nat.card D)^2)
variable {i j : WalkMode}

variable (hq : 5 ≤ Fintype.card K)

variable {a b : TargetBlock h U}

include hq in
theorem zero_weight_negative (hne : a ≠ b) (hw : quotientWeight a b = 0) :
    walkInverse h U a b < 0 := by
  rw [inverse_negative_iff hq hne,hw,mul_zero]
  exact mul_pos (by decide) Nat.card_pos

include hr hu hq in
theorem triple_weight_positive (hne : a ≠ b) (hw : quotientWeight a b = 3 * Nat.card D) :
    0 < walkInverse h U a b := by
  have hle : g * Nat.card D ≤ unitNumber K := by
    rw [inverse_index_factor hr hu]
    exact Nat.le_mul_of_pos_left _ (quotient_index_positive hr hu)
  rw [inverse_positive_iff hq hne,hw,hu,sq,← mul_assoc g,← mul_assoc,← mul_assoc (joinValency K)]
  apply (mul_lt_mul_iff_left₀ (Nat.card_pos (α := ↥D))).mpr
  unfold unitNumber at hle
  unfold joinValency
  omega

include hr hu hq in
theorem single_weight_negative (hne : a ≠ b) (hw : quotientWeight a b = Nat.card D)
    (he : D.index / g = 2) : walkInverse h U a b < 0 := by
  have ht := inverse_index_factor hr hu
  rw [he,unitNumber] at ht
  rw [inverse_negative_iff hq hne,hw,hu,sq,← mul_assoc g,← mul_assoc]
  apply (mul_lt_mul_iff_left₀ (Nat.card_pos (α := ↥D))).mpr
  unfold joinValency
  omega

include hr hu hq in
theorem single_weight_positive (hne : a ≠ b) (hw : quotientWeight a b = Nat.card D)
    (he : 3 ≤ D.index / g) : 0 < walkInverse h U a b := by
  have ht : 3 * (g * Nat.card D) ≤ unitNumber K := by
    rw [inverse_index_factor hr hu]
    exact Nat.mul_le_mul_right _ he
  rw [inverse_positive_iff hq hne,hw,hu,sq,← mul_assoc g,← mul_assoc]
  apply (mul_lt_mul_iff_left₀ (Nat.card_pos (α := ↥D))).mpr
  unfold unitNumber at ht
  unfold joinValency
  omega

include hc hr hu hq in
theorem single_weight_signs (hne : a ≠ b) (hw : quotientWeight a b = Nat.card D) :
    2 ≤ D.index / g ∧ (walkInverse h U a b < 0 ↔ D.index / g = 2) ∧
    (0 < walkInverse h U a b ↔ 3 ≤ D.index / g) := by
  have hp := single_index_bound hc hr hu hne hw
  by_cases he : D.index / g = 2
  · have hn := single_weight_negative hr hu hq hne hw he
    exact ⟨hp,iff_of_true hn he,iff_of_false (not_lt.mpr hn.le) (by omega)⟩
  · have ht : 3 ≤ D.index / g := by omega
    have hn := single_weight_positive hr hu hq hne hw ht
    exact ⟨hp,iff_of_false (not_lt.mpr hn.le) he,iff_of_true hn ht⟩

include hc hr hu hq in
theorem external_inverse_nonzero (hne : a ≠ b) : walkInverse h U a b ≠ 0 := by
  rcases external_weight_cases hc hr hne with hz|hs|ht
  · exact (zero_weight_negative hq hne hz).ne
  · have hp := single_index_bound hc hr hu hne hs
    by_cases he : D.index / g = 2
    · exact (single_weight_negative hr hu hq hne hs he).ne
    · exact (single_weight_positive hr hu hq hne hs (by omega)).ne'
  · exact (triple_weight_positive hr hu hq hne ht).ne'

#print axioms zero_weight_negative
#print axioms triple_weight_positive
#print axioms single_weight_negative
#print axioms single_weight_positive
#print axioms single_weight_signs
#print axioms external_inverse_nonzero

end Effective
end ChebyshevLocal
