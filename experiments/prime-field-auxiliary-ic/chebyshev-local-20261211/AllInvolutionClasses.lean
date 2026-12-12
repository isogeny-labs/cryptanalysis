import ClassDecomposition

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable [Fintype K]

theorem all_twos_formula (H : Subgroup FourPerm) :
    Nat.card (AllTwos H K) = Nat.card (KernelSquares H K) - 1 +
      Nat.card (VertexTwos H) * Nat.gcd 2 (Fintype.card K-1)^2 := by
  rw [all_twos_total,kernel_remove_one,projected_total]

theorem all_twos_char_two (hc : ringChar K = 2) :
    Nat.card (AllTwos kleinSubgroup K) = 3 ∧
    Nat.card (AllTwos matchingSubgroup K) = 3 ∧
    Nat.card (AllTwos ⊤ K) = 2 := by
  obtain ⟨a,b,c⟩ := projected_char_two hc
  simp only [all_twos_total,kernel_class_char_two hc,a,b,c,zero_add,and_self]

theorem all_twos_odd (hc : ringChar K ≠ 2) :
    Nat.card (AllTwos kleinSubgroup K) = 21 ∧
    Nat.card (AllTwos matchingSubgroup K) = 19 ∧
    Nat.card (AllTwos ⊤ K) = 13 := by
  obtain ⟨a,b,c⟩ := projected_odd hc
  simp only [all_twos_total,klein_kernel_classes hc,matching_kernel_classes hc,
    full_kernel_classes hc,a,b,c]
  decide

theorem all_twos_binary (h : Fintype.card K = 2) :
    Nat.card (AllTwos kleinSubgroup K) = 3 ∧
    Nat.card (AllTwos matchingSubgroup K) = 3 ∧
    Nat.card (AllTwos ⊤ K) = 2 := by
  apply all_twos_char_two
  by_contra hn
  have := FiniteField.odd_card_of_char_ne_two hn
  omega

#print axioms all_twos_formula
#print axioms all_twos_char_two
#print axioms all_twos_odd
#print axioms all_twos_binary

end Effective
end ChebyshevLocal
