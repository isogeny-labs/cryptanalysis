import FanoLayers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {u : CubeFiber K h} {S : ThroughSix u.val}
variable {A B L M : Subgroup (Effective H K)}

theorem line_relative_index (hc : ringChar K ≠ 2) (hl : L ∈ twelveLayer u S) :
    L.relIndex (fiberJoin S) = 2 := by
  have he := L.relIndex_mul_card (fiberJoin S)
  rw [inf_of_le_left (twelve_layer_bounds u S hl).2,twelve_layer_order u S hc hl,
    fiber_join_order u S,ite_eq_right hc] at he
  omega

theorem line_meet_point (hc : ringChar K ≠ 2) (hl : L ∈ twelveLayer u S)
    (hm : M ∈ twelveLayer u S) (hne : L ≠ M) : L ⊓ M ∈ sixLayer u S := by
  obtain ⟨hr,hj⟩ := twelve_layer_bounds u S hl
  obtain ⟨hs,_⟩ := twelve_layer_bounds u S hm
  have hi : L ⊓ M ∈ joinInterval u S := ⟨le_inf hr hs,inf_le_left.trans hj⟩
  rw [interval_classification u S hc] at hi
  simp only [Set.mem_insert_iff,Set.mem_union] at hi
  rcases hi with he|he|hp|ht
  · have hb : (L ⊓ M).relIndex (fiberJoin S) ≤ L.relIndex (fiberJoin S) *
        M.relIndex (fiberJoin S) := Subgroup.relIndex_inf_le
    rw [he,line_relative_index hc hl,line_relative_index hc hm] at hb
    have ho := (Subgroup.zpowers u.val).relIndex_mul_card (fiberJoin S)
    rw [inf_of_le_left (join_rotation_le u S),Nat.card_zpowers,cube_order u,
      fiber_join_order u S,ite_eq_right hc] at ho
    omega
  · have ht : fiberJoin S ≤ L := he ▸ (show L ⊓ M ≤ L from inf_le_left)
    have ho := twelve_layer_order u S hc hl
    rw [le_antisymm hj ht,fiber_join_order u S,ite_eq_right hc] at ho
    contradiction
  · exact hp
  · exact (hne ((line_eq_of_le hc ht hl inf_le_left).symm.trans
      (line_eq_of_le hc ht hm inf_le_right))).elim

theorem unique_meet_point (hc : ringChar K ≠ 2) (hl : L ∈ twelveLayer u S)
    (hm : M ∈ twelveLayer u S) (hne : L ≠ M) :
    ∃! A, A ∈ sixLayer u S ∧ A ≤ L ∧ A ≤ M := by
  have hp := line_meet_point hc hl hm hne
  exact ⟨L ⊓ M,⟨hp,inf_le_left,inf_le_right⟩,fun _ ha =>
    point_eq_of_le ha.1 hp (le_inf ha.2.1 ha.2.2)⟩

theorem fiber_not_flat (u : CubeFiber K h) (S U : ThroughSix u.val) :
    ¬ U.val ≤ abelianLine u S := by
  intro he
  apply U.property.2.2
  apply isMulCommutative_iff.mpr
  intro a b
  apply Subgroup.inclusion_injective he
  rw [map_mul,map_mul,isMulCommutative_iff.mp (abelian_line_comm u S)]

theorem cyclic_point_iff (ha : A ∈ sixLayer u S) :
    IsCyclic ↥A ↔ A ≤ abelianLine u S := by
  rcases ha with ⟨p,rfl⟩|⟨U,rfl⟩
  · exact iff_of_true (cyclic_branch_type u S p) (sup_le_sup_left (point_le u S p) _)
  · refine iff_of_false ?_ (fiber_not_flat u S U)
    intro hcy
    exact U.property.2.2 (isMulCommutative_iff.mpr (fun a b => IsCyclic.commGroup.mul_comm a b))

#print axioms line_relative_index
#print axioms line_meet_point
#print axioms unique_meet_point
#print axioms fiber_not_flat
#print axioms cyclic_point_iff

end Effective
end ChebyshevLocal
