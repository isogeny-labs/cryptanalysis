import SingleUpdate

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

theorem one_le_rank_of_diagonal (A : QuotientMatrix h U) (hz : A a a ≠ 0) :
    1 ≤ A.rank := by
  let r : Unit → TargetBlock h U := fun _ => a
  have hdet : (A.submatrix r r).det ≠ 0 := by
    rw [Matrix.det_unique]
    exact hz
  have he := A.rank_submatrix_le r r
  rwa [Matrix.rank_of_det_ne_zero hdet,Fintype.card_unit] at he

include hc hr hu hb hpq ha hn hadd in
theorem measure_single_rank : (harmonicMeasure q - harmonicMeasure p).rank = 1 := by
  apply le_antisymm
  · rw [measure_single_update hc hr hu hb hpq ha hn hadd]
    exact Matrix.rank_vecMulVec_le _ _
  · apply one_le_rank_of_diagonal (a := a)
    rw [Matrix.sub_apply,measure_boundary_row hc hr hu ha,Matrix.one_apply_eq,
      measure_outside hn,sub_zero]
    exact one_ne_zero

include hc hr hu hb hpq ha hn hadd in
theorem flux_single_rank : (boundaryFlux q - boundaryFlux p).rank = 1 := by
  apply le_antisymm
  · rw [flux_single_update hc hr hu hb hpq ha hn hadd]
    exact Matrix.rank_vecMulVec_le _ _
  · apply one_le_rank_of_diagonal (a := a)
    rw [Matrix.sub_apply,flux_column hn,sub_zero]
    exact (flux_pivot_positive hc hr hu hb hpq ha hn).ne'

#print axioms one_le_rank_of_diagonal
#print axioms measure_single_rank
#print axioms flux_single_rank

end Effective
end ChebyshevLocal
