import WholeFiberJoin

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

theorem join_parts (u : CubeFiber K h) (S : ThroughSix u.val) (a : Effective H K)
    (ha : a ∈ fiberJoin S) : ∃ s ∈ S.val, ∃ c ∈ centralTwos u S, a = s*c := by
  rw [fiber_join_eq u S,← central_multiply_range _ _ (central_twos_le u S)] at ha
  obtain ⟨p,rfl⟩ := ha
  exact ⟨p.1.val,p.1.property,p.2.val,p.2.property,rfl⟩

theorem join_rotation_le (u : CubeFiber K h) (S : ThroughSix u.val) :
    Subgroup.zpowers u.val ≤ fiberJoin S :=
  Subgroup.zpowers_le.mpr (fiber_join_contains u S S S.property.1)

theorem join_normalizes (u : CubeFiber K h) (S : ThroughSix u.val) :
    fiberJoin S ≤ subNormal (Subgroup.zpowers u.val) := by
  rw [fiber_join_eq u S,← normal_rotation u S]
  exact sup_le Subgroup.le_normalizer ((central_twos_le u S).trans
    (Subgroup.centralizer_le_normalizer _))

abbrev joinRotations (u : CubeFiber K h) (S : ThroughSix u.val) :=
  (Subgroup.zpowers u.val).subgroupOf (fiberJoin S)

instance joinRotationNormal (u : CubeFiber K h) (S : ThroughSix u.val) :
    (joinRotations u S).Normal :=
  Subgroup.normal_subgroupOf_of_le_normalizer (join_normalizes u S)

theorem join_square (u : CubeFiber K h) (S : ThroughSix u.val) (a : Effective H K)
    (ha : a ∈ fiberJoin S) : a^2 ∈ Subgroup.zpowers u.val := by
  obtain ⟨s,hs,c,hc,rfl⟩ := join_parts u S a ha
  have he : Commute s c := Subgroup.mem_centralizer_iff.mp hc.1 s hs
  rw [he.mul_pow,hc.2,mul_one]
  obtain ⟨z,hz⟩ := generated_six_surjective (cube_order u) S
  rw [← hz] at hs
  rcases (six_elements (cube_order u) z s).mp hs with rfl|rfl|rfl|hr
  · simp
  · exact Subgroup.pow_mem _ (Subgroup.mem_zpowers _) _
  · exact Subgroup.pow_mem _ (Subgroup.inv_mem _ (Subgroup.mem_zpowers _)) _
  · have ho := (reflection_inverts (cube_order u) z (y := s) hr).1
    rw [← ho,pow_orderOf_eq_one]
    exact Subgroup.one_mem _

theorem join_quotient_square (u : CubeFiber K h) (S : ThroughSix u.val)
    (a : ↥(fiberJoin S) ⧸ joinRotations u S) : a^2 = 1 := by
  obtain ⟨b,rfl⟩ := QuotientGroup.mk_surjective a
  change (QuotientGroup.mk' (joinRotations u S) b)^2 = _
  rw [← map_pow,QuotientGroup.mk'_apply,QuotientGroup.eq_one_iff]
  exact join_square u S b.val b.property

theorem join_quotient_abelian (u : CubeFiber K h) (S : ThroughSix u.val) :
    IsMulCommutative (↥(fiberJoin S) ⧸ joinRotations u S) := by
  have hi (a : ↥(fiberJoin S) ⧸ joinRotations u S) : a⁻¹ = a :=
    inv_eq_iff_mul_eq_one.mpr (by rw [← pow_two,join_quotient_square u S])
  apply isMulCommutative_iff.mpr
  intro a b
  exact (hi (a*b)).symm.trans (by rw [mul_inv_rev,hi,hi])

theorem join_quotient_order (u : CubeFiber K h) (S : ThroughSix u.val) :
    Nat.card (↥(fiberJoin S) ⧸ joinRotations u S) = if ringChar K = 2 then 2 else 8 := by
  have hr : Nat.card ↥(joinRotations u S) = 3 :=
    (Nat.card_congr (Subgroup.subgroupOfEquivOfLe (join_rotation_le u S)).toEquiv).trans
      ((Nat.card_zpowers _).trans (cube_order u))
  have he := Subgroup.card_eq_card_quotient_mul_card_subgroup (joinRotations u S)
  rw [hr,fiber_join_order u S] at he
  split at he <;> split <;> omega

#print axioms joinRotationNormal

#print axioms join_parts
#print axioms join_rotation_le
#print axioms join_normalizes
#print axioms join_square
#print axioms join_quotient_square
#print axioms join_quotient_abelian
#print axioms join_quotient_order

end Effective
end ChebyshevLocal
