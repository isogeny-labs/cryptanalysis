import DiagonalClassTotals

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def twoClassCount (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  Nat.card {C : Set (Effective H K) // IsTwoClass C}

def classFormula (t k : ℕ) :=
  let g := Nat.gcd 2 t
  g^4 + (k+3)*g^2 - 1

variable [Fintype K]

theorem klein_class_count :
    twoClassCount kleinSubgroup K = classFormula (Fintype.card K-1) 0 := by
  rw [twoClassCount,order_two_class_total]
  simp [klein_multiplicity,Fin.sum_univ_succ,classTable,classFormula]

theorem matching_class_count :
    twoClassCount matchingSubgroup K = classFormula (Fintype.card K-1) 2 := by
  rw [twoClassCount,order_two_class_total]
  simp [matching_multiplicity_row,Fin.sum_univ_succ,classTable,classFormula,← add_mul]

theorem full_class_count :
    twoClassCount ⊤ K = classFormula (Fintype.card K-1) 6 := by
  rw [twoClassCount,order_two_class_total]
  simp [full_multiplicity,Fin.sum_univ_succ,classTable,classFormula,← add_mul]

theorem even_class_counts (h : Fintype.card K % 2 = 0) :
    twoClassCount kleinSubgroup K = 3 ∧ twoClassCount matchingSubgroup K = 5 ∧
      twoClassCount ⊤ K = 9 := by
  have hp : 1 < Fintype.card K := Fintype.one_lt_card
  have hm : (Fintype.card K-1) % 2 = 1 := by omega
  have hg : Nat.gcd 2 (Fintype.card K-1) = 1 := by
    rw [Nat.gcd_rec,hm]
    decide
  rw [klein_class_count,matching_class_count,full_class_count]
  simp only [classFormula,hg]
  decide

theorem odd_class_counts (h : Fintype.card K % 2 = 1) :
    twoClassCount kleinSubgroup K = 27 ∧ twoClassCount matchingSubgroup K = 35 ∧
      twoClassCount ⊤ K = 51 := by
  have hm : (Fintype.card K-1) % 2 = 0 := by omega
  have hg : Nat.gcd 2 (Fintype.card K-1) = 2 := by
    rw [Nat.gcd_rec,hm]
    decide
  rw [klein_class_count,matching_class_count,full_class_count]
  simp only [classFormula,hg]
  decide

theorem char_two_class_counts (h : ringChar K = 2) :
    twoClassCount kleinSubgroup K = 3 ∧ twoClassCount matchingSubgroup K = 5 ∧
      twoClassCount ⊤ K = 9 :=
  even_class_counts (FiniteField.even_card_of_char_two h)

theorem binary_class_counts (h : Fintype.card K = 2) :
    twoClassCount kleinSubgroup K = 3 ∧ twoClassCount matchingSubgroup K = 5 ∧
      twoClassCount ⊤ K = 9 :=
  even_class_counts (by rw [h])

#print axioms klein_class_count
#print axioms matching_class_count
#print axioms full_class_count
#print axioms even_class_counts
#print axioms odd_class_counts
#print axioms char_two_class_counts
#print axioms binary_class_counts

end Effective
end ChebyshevLocal
