import FanoKlein

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {u : CubeFiber K h} {S : ThroughSix u.val}

-- No restriction on the characteristic is needed for conjugation.
theorem join_le_original_normalizer (u : CubeFiber K h) (S : ThroughSix u.val) :
    fiberJoin S ≤ subNormal S.val := by
  rw [normal_rotation u S]
  exact join_normalizes u S

theorem original_normalizes_interval (u : CubeFiber K h) (S : ThroughSix u.val)
    (T : Subgroup (Effective H K)) (ht : T ∈ joinInterval u S) :
    subNormal S.val ≤ subNormal T := by
  apply Subgroup.le_normalizer_iff_commutator_le_right.mpr
  have hm := Subgroup.commutator_mono (le_refl (subNormal S.val))
    (ht.2.trans (join_le_original_normalizer u S))
  rw [normal_derived u S] at hm
  exact hm.trans ht.1

theorem join_derived (u : CubeFiber K h) (S : ThroughSix u.val) :
    ⁅fiberJoin S,fiberJoin S⁆ = Subgroup.zpowers u.val := by
  have hl := join_le_original_normalizer u S
  have hm := Subgroup.commutator_mono hl hl
  rw [normal_derived u S] at hm
  refine le_antisymm hm (Subgroup.zpowers_le.mpr ?_)
  obtain ⟨z,he⟩ := generated_six_surjective (cube_order u) S
  have hz : z.val ∈ S.val := by rw [← he]; exact (six_members _ _).2
  have hs := fiber_join_contains u S S
  have ht := Subgroup.commutator_mem_commutator (hs hz) (hs S.property.1)
  rw [reflection_commutator (cube_order u) z] at ht
  exact ht

theorem full_join_normalizer (u : CubeFiber K h) (S : ThroughSix u.val) :
    subNormal (fiberJoin S) = subNormal S.val := by
  refine le_antisymm ?_ (original_normalizes_interval u S _ ⟨join_rotation_le u S,le_rfl⟩)
  intro a ha
  have he := (sub_normalizes _ _).mp ha
  rw [normal_rotation u S,subNormal,sub_normalizes,← join_derived u S]
  change (⁅fiberJoin S,fiberJoin S⁆ : Subgroup _).map (MulAut.conj a).toMonoidHom = _
  rw [Subgroup.map_commutator]
  exact congrArg (fun M : Subgroup (Effective H K) => ⁅M,M⁆) he

theorem ambient_fixes_interval (u : CubeFiber K h) (S : ThroughSix u.val)
    (a : Effective H K) (ha : a ∈ subNormal (fiberJoin S)) :
    ∀ T ∈ joinInterval u S, subConj a T = T := by
  rw [full_join_normalizer u S] at ha
  exact fun T ht => (sub_normalizes T a).mp (original_normalizes_interval u S T ht ha)

#print axioms join_le_original_normalizer
#print axioms original_normalizes_interval
#print axioms join_derived
#print axioms full_join_normalizer
#print axioms ambient_fixes_interval

end Effective
end ChebyshevLocal
