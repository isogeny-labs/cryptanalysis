import PivotEquality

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

variable {s t : Finset (TargetBlock h U)} {a b : TargetBlock h U}

include hc hr hu in
theorem set_flux_unchanged (hs : s.Nonempty) (ha : a ∉ s) (j : TargetBlock h U)
    (hz : setFlux (insert a s) a j = 0) (i : TargetBlock h U) :
    setFlux (insert a s) i j = setFlux s i j := by
  obtain ⟨b,hb⟩ := hs
  have he := flux_single_update hc hr hu (p := fun i => i ∈ s)
    (q := fun i => i ∈ insert a s) hb (fun _ hi => mem_insert_of_mem hi)
    (mem_insert_self a s) ha (fun _ hi hn => (mem_insert.mp hi).resolve_right hn)
  rw [set_flux_symmetric hc hr hu (Finset.insert_nonempty a s) a j] at hz
  apply sub_eq_zero.mp
  change (boundaryFlux (fun k => k ∈ insert a s) - boundaryFlux (fun k => k ∈ s)) i j = 0
  unfold setFlux at hz
  rw [he,Matrix.vecMulVec_apply,hz,zero_div,mul_zero]

theorem product_step_iff {x y c d : ℚ} (hy : 0 < y) (hd : 0 < d)
    (hle : c ≤ d) (hbound : d*x ≤ c*y) :
    x = y ↔ d*x = c*y ∧ c = d := by
  constructor
  · intro he
    rw [he] at hbound
    have hcd := le_antisymm hle ((mul_le_mul_iff_left₀ hy).mp hbound)
    exact ⟨by rw [hcd,he],hcd⟩
  · rintro ⟨h,rfl⟩
    exact mul_left_cancel₀ hd.ne' h

include hc hr hu in
theorem common_equality_step (hs : s.Nonempty) (hst : s ⊆ t)
    (u : Finset (TargetBlock h U)) (hd : Disjoint u t) (ha : a ∉ t ∪ u) :
    boundaryDet s * boundaryDet (insert a (t ∪ u)) =
      boundaryDet (insert a (s ∪ u)) * boundaryDet t ↔
    boundaryDet s * boundaryDet (t ∪ u) = boundaryDet (s ∪ u) * boundaryDet t ∧
      insertPivot (s ∪ u) a = insertPivot (t ∪ u) a := by
  have ht := hs.mono hst
  have sub : s ∪ u ⊆ t ∪ u := Finset.union_subset_union hst (Finset.Subset.refl u)
  have hm : a ∉ s ∪ u := fun h => ha (sub h)
  have hp := insert_pivot_positive hc hr hu (ht.mono Finset.subset_union_left) ha
  have hy := mul_pos (boundary_det_positive hc hr hu (Finset.insert_nonempty a (s ∪ u)))
    (boundary_det_positive hc hr hu ht)
  have hle := insert_pivot_monotone hc hr hu sub a
  have he := determinant_common_additions hc hr hu hs hst u hd
  rw [boundary_det_insert hc hr hu ha,boundary_det_insert hc hr hu hm,
    mul_left_comm,mul_assoc (insertPivot (s ∪ u) a)] at he ⊢
  exact product_step_iff hy hp hle he

#print axioms set_flux_unchanged
#print axioms product_step_iff
#print axioms common_equality_step

end Effective
end ChebyshevLocal
