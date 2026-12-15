import InverseSigns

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

def InverseLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K))
    (d g : ℕ) :=
  let q := unitNumber K / (g * d)
  weightMatrix h U * walkInverse h U = 1 ∧
  walkInverse h U * weightMatrix h U = 1 ∧
  ∀ a b : TargetBlock h U, a ≠ b →
    walkInverse h U a b ≠ 0 ∧
    (quotientWeight a b = 0 ∨ quotientWeight a b = d ∨ quotientWeight a b = 3*d) ∧
    (quotientWeight a b = 0 → walkInverse h U a b < 0) ∧
    (quotientWeight a b = 3*d → 0 < walkInverse h U a b) ∧
    (quotientWeight a b = d → 2 ≤ q ∧
      (walkInverse h U a b < 0 ↔ q = 2) ∧ (0 < walkInverse h U a b ↔ 3 ≤ q))

include hc hr hu hq in
theorem inverse_law : InverseLaw h U (Nat.card D) g := by
  refine ⟨weight_times_inverse hc hr hq,inverse_times_weight hc hr hu hq,?_⟩
  intro a b hne
  refine ⟨external_inverse_nonzero hc hr hu hq hne,external_weight_cases hc hr hne,
    zero_weight_negative hq hne,triple_weight_positive hr hu hq hne,?_⟩
  rw [inverse_index hr hu]
  exact single_weight_signs hc hr hu hq hne

include hc hq in
theorem small_inverse (D : Subgroup Kˣ) : InverseLaw h (smallBlock D) (Nat.card D) 1 :=
  inverse_law hc (small_rule D) (by rw [one_mul,small_order]) hq

include hc hq in
theorem large_inverse (D : Subgroup Kˣ) :
    InverseLaw h (largeBlock D) (Nat.card D) (Nat.gcd D.index 3) :=
  inverse_law hc (large_rule D) (large_order D) hq

#print axioms inverse_law
#print axioms small_inverse
#print axioms large_inverse

end Effective
end ChebyshevLocal
