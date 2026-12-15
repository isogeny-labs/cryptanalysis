import DiagonalArithmetic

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

variable (hg : g = 1 ∨ g = Nat.gcd D.index 3)

include hc hr hu in
theorem inverse_diagonal (a : TargetBlock h U) :
    walkInverse h U a a = (inverseScale K)⁻¹ *
      (3 * (diagonalPolynomial (Nat.card D) D.index g : ℚ)) := by
  have hd : weightMatrix h U a a = 3 * ((Nat.card D : ℚ) - 1) := by
    have he := congrArg (Int.cast : ℤ → ℚ) (diagonal_int hc hr a)
    push_cast at he
    exact he
  have hn : unitNumber K = D.index * Nat.card D := (unit_index D).symm
  simp only [walkInverse,inverseNumerator,Matrix.smul_apply,Matrix.sub_apply,Matrix.one_apply,
    ite_true,hd,smul_eq_mul,allEntries,Matrix.of_apply,valency_rat,hu,diagonalPolynomial]
  apply congrArg ((inverseScale K)⁻¹ * ·)
  rw [hn]
  push_cast
  ring

include hc hr hu hq hg in
theorem diagonal_signs (a : TargetBlock h U) :
    (diagonalTest (Nat.card D) D.index g ∧ 0 < walkInverse h U a a) ∨
    (¬diagonalTest (Nat.card D) D.index g ∧ walkInverse h U a a < 0) := by
  have hn : 4 ≤ D.index * Nat.card D := by rw [unit_index]; omega
  have hl : 0 < D.index := by rw [Subgroup.index_eq_card]; exact Nat.card_pos
  rw [inverse_diagonal hc hr hu]
  have hp := inv_pos.mpr (inverse_scale_pos hq)
  rcases diagonal_arithmetic Nat.card_pos hl hn hg with ⟨he,ht⟩|⟨he,ht⟩
  · exact Or.inl ⟨he,mul_pos hp (mul_pos (by norm_num) (by exact_mod_cast ht))⟩
  · exact Or.inr ⟨he,mul_neg_of_pos_of_neg hp
      (mul_neg_of_pos_of_neg (by norm_num) (by exact_mod_cast ht))⟩

include hc hr hu hq hg in
theorem diagonal_positive (a : TargetBlock h U) :
    0 < walkInverse h U a a ↔ diagonalTest (Nat.card D) D.index g := by
  rcases diagonal_signs hc hr hu hq hg a with ⟨he,ht⟩|⟨he,ht⟩
  · exact iff_of_true ht he
  · exact iff_of_false (not_lt.mpr ht.le) he

include hc hr hu hq hg in
theorem inverse_everywhere_nonzero (a b : TargetBlock h U) :
    walkInverse h U a b ≠ 0 := by
  by_cases he : a = b
  · subst b
    rcases diagonal_signs hc hr hu hq hg a with ⟨_,ht⟩|⟨_,ht⟩
    · exact ht.ne'
    · exact ht.ne
  exact external_inverse_nonzero hc hr hu hq he

#print axioms inverse_diagonal
#print axioms diagonal_signs
#print axioms diagonal_positive
#print axioms inverse_everywhere_nonzero

end Effective
end ChebyshevLocal
