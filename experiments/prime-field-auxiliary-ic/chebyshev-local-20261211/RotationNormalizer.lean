import SixCenterCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G] {x : G}

theorem normal_rotation_iff (hx : orderOf x = 3) (a : G) :
    a ∈ subNormal (Subgroup.zpowers x) ↔ a*x*a⁻¹ = x ∨ a*x*a⁻¹ = x⁻¹ := by
  constructor
  · intro ha
    apply three_generators hx
    · intro he
      have ho : orderOf (a*x*a⁻¹) = 3 := (MulEquiv.orderOf_eq (MulAut.conj a) x).trans hx
      simp [he] at ho
    · exact (Subgroup.mem_normalizer_iff.mp ha x).mp (Subgroup.mem_zpowers x)
  · rw [subNormal,sub_normalizes,subConj,powers_conj]
    rintro (he|he)
    · rw [he]
    · rw [he,Subgroup.zpowers_inv]

theorem move_normalizer (S : Subgroup G) (a : G) :
    subConj a (subNormal S) = subNormal (subConj a S) :=
  S.map_normalizer_eq_of_bijective (f := (MulAut.conj a).toMonoidHom) (MulAut.conj a).bijective

variable {h : ThreeVertex H}

theorem normal_rotation (u : CubeFiber K h) (S : ThroughSix u.val) :
    subNormal S.val = subNormal (Subgroup.zpowers u.val) := by
  ext a
  rw [normal_rotation_iff (cube_order u),subNormal,normalizes_through u S]
  obtain ⟨z,rfl⟩ := generated_six_surjective (cube_order u) S
  have ho : orderOf (a*u.val*a⁻¹) = 3 :=
    (MulEquiv.orderOf_eq (MulAut.conj a) u.val).trans (cube_order u)
  exact (and_iff_left ho).symm.trans (six_threes (cube_order u) z _)

theorem normal_rotation_action (u : CubeFiber K h) (S : ThroughSix u.val)
    (a : Effective H K) (ha : a ∈ subNormal S.val) :
    a*u.val*a⁻¹ = u.val ∨ a*u.val*a⁻¹ = u.val⁻¹ :=
  (normal_rotation_iff (cube_order u) a).mp (normal_rotation u S ▸ ha)

#print axioms normal_rotation_iff
#print axioms move_normalizer
#print axioms normal_rotation
#print axioms normal_rotation_action

end Effective
end ChebyshevLocal
