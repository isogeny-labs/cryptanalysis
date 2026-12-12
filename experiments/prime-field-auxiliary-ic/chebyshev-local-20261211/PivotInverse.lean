import PivotDeterminant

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

variable {q : TargetBlock h U → Prop} [DecidablePred q]

variable (hb : p b) (hpq : ∀ i, p i → q i) (ha : q a) (hn : ¬ p a)
variable (hadd : ∀ i, q i → ¬ p i → i = a)

include hc hr hu hpq ha hn hadd in
theorem unpinned_measure_column :
    (pinRows (quotientLap h U) p).mulVec (fun i => harmonicMeasure q i a) =
      Pi.single a (boundaryFlux q a a) := by
  rw [← unpin_added_row hpq hn hadd,Matrix.updateRow_mulVec,pinned_measure_column hc hr hu ha]
  funext i
  by_cases hi : i = a
  · subst i
    rw [Function.update_self,Pi.single_eq_same]
    rfl
  · simp [hi]

include hc hr hu hb hpq ha hn hadd in
theorem pivot_inverse_column (i : TargetBlock h U) :
    (pinRows (quotientLap h U) p)⁻¹ i a =
      harmonicMeasure q i a / boundaryFlux q a a := by
  have hd : IsUnit (pinRows (quotientLap h U) p).det := by
    rw [pin_rows_det,isUnit_iff_ne_zero]
    exact (deletion_det_positive hc hr hu hb).ne'
  have he := congrArg ((pinRows (quotientLap h U) p)⁻¹).mulVec
    (unpinned_measure_column hc hr hu hpq ha hn hadd)
  rw [Matrix.mulVec_mulVec,Matrix.nonsing_inv_mul _ hd,Matrix.one_mulVec] at he
  rw [eq_div_iff (flux_pivot_positive hc hr hu hb hpq ha hn).ne']
  simpa [Matrix.mulVec_single] using (congrFun he i).symm

include hc hr hu hb hpq ha hn hadd in
theorem pivot_inverse_diagonal :
    (pinRows (quotientLap h U) p)⁻¹ a a = 1 / boundaryFlux q a a := by
  rw [pivot_inverse_column hc hr hu hb hpq ha hn hadd,measure_boundary_row hc hr hu ha,
    Matrix.one_apply_eq]

#print axioms unpinned_measure_column
#print axioms pivot_inverse_column
#print axioms pivot_inverse_diagonal

end Effective
end ChebyshevLocal
