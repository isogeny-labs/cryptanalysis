import VertexTransversals

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable [Fintype K]

theorem klein_projected_count :
    Nat.card (ProjectedTwos kleinSubgroup K) = 3 * Nat.gcd 2 (Fintype.card K-1)^2 := by
  rw [projected_total,klein_vertex_twos]

theorem matching_projected_count :
    Nat.card (ProjectedTwos matchingSubgroup K) = 3 * Nat.gcd 2 (Fintype.card K-1)^2 := by
  rw [projected_total,matching_vertex_twos]

theorem full_projected_count :
    Nat.card (ProjectedTwos ⊤ K) = 2 * Nat.gcd 2 (Fintype.card K-1)^2 := by
  rw [projected_total,full_vertex_twos]

theorem projected_even (h : Fintype.card K % 2 = 0) :
    Nat.card (ProjectedTwos kleinSubgroup K) = 3 ∧
    Nat.card (ProjectedTwos matchingSubgroup K) = 3 ∧
    Nat.card (ProjectedTwos ⊤ K) = 2 := by
  have hg : Nat.card (UnitClass K) = 1 :=
    Nat.card_eq_one_iff_unique.mpr ⟨unitClass_even h,inferInstance⟩
  rw [unitClass_card] at hg
  rw [klein_projected_count,matching_projected_count,full_projected_count,hg]
  decide

theorem projected_char_two (h : ringChar K = 2) :
    Nat.card (ProjectedTwos kleinSubgroup K) = 3 ∧
    Nat.card (ProjectedTwos matchingSubgroup K) = 3 ∧
    Nat.card (ProjectedTwos ⊤ K) = 2 :=
  projected_even (FiniteField.even_card_of_char_two h)

theorem projected_binary (h : Fintype.card K = 2) :
    Nat.card (ProjectedTwos kleinSubgroup K) = 3 ∧
    Nat.card (ProjectedTwos matchingSubgroup K) = 3 ∧
    Nat.card (ProjectedTwos ⊤ K) = 2 :=
  projected_even (by rw [h])

theorem projected_odd (h : ringChar K ≠ 2) :
    Nat.card (ProjectedTwos kleinSubgroup K) = 12 ∧
    Nat.card (ProjectedTwos matchingSubgroup K) = 12 ∧
    Nat.card (ProjectedTwos ⊤ K) = 8 := by
  have hg := unitClass_odd h
  rw [unitClass_card] at hg
  rw [klein_projected_count,matching_projected_count,full_projected_count,hg]
  decide

#print axioms klein_projected_count
#print axioms matching_projected_count
#print axioms full_projected_count
#print axioms projected_even
#print axioms projected_char_two
#print axioms projected_binary
#print axioms projected_odd

end Effective
end ChebyshevLocal
