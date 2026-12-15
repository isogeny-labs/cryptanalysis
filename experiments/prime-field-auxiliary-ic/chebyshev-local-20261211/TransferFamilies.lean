import TransferMinors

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

def TransferLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K))
    (D : Subgroup Kˣ) (g : ℕ) :=
  let τ := lapCofactor K (D.index / g) g
  let L := quotientLap h U
  let G := greenMatrix h U
  ∀ a b : TargetBlock h U, a ≠ b →
    let T := fun z => ((pinLap b).updateRow a z).det
    let m := (principalDeletion L (fun i => i = a ∨ i = b)).det
    (∀ z, T z = τ * ∑ c, z c * (G c a - G c b - G b a + G b b)) ∧
    (∀ c d, T (unitCurrent c d) = τ * voltageTransfer a b c d) ∧
    (∀ c, T (unitCurrent c c) = 0) ∧
    (∀ c d v, L.mulVec v = unitCurrent a b → T (unitCurrent c d) = τ * (v c - v d)) ∧
    T (Pi.single a 1) = m ∧ m = τ * pairResistance D a b ∧ 0 < m

include hc hr hu in
theorem quotient_transfer_law : TransferLaw h U D g := by
  intro a b hne
  exact ⟨two_row_transfer hc hr hu hne,transfer_determinant hc hr hu hne,
    transfer_coincident hc hr hu hne,fun c d _ hv => transfer_voltage hc hr hu hne c d hv,
    det_two_pins (quotientLap h U) a b,deletion_resistance hc hr hu hne⟩

include hc in
theorem small_transfer_law (D : Subgroup Kˣ) : TransferLaw h (smallBlock D) D 1 :=
  quotient_transfer_law hc (small_rule D) (by rw [one_mul,small_order])

include hc in
theorem large_transfer_law (D : Subgroup Kˣ) :
    TransferLaw h (largeBlock D) D (Nat.gcd D.index 3) :=
  quotient_transfer_law hc (large_rule D) (large_order D)

#print axioms quotient_transfer_law
#print axioms small_transfer_law
#print axioms large_transfer_law

end Effective
end ChebyshevLocal
