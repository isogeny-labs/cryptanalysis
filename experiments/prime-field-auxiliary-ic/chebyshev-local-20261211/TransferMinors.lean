import PrincipalDeletion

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

def voltageTransfer (a b c d : TargetBlock h U) : ℚ :=
  greenMatrix h U c a - greenMatrix h U c b -
    greenMatrix h U d a + greenMatrix h U d b

theorem test_row_pairing (c : TargetBlock h U) (v : QuotientVector h U) :
    ∑ i, (Pi.single c (1 : ℚ) : QuotientVector h U) i * v i = v c := by
  simp [Pi.single_apply]

include hc hr hu in
theorem transfer_determinant (hne : a ≠ b) (c d : TargetBlock h U) :
    ((pinLap b).updateRow a (unitCurrent c d)).det =
      lapCofactor K (D.index / g) g * voltageTransfer a b c d := by
  rw [row_det_from_solution (pin_solves hc hr hu hne),pinLap,
    laplacian_signed_cofactor hc hr hu]
  simp only [unitCurrent,Pi.sub_apply,sub_mul,Finset.sum_sub_distrib,test_row_pairing]
  simp only [pinnedVoltage,Pi.sub_apply,greenPotential,current_action,voltageTransfer]
  ring

include hc hr hu in
theorem transfer_coincident (hne : a ≠ b) (c : TargetBlock h U) :
    ((pinLap b).updateRow a (unitCurrent c c)).det = 0 := by
  rw [transfer_determinant hc hr hu hne,voltageTransfer]
  ring

include hc hr hu in
theorem transfer_voltage (hne : a ≠ b) (c d : TargetBlock h U) {v : QuotientVector h U}
    (hv : (quotientLap h U).mulVec v = unitCurrent a b) :
    ((pinLap b).updateRow a (unitCurrent c d)).det =
      lapCofactor K (D.index / g) g * (v c - v d) := by
  rw [transfer_determinant hc hr hu hne,
    potential_difference hc hr hu (hv.trans (green_solves hc hr a b).symm) c d]
  simp only [voltageTransfer,greenPotential,current_action]
  ring

include hc hr hu in
theorem pinned_principal (hne : a ≠ b) :
    ((pinLap b).updateRow a (Pi.single a 1)).det =
      lapCofactor K (D.index / g) g * pairResistance D a b := by
  rw [row_det_from_solution (pin_solves hc hr hu hne),pinLap,
    laplacian_signed_cofactor hc hr hu,test_row_pairing,pinnedVoltage,Pi.sub_apply,
    green_drop hc hr hu hne]

include hc hr hu in
theorem deletion_resistance (hne : a ≠ b) :
    let m := (principalDeletion (quotientLap h U) (fun i => i = a ∨ i = b)).det
    m = lapCofactor K (D.index / g) g * pairResistance D a b ∧ 0 < m := by
  dsimp only
  rw [← det_two_pins,← pinLap,pinned_principal hc hr hu hne]
  exact ⟨rfl,mul_pos (lap_cofactor_positive (quotient_index_positive hr hu)
    (rule_factorization hr hu).1) (resistance_positive hc hr hne)⟩

#print axioms test_row_pairing
#print axioms transfer_determinant
#print axioms transfer_coincident
#print axioms transfer_voltage
#print axioms pinned_principal
#print axioms deletion_resistance

end Effective
end ChebyshevLocal
