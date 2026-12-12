import WalkMultiplicities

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

def DimensionLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K))
    (D : Subgroup Kˣ) (g : ℕ) :=
  let q := D.index / g
  let N := Fintype.card (TargetBlock h U)
  let r := 3 * (q - 1)
  (∀ i, (projector h U i).trace = (Module.finrank ℚ (walkSpace h U i) : ℚ)) ∧
    Module.finrank ℚ (walkSpace h U constant) = 1 ∧
    Module.finrank ℚ (walkSpace h U plus) = r ∧
    Module.finrank ℚ (walkSpace h U minus) = N - 1 - r ∧
    (walkSpace h U plus = ⊥ ↔ q = 1) ∧
    (walkSpace h U minus = ⊥ ↔ g = 1 ∧ (q = 1 ∨ q = 2))

include hc hr hu in
theorem quotient_dimensions : DimensionLaw h U D g :=
  ⟨fun i => (walkSpace_finrank hc hr hu i).symm,constant_dimension hc hr hu,
    plus_dimension hc hr hu,minus_dimension hc hr hu,plus_space_zero hc hr hu,
    minus_space_zero hc hr hu⟩

include hc in
theorem small_dimensions (D : Subgroup Kˣ) : DimensionLaw h (smallBlock D) D 1 :=
  quotient_dimensions hc (small_rule D) (by rw [one_mul,small_order])

include hc in
theorem large_dimensions (D : Subgroup Kˣ) :
    DimensionLaw h (largeBlock D) D (Nat.gcd D.index 3) :=
  quotient_dimensions hc (large_rule D) (large_order D)

#print axioms quotient_dimensions
#print axioms small_dimensions
#print axioms large_dimensions

end Effective
end ChebyshevLocal
