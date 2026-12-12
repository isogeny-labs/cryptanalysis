import RotationCommutators

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h k : ThreeVertex H}

theorem normal_derived (u : CubeFiber K h) (S : ThroughSix u.val) :
    ⁅subNormal S.val,subNormal S.val⁆ = Subgroup.zpowers u.val := by
  apply le_antisymm
  · apply Subgroup.commutator_le.mpr
    intro a ha b hb
    exact rotation_of_commuting (cube_order u) S _ (normal_commutator_mem u S ⟨a,ha⟩ ⟨b,hb⟩)
      (signs_fix_commutator a b (normal_rotation_action u S a ha) (normal_rotation_action u S b hb))
  · apply Subgroup.zpowers_le.mpr
    obtain ⟨z,rfl⟩ := generated_six_surjective (cube_order u) S
    obtain ⟨hx,hz⟩ := six_members u.val z.val
    have hm := Subgroup.commutator_mem_commutator (Subgroup.le_normalizer hz) (Subgroup.le_normalizer hx)
    rw [reflection_commutator (cube_order u) z] at hm
    exact hm

theorem normal_derived_image (u : CubeFiber K h) (S : ThroughSix u.val) :
    (commutator ↥(subNormal S.val)).map (subNormal S.val).subtype = Subgroup.zpowers u.val := by
  rw [Subgroup.map_subtype_commutator,normal_derived u S]

theorem normal_tower (u : CubeFiber K h) (S : ThroughSix u.val) :
    subNormal (subNormal S.val) = subNormal S.val := by
  refine le_antisymm ?_ Subgroup.le_normalizer
  intro a ha
  have he := (sub_normalizes _ _).mp ha
  rw [normal_rotation u S,subNormal,sub_normalizes,← normal_derived u S]
  change (⁅subNormal S.val,subNormal S.val⁆ : Subgroup _).map (MulAut.conj a).toMonoidHom = _
  rw [Subgroup.map_commutator]
  exact congrArg (fun M : Subgroup (Effective H K) => ⁅M,M⁆) he

theorem normal_coincidence (u : CubeFiber K h) (v : CubeFiber K k)
    (S : ThroughSix u.val) (T : ThroughSix v.val) :
    subNormal S.val = subNormal T.val ↔ Subgroup.zpowers u.val = Subgroup.zpowers v.val := by
  constructor
  · intro he
    rw [← normal_derived u S,he,normal_derived v T]
  · intro he
    rw [normal_rotation u S,normal_rotation v T,he]

theorem normal_pair (u : CubeFiber K h) (v : CubeFiber K k)
    (S : ThroughSix u.val) (T : ThroughSix v.val) :
    subNormal S.val = subNormal T.val ↔ v.val = u.val ∨ v.val = u.val⁻¹ := by
  rw [normal_coincidence u v S T]
  constructor
  · intro he
    apply three_generators (cube_order u)
    · intro hv
      have ho := cube_order v
      simp [hv] at ho
    · rw [he]
      exact Subgroup.mem_zpowers _
  · rintro (he|he)
    · rw [he]
    · rw [he,Subgroup.zpowers_inv]

#print axioms normal_derived
#print axioms normal_derived_image
#print axioms normal_tower
#print axioms normal_coincidence
#print axioms normal_pair

end Effective
end ChebyshevLocal
