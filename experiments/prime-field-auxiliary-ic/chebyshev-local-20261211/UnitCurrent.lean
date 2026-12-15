import GreenUniqueness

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

def unitCurrent (a b : TargetBlock h U) : QuotientVector h U :=
  Pi.single a 1 - Pi.single b 1

def greenPotential (a b : TargetBlock h U) : QuotientVector h U :=
  (greenMatrix h U).mulVec (unitCurrent a b)

theorem current_action (M : QuotientMatrix h U) (a b c : TargetBlock h U) :
    M.mulVec (unitCurrent a b) c = M c a - M c b := by
  simp [unitCurrent,Matrix.mulVec_sub,Matrix.mulVec_single]

theorem mean_current (a b : TargetBlock h U) :
    (projector h U constant).mulVec (unitCurrent a b) = 0 := by
  funext c
  rw [current_action]
  simp [projector,meanProjector,allEntries]

include hc hr in
theorem green_solves (a b : TargetBlock h U) :
    (quotientLap h U).mulVec (greenPotential a b) = unitCurrent a b := by
  rw [greenPotential,Matrix.mulVec_mulVec,lap_green hc hr,Matrix.sub_mulVec,
    Matrix.one_mulVec,mean_current,sub_zero]

include hc hr hu in
theorem potential_difference {v w : QuotientVector h U}
    (hv : (quotientLap h U).mulVec v = (quotientLap h U).mulVec w)
    (a b : TargetBlock h U) : v a - v b = w a - w b := by
  have he : (quotientLap h U).mulVec (v - w) = 0 := by
    rw [Matrix.mulVec_sub,hv,sub_self]
  obtain ⟨c,hcst⟩ := (laplacian_kernel hc hr hu _).mp he
  have ha : v a - w a = c := hcst a
  have hb : v b - w b = c := hcst b
  linarith

#print axioms current_action
#print axioms mean_current
#print axioms green_solves
#print axioms potential_difference

end Effective
end ChebyshevLocal
