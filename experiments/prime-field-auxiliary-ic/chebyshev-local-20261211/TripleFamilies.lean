import TriplePositivity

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

variable {a b : TargetBlock h U}

variable {c : TargetBlock h U}

def TripleDeletionLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K))
    (D : Subgroup Kˣ) (g : ℕ) :=
  let τ := lapCofactor K (D.index / g) g
  ∀ a b c : TargetBlock h U, a ≠ b → a ≠ c → b ≠ c →
    let x := pairResistance D a c
    let y := pairResistance D b c
    let z := pairResistance D a b
    tripleDeletion a b c = τ * responseDet a b c ∧
    tripleDeletion a b c = τ * ((2*x*y + 2*y*z + 2*z*x - x^2 - y^2 - z^2) / 4) ∧
    0 < tripleDeletion a b c

include hc hr hu in
theorem quotient_triple_deletion : TripleDeletionLaw h U D g := by
  intro a b c hab hac hbc
  exact ⟨triple_response hc hr hu hab hac hbc,triple_resistance hc hr hu hab hac hbc,
    triple_positive hc hr hu hab hac hbc⟩

include hc in
theorem small_triple_deletion (D : Subgroup Kˣ) : TripleDeletionLaw h (smallBlock D) D 1 :=
  quotient_triple_deletion hc (small_rule D) (by rw [one_mul,small_order])

include hc in
theorem large_triple_deletion (D : Subgroup Kˣ) :
    TripleDeletionLaw h (largeBlock D) D (Nat.gcd D.index 3) :=
  quotient_triple_deletion hc (large_rule D) (large_order D)

#print axioms quotient_triple_deletion
#print axioms small_triple_deletion
#print axioms large_triple_deletion

end Effective
end ChebyshevLocal
