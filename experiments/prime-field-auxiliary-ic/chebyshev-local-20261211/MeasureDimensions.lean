import NestedMeasures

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

include hc hr hu in
theorem measure_rank (hb : p b) :
    (harmonicMeasure p).rank = Fintype.card {i // p i} := by
  have hd : IsUnit (pinRows (quotientLap h U) p).det := by
    rw [pin_rows_det,isUnit_iff_ne_zero]
    exact (deletion_det_positive hc hr hu hb).ne'
  rw [← Matrix.rank_mul_eq_right_of_isUnit_det _ (harmonicMeasure p) hd,
    harmonicMeasure,← Matrix.mul_assoc,Matrix.mul_nonsing_inv _ hd,one_mul,
    Matrix.rank_diagonal]
  simp

include hc hr hu in
theorem measure_trace :
    (harmonicMeasure p).trace = (Fintype.card {i // p i} : ℚ) := by
  have hdiag (i : TargetBlock h U) :
      harmonicMeasure p i i = if p i then 1 else 0 := by
    by_cases hi : p i
    · rw [measure_boundary_row hc hr hu hi,Matrix.one_apply_eq,ite_eq_left hi]
    · rw [measure_outside hi,ite_eq_right hi]
  simp [Matrix.trace,hdiag,Fintype.card_subtype]

#print axioms measure_rank
#print axioms measure_trace

end Effective
end ChebyshevLocal
