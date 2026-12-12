import FluxEnergy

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
theorem flux_sum (hb : p b) (i : TargetBlock h U) :
    ∑ j, boundaryFlux p i j = 0 := by
  have he : (boundaryFlux p).mulVec (fun _ => 1) = 0 := by
    rw [boundaryFlux,← Matrix.mulVec_mulVec,laplacian_kernel hc hr hu]
    exact ⟨1,fun k => by simpa [Matrix.mulVec,dotProduct] using measure_sum hc hr hu hb k⟩
  simpa [Matrix.mulVec,dotProduct] using congrFun he i

include hc hr hu in
theorem flux_offdiag (hb : p b) (i j : TargetBlock h U) (hne : i ≠ j) :
    boundaryFlux p i j ≤ 0 := by
  by_cases hi : p i
  · change (quotientLap h U).mulVec (fun k => harmonicMeasure p k j) i ≤ 0
    rw [lap_row_difference]
    refine Finset.sum_nonpos fun k _ => mul_nonpos_of_nonneg_of_nonpos
      (Nat.cast_nonneg _) ?_
    rw [measure_boundary_row hc hr hu hi,Matrix.one_apply_ne hne,zero_sub]
    exact neg_nonpos.mpr (measure_nonnegative hc hr hu hb k j)
  · exact (flux_row hc hr hu hb hi j).le

include hc hr hu in
theorem flux_singleton (hb : p b) (hs : ∀ i, p i → i = b) :
    boundaryFlux p = 0 := by
  ext i j
  change (quotientLap h U).mulVec (fun k => harmonicMeasure p k j) i = 0
  simp [lap_row_difference,measure_singleton hc hr hu hb hs]

include hc hr hu in
theorem flux_full (hall : ∀ i, p i) :
    boundaryFlux p = quotientLap h U := by
  rw [boundaryFlux,measure_full hc hr hu hall,mul_one]

#print axioms flux_sum
#print axioms flux_offdiag
#print axioms flux_singleton
#print axioms flux_full

end Effective
end ChebyshevLocal
