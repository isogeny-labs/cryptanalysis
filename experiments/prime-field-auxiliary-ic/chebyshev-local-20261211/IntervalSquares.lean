import FanoAmbient

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G]

def subgroupSquares (T : Subgroup G) : Set G := {y | ∃ a ∈ T, a^2 = y}

theorem squares_conj (T : Subgroup G) (a : G) :
    subgroupSquares (subConj a T) = MulAut.conj a '' subgroupSquares T := by
  ext b
  constructor
  · rintro ⟨_,⟨t,ht,rfl⟩,rfl⟩
    exact ⟨t^2,⟨t,ht,rfl⟩,map_pow (MulAut.conj a) t 2⟩
  · rintro ⟨_,⟨t,ht,rfl⟩,rfl⟩
    exact ⟨MulAut.conj a t,⟨t,ht,rfl⟩,(map_pow (MulAut.conj a) t 2).symm⟩

theorem rotation_square_root {x y : G} (hx : orderOf x = 3) (hy : y ∈ Subgroup.zpowers x) :
    (y⁻¹)^2 = y := by
  have ho : y^3 = 1 := by
    obtain ⟨k,rfl⟩ := Subgroup.mem_zpowers_iff.mp hy
    rw [← zpow_natCast,← zpow_mul,mul_comm,zpow_mul,zpow_natCast,← hx,pow_orderOf_eq_one,one_zpow]
  have ht : y^2 = y⁻¹ := mul_eq_one_iff_eq_inv.mp (by rw [← pow_succ]; exact ho)
  rw [inv_pow,ht,inv_inv]

variable {h : ThreeVertex H} {u : CubeFiber K h} {S : ThroughSix u.val}

variable {T U : Subgroup (Effective H K)}

theorem interval_squares (ht : T ∈ joinInterval u S) :
    subgroupSquares T = (Subgroup.zpowers u.val : Set (Effective H K)) := by
  ext y
  constructor
  · rintro ⟨a,ha,rfl⟩
    exact join_square u S a (ht.2 ha)
  · intro hy
    exact ⟨y⁻¹,T.inv_mem (ht.1 hy),rotation_square_root (cube_order u) hy⟩

theorem interval_transporter (ht : T ∈ joinInterval u S) (hu : U ∈ joinInterval u S)
    (a : Effective H K) (he : subConj a T = U) : a ∈ subNormal S.val := by
  have hs := squares_conj T a
  rw [he,interval_squares hu,interval_squares ht] at hs
  rw [normal_rotation u S,subNormal,sub_normalizes]
  exact SetLike.coe_injective hs.symm

theorem interval_normalizer (ht : T ∈ joinInterval u S) : subNormal T = subNormal S.val := by
  exact le_antisymm (fun a ha => interval_transporter ht ht a ((sub_normalizes _ _).mp ha))
    (original_normalizes_interval u S T ht)

theorem same_join_normalizer (ht : T ∈ joinInterval u S) :
    subNormal T = subNormal (fiberJoin S) :=
  (interval_normalizer ht).trans (full_join_normalizer u S).symm

theorem interval_no_fusion (ht : T ∈ joinInterval u S) (hu : U ∈ joinInterval u S) :
    subgroupClass T = subgroupClass U ↔ T = U := by
  refine ⟨?_,fun he => congrArg subgroupClass he⟩
  intro he
  obtain ⟨a,ha⟩ := (sub_class_eq _ _).mp he
  have hm := interval_transporter ht hu a ha
  exact ((sub_normalizes T a).mp ((original_normalizes_interval u S T ht) hm)).symm.trans ha

#print axioms squares_conj
#print axioms rotation_square_root
#print axioms interval_squares
#print axioms interval_transporter
#print axioms interval_normalizer
#print axioms same_join_normalizer
#print axioms interval_no_fusion

end Effective
end ChebyshevLocal
