import ComplementaryPins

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

variable {p : TargetBlock h U → Prop} [DecidablePred p]

def groundResponse (b : TargetBlock h U) : QuotientMatrix h U :=
  Matrix.of fun i j => greenMatrix h U i j - greenMatrix h U i b -
    greenMatrix h U b j + greenMatrix h U b b

def responseMinor (p : TargetBlock h U → Prop) [DecidablePred p] (b : TargetBlock h U) : ℚ :=
  (principalPart (groundResponse b) (fun i => p i ∧ i ≠ b)).det

include hc hr hu in
theorem pin_invertible (b : TargetBlock h U) : IsUnit (pinLap b).det := by
  rw [pinLap,laplacian_signed_cofactor hc hr hu,isUnit_iff_ne_zero]
  exact (lap_cofactor_positive (quotient_index_positive hr hu) (rule_factorization hr hu).1).ne'

include hc hr hu in
theorem ground_inverse (i j : TargetBlock h U) (hj : j ≠ b) :
    (pinLap b)⁻¹ i j = groundResponse b i j := by
  have he := congrArg ((pinLap b)⁻¹).mulVec (pin_solves hc hr hu hj)
  rw [Matrix.mulVec_mulVec,Matrix.nonsing_inv_mul _ (pin_invertible hc hr hu b),
    Matrix.one_mulVec] at he
  have hcol : (pinLap b)⁻¹ i j = pinnedVoltage j b i := by
    simpa [Matrix.mulVec_single] using (congrFun he i).symm
  rw [hcol,pinnedVoltage,Pi.sub_apply,greenPotential,current_action,current_action,
    groundResponse,Matrix.of_apply]
  ring

theorem pin_others (hb : p b) :
    pinRows (pinLap b) (fun i => p i ∧ i ≠ b) = pinRows (quotientLap h U) p := by
  apply Matrix.ext
  intro i j
  by_cases hi : i = b
  · subst i
    simp [pinRows,pinLap,hb,Pi.single_apply,Matrix.one_apply,eq_comm]
  · simp [pinRows,pinLap,hi]

include hc hr hu in
theorem principal_response (hb : p b) :
    (principalDeletion (quotientLap h U) p).det =
      lapCofactor K (D.index / g) g * responseMinor p b := by
  have he : principalPart (pinLap b)⁻¹ (fun i => p i ∧ i ≠ b) =
      principalPart (groundResponse b) (fun i => p i ∧ i ≠ b) := by
    apply Matrix.ext
    intro i j
    exact ground_inverse hc hr hu i.val j.val j.property.2
  rw [← pin_rows_det,← pin_others hb,complementary_pins _ _ (pin_invertible hc hr hu b),he,
    pinLap,laplacian_signed_cofactor hc hr hu,responseMinor]

#print axioms pin_invertible
#print axioms ground_inverse
#print axioms pin_others
#print axioms principal_response

end Effective
end ChebyshevLocal
