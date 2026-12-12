import MeasureFamilies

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

def boundaryFlux (p : TargetBlock h U → Prop) [DecidablePred p] :
    QuotientMatrix h U :=
  quotientLap h U * harmonicMeasure p

theorem flux_column (ha : ¬ p a) (i : TargetBlock h U) :
    boundaryFlux p i a = 0 := by
  simp [boundaryFlux,Matrix.mul_apply,measure_outside ha]

include hc hr hu in
theorem flux_row (hb : p b) (ha : ¬ p a) (j : TargetBlock h U) :
    boundaryFlux p a j = 0 := by
  have he := (measure_harmonic hc hr hu hb (Pi.single j 1)).2 a ha
  rw [Matrix.mulVec_mulVec] at he
  simpa [boundaryFlux,Matrix.mulVec_single] using he

include hc hr hu in
theorem flux_factor (hb : p b) :
    boundaryFlux p = (harmonicMeasure p).transpose * quotientLap h U *
      harmonicMeasure p := by
  rw [Matrix.mul_assoc]
  change boundaryFlux p = (harmonicMeasure p).transpose * boundaryFlux p
  calc
    _ = (1 : QuotientMatrix h U) * boundaryFlux p := (one_mul _).symm
    _ = _ := by
      ext i j
      rw [Matrix.mul_apply,Matrix.mul_apply]
      apply Finset.sum_congr rfl
      intro k _
      by_cases hk : p k
      · rw [Matrix.transpose_apply,measure_boundary_row hc hr hu hk]
        simp [Matrix.one_apply,eq_comm]
      · rw [flux_row hc hr hu hb hk,mul_zero,mul_zero]

#print axioms flux_column
#print axioms flux_row
#print axioms flux_factor

end Effective
end ChebyshevLocal
