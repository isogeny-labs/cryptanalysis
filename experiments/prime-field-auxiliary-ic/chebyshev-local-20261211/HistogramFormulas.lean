import ProjectionRows

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def kleinDistribution (Q n : ℕ) :=
  let t := Q-1
  let g := Nat.gcd 2 t
  let d := t^2/g
  let diagonal := if Q % 2 = 0 then 0 else
    7*sizeHit n 1 + 2*sizeHit n 4
  diagonal + 3*g^2*sizeHit n d

theorem klein_distribution [Fintype K] (n : ℕ) :
    involutionHistogram kleinSubgroup K n = kleinDistribution (Fintype.card K) n := by
  rw [histogram_split,klein_projected_hist]
  by_cases hc : ringChar K = 2
  · rw [kernel_hist_two hc]
    simp only [kleinDistribution,FiniteField.even_card_of_char_two hc,↓reduceIte]
  · rw [klein_kernel_hist hc]
    simp only [kleinDistribution,FiniteField.odd_card_of_char_ne_two hc,↓reduceIte,one_ne_zero]

def matchingDistribution (Q n : ℕ) :=
  let t := Q-1
  let g := Nat.gcd 2 t
  let d := t^2/g
  let diagonal := if Q % 2 = 0 then 0 else
    3*sizeHit n 1 + 2*sizeHit n 2 + 2*sizeHit n 4
  diagonal + g^2*(sizeHit n d + sizeHit n (2*d) + sizeHit n (2*t))

theorem matching_distribution [Fintype K] (n : ℕ) :
    involutionHistogram matchingSubgroup K n = matchingDistribution (Fintype.card K) n := by
  rw [histogram_split,matching_projected_hist]
  by_cases hc : ringChar K = 2
  · rw [kernel_hist_two hc]
    simp only [matchingDistribution,FiniteField.even_card_of_char_two hc,↓reduceIte]
  · rw [matching_kernel_hist hc]
    simp only [matchingDistribution,FiniteField.odd_card_of_char_ne_two hc,↓reduceIte,one_ne_zero]

def fullDistribution (Q n : ℕ) :=
  let t := Q-1
  let g := Nat.gcd 2 t
  let d := t^2/g
  let diagonal := if Q % 2 = 0 then 0 else
    sizeHit n 1 + 2*sizeHit n 3 + 2*sizeHit n 4
  diagonal + g^2*(sizeHit n (3*d) + sizeHit n (6*t))

theorem full_distribution [Fintype K] (n : ℕ) :
    involutionHistogram ⊤ K n = fullDistribution (Fintype.card K) n := by
  rw [histogram_split,full_projected_hist]
  by_cases hc : ringChar K = 2
  · rw [kernel_hist_two hc]
    simp only [fullDistribution,FiniteField.even_card_of_char_two hc,↓reduceIte]
  · rw [full_kernel_hist hc]
    simp only [fullDistribution,FiniteField.odd_card_of_char_ne_two hc,↓reduceIte,one_ne_zero]

#print axioms klein_distribution
#print axioms matching_distribution
#print axioms full_distribution

end Effective
end ChebyshevLocal
