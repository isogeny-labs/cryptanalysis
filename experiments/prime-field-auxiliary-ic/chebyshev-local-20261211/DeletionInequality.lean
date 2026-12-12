import PivotSquare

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
theorem determinant_common_additions (hs : s.Nonempty) (hst : s ⊆ t)
    (u : Finset (TargetBlock h U)) (hd : Disjoint u t) :
    boundaryDet s * boundaryDet (t ∪ u) ≤ boundaryDet (s ∪ u) * boundaryDet t := by
  induction u using Finset.induction_on with
  | empty => simp
  | @insert a u ha ih =>
    obtain ⟨hat,hut⟩ := Finset.disjoint_insert_left.mp hd
    have sub : s ∪ u ⊆ t ∪ u := Finset.union_subset_union hst (Finset.Subset.refl u)
    have ht := hs.mono hst
    have hn : a ∉ t ∪ u := by simp [ha,hat]
    have hm : a ∉ s ∪ u := fun h => hn (sub h)
    have hp := insert_pivot_positive hc hr hu (ht.mono Finset.subset_union_left) hn
    have step := ih hut
    rw [boundary_det_insert hc hr hu hn,boundary_det_insert hc hr hu hm] at step
    rw [Finset.union_insert,Finset.union_insert]
    apply (mul_le_mul_iff_right₀ hp).mp
    calc
      _ = boundaryDet s * (insertPivot (t ∪ u) a * boundaryDet (insert a (t ∪ u))) := by ring
      _ ≤ _ := step
      _ ≤ insertPivot (t ∪ u) a * boundaryDet (insert a (s ∪ u)) * boundaryDet t :=
        mul_le_mul_of_nonneg_right
          (mul_le_mul_of_nonneg_right (insert_pivot_monotone hc hr hu sub a)
            (boundary_det_positive hc hr hu (Finset.insert_nonempty _ _)).le)
          (boundary_det_positive hc hr hu ht).le
      _ = _ := mul_assoc _ _ _

include hc hr hu in
theorem determinant_log_submodular (hi : (s ∩ t).Nonempty) :
    boundaryDet (s ∩ t) * boundaryDet (s ∪ t) ≤ boundaryDet s * boundaryDet t := by
  have he := determinant_common_additions hc hr hu hi Finset.inter_subset_right
    (s \ t) Finset.sdiff_disjoint
  have h1 : t ∪ (s \ t) = s ∪ t := by
    ext i
    simp only [Finset.mem_union,Finset.mem_sdiff]
    tauto
  have h2 : (s ∩ t) ∪ (s \ t) = s := by
    ext i
    simp only [Finset.mem_union,Finset.mem_sdiff,Finset.mem_inter]
    tauto
  rwa [h1,h2] at he

#print axioms determinant_common_additions
#print axioms determinant_log_submodular

end Effective
end ChebyshevLocal
