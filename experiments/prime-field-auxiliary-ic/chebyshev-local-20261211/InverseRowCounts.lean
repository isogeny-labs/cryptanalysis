import PositiveTargets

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

def positiveTotal (d L g : ℕ) :=
  externalTotal L g + if diagonalTest d L g then 1 else 0

def positiveRow (a : TargetBlock h U) :=
  (univ.filter (fun b => 0 < walkInverse h U a b)).card

def negativeRow (a : TargetBlock h U) :=
  (univ.filter (fun b => walkInverse h U a b < 0)).card

theorem insert_diagonal (a : TargetBlock h U) :
    positiveRow a = positiveExternal a + if 0 < walkInverse h U a a then 1 else 0 := by
  have he (b : TargetBlock h U) :
      (if 0 < walkInverse h U a b then 1 else 0 : ℕ) =
      (if a ≠ b ∧ 0 < walkInverse h U a b then 1 else 0) +
      (if a = b then (if 0 < walkInverse h U a a then 1 else 0) else 0) := by
    by_cases hab : a = b
    · subst b
      simp
    · simp [hab]
  have ht := sum_congr (s₁ := univ) rfl (fun b _ => he b)
  rw [sum_add_distrib,Fintype.sum_ite_eq] at ht
  simp only [positiveRow,positiveExternal,sum_boole,Nat.cast_id] at ht ⊢
  exact ht

include hc hr hu hq hg in
theorem positive_row_count (a : TargetBlock h U) :
    positiveRow a = positiveTotal (Nat.card D) D.index g := by
  rw [insert_diagonal,positive_external_count hc hr hu hq,positiveTotal]
  exact congrArg (_ + ·) (if_congr (diagonal_positive hc hr hu hq hg a) rfl rfl)

include hc hr hu hq hg in
theorem row_sign_partition (a : TargetBlock h U) :
    positiveRow a + negativeRow a = Fintype.card (TargetBlock h U) := by
  have he (b : TargetBlock h U) :
      (if 0 < walkInverse h U a b then 1 else 0 : ℕ) +
      (if walkInverse h U a b < 0 then 1 else 0) = 1 := by
    rcases lt_or_gt_of_ne (inverse_everywhere_nonzero hc hr hu hq hg a b) with hl|hr'
    · simp [hl,hl.not_gt]
    · simp [hr',hr'.not_gt]
  have ht := sum_congr (s₁ := univ) rfl (fun b _ => he b)
  simp only [sum_add_distrib,sum_boole,Nat.cast_id,sum_const,card_univ,
    smul_eq_mul,mul_one] at ht
  exact ht

include hc hr hu hq hg in
theorem negative_row_count (a : TargetBlock h U) :
    negativeRow a = D.index^2 / g - positiveTotal (Nat.card D) D.index g := by
  have ht := row_sign_partition hc hr hu hq hg a
  rw [positive_row_count hc hr hu hq hg,target_order hc hu] at ht
  omega

def RowSignLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) (d L g : ℕ) :=
  (∀ a b : TargetBlock h U, walkInverse h U a b ≠ 0) ∧
  ∀ a : TargetBlock h U,
    (0 < walkInverse h U a a ↔ diagonalTest d L g) ∧
    positiveExternal a = externalTotal L g ∧
    positiveRow a = positiveTotal d L g ∧
    negativeRow a = L^2/g - positiveTotal d L g

include hc hr hu hq hg in
theorem row_sign_law : RowSignLaw h U (Nat.card D) D.index g :=
  ⟨inverse_everywhere_nonzero hc hr hu hq hg,fun a =>
    ⟨diagonal_positive hc hr hu hq hg a,positive_external_count hc hr hu hq a,
    positive_row_count hc hr hu hq hg a,negative_row_count hc hr hu hq hg a⟩⟩

include hc hq in
theorem small_row_signs (D : Subgroup Kˣ) :
    RowSignLaw h (smallBlock D) (Nat.card D) D.index 1 :=
  row_sign_law hc (small_rule D) (by rw [one_mul,small_order]) hq (Or.inl rfl)

include hc hq in
theorem large_row_signs (D : Subgroup Kˣ) :
    RowSignLaw h (largeBlock D) (Nat.card D) D.index (Nat.gcd D.index 3) :=
  row_sign_law hc (large_rule D) (large_order D) hq (Or.inr rfl)

#print axioms insert_diagonal
#print axioms positive_row_count
#print axioms row_sign_partition
#print axioms negative_row_count
#print axioms row_sign_law
#print axioms small_row_signs
#print axioms large_row_signs

end Effective
end ChebyshevLocal
