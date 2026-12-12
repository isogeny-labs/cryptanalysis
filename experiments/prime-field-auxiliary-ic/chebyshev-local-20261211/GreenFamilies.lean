import PairResistance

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

def GreenLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K))
    (D : Subgroup Kˣ) :=
  let L := quotientLap h U
  let G := greenMatrix h U
  let P := (Fintype.card (TargetBlock h U) : ℚ)⁻¹ • allEntries h U
  (∀ B, CenteredInverse L P B ↔ B = G) ∧
    G.transpose = G ∧ PenroseEquations L G ∧
    (Fintype.card (TargetBlock h U) = 1 → G = 0) ∧
    (∀ a b : TargetBlock h U, L.mulVec (greenPotential a b) = unitCurrent a b) ∧
    (∀ a b : TargetBlock h U, a ≠ b → ∀ v, L.mulVec v = unitCurrent a b →
      v a - v b = pairResistance D a b ∧ 0 < v a - v b)

include hc hr hu in
theorem quotient_green_law : GreenLaw h U D := by
  refine ⟨?_,green_symmetric hc hr hu,green_penrose hc hr hu,green_singleton hc hr hu,
    green_solves hc hr,fun _ _ hne _ hv => resistance_law hc hr hu hne hv⟩
  intro B
  rw [← mean_normalization hc hr hu,green_unique hc hr hu]

include hc in
theorem small_green_law (D : Subgroup Kˣ) : GreenLaw h (smallBlock D) D :=
  quotient_green_law hc (small_rule D) (g := 1) (by rw [one_mul,small_order])

include hc in
theorem large_green_law (D : Subgroup Kˣ) : GreenLaw h (largeBlock D) D :=
  quotient_green_law hc (large_rule D) (large_order D)

#print axioms quotient_green_law
#print axioms small_green_law
#print axioms large_green_law

end Effective
end ChebyshevLocal
