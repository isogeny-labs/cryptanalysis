import QuotientInverse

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

include hr hu in
theorem inverse_index_factor :
    unitNumber K = (D.index / g) * (g * Nat.card D) := by
  rw [(rule_factorization hr hu).2.2,← projection_order hr hu,unit_index,unitNumber]

include hr hu in
theorem inverse_index :
    unitNumber K / (g * Nat.card D) = D.index / g := by
  have hp : 0 < g * Nat.card D := mul_pos (rule_factorization hr hu).1 Nat.card_pos
  rw [inverse_index_factor hr hu,Nat.mul_div_cancel _ hp]

include hc hr in
theorem external_weight_cases (hne : a ≠ b) :
    quotientWeight a b = 0 ∨ quotientWeight a b = Nat.card D ∨
      quotientWeight a b = 3 * Nat.card D := by
  have he : targetOf U a.out ≠ b := fun e => hne ((Quotient.out_eq a).symm.trans e)
  by_cases ht : inCoarse (smallBlock S) a.out b
  · exact Or.inr (Or.inr ((coarse_external hc hr he).mpr ht))
  · rcases outside_coarse hc hr ht with hz|hs
    · exact Or.inl hz
    · exact Or.inr (Or.inl hs)

include hc hr hu in
theorem single_index_bound (hne : a ≠ b) (hw : quotientWeight a b = Nat.card D) :
    2 ≤ D.index / g := by
  have hp := quotient_index_positive hr hu
  by_contra! hn
  have hs : S.index = 1 := (rule_factorization hr hu).2.2.symm.trans (by omega)
  have he : targetOf U a.out ≠ b := fun e => hne ((Quotient.out_eq a).symm.trans e)
  have ht : inCoarse (smallBlock S) a.out b := by
    rw [Subgroup.index_eq_one.mp hs]
    exact fun _ => Subgroup.mem_top _
  have hh : quotientWeight a b = 3 * Nat.card D := (coarse_external hc hr he).mpr ht
  have hd : 0 < Nat.card D := Nat.card_pos
  omega

theorem inverse_external_entry (hne : a ≠ b) :
    walkInverse h U a b = (inverseScale K)⁻¹ *
      ((joinValency K : ℚ) * quotientWeight a b - 6 * (Nat.card U : ℚ)) := by
  simp only [walkInverse,inverseNumerator,Matrix.smul_apply,Matrix.sub_apply,Matrix.one_apply,
    weightMatrix,allEntries,Matrix.of_apply,smul_eq_mul,hne,ite_false,mul_zero,sub_zero,mul_one]

include hq in
theorem inverse_negative_iff (hne : a ≠ b) :
    walkInverse h U a b < 0 ↔ joinValency K * quotientWeight a b < 6 * Nat.card U := by
  rw [inverse_external_entry hne,← neg_pos,← mul_neg,mul_pos_iff_of_pos_left (inv_pos.mpr (inverse_scale_pos hq)),
    neg_pos,sub_neg]
  norm_cast

include hq in
theorem inverse_positive_iff (hne : a ≠ b) :
    0 < walkInverse h U a b ↔ 6 * Nat.card U < joinValency K * quotientWeight a b := by
  rw [inverse_external_entry hne,mul_pos_iff_of_pos_left (inv_pos.mpr (inverse_scale_pos hq)),
    sub_pos]
  norm_cast

#print axioms inverse_index_factor
#print axioms inverse_index
#print axioms external_weight_cases
#print axioms single_index_bound
#print axioms inverse_external_entry
#print axioms inverse_negative_iff
#print axioms inverse_positive_iff

end Effective
end ChebyshevLocal
