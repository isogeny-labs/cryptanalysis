import JoinMeetSquares

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h k : ThreeVertex H} {u : CubeFiber K h} {v : CubeFiber K k}
variable {S : ThroughSix u.val} {T : ThroughSix v.val}

variable {a : Effective H K}

theorem commuting_join_two (ha : a ∈ fiberJoin S) (hp : a^2 = 1)
    (he : a*u.val*a⁻¹ = u.val) : a ∈ centralTwos u S := by
  obtain ⟨s,hs,c,hc,rfl⟩ := join_parts u S a ha
  have hz : Commute s c := Subgroup.mem_centralizer_iff.mp hc.1 _ hs
  rw [hz.mul_pow,hc.2,mul_one] at hp
  have ht := Subgroup.mem_centralizer_iff.mp hc.1 _ S.property.1
  have hw := mul_inv_eq_iff_eq_mul.mp he
  rw [mul_assoc,← ht,← mul_assoc,← mul_assoc,mul_right_cancel_iff] at hw
  have hr := rotation_of_commuting (cube_order u) S s hs hw
  rw [order_three_two (cube_order u) hr hp,one_mul]
  exact hc

theorem join_two_cases (ha : a ∈ fiberJoin S) (hp : a^2 = 1) :
    a ∈ centralTwos u S ∨ a*u.val*a⁻¹ = u.val⁻¹ := by
  rcases (normal_rotation_iff (cube_order u) a).mp (join_normalizes u S ha) with he|he
  · exact Or.inl (commuting_join_two ha hp he)
  · exact Or.inr he

theorem inverter_projection_ne (u : CubeFiber K h) (hz : a*u.val*a⁻¹ = u.val⁻¹) :
    projection H K a ≠ 1 := by
  intro he
  have ht := congrArg (projection H K) hz
  rw [map_mul,map_mul,map_inv,map_inv,u.property.1,he,one_mul,inv_one,mul_one] at ht
  exact three_not_self (orderOf_eq_prime h.property.1 h.property.2) ht

theorem join_meet_diagonal (S : ThroughSix u.val) (T : ThroughSix v.val)
    (hn : Subgroup.zpowers u.val ≠ Subgroup.zpowers v.val) :
    joinMeet S T ⊓ (projection H K).ker = diagMeet u S v T := by
  apply le_antisymm
  · rintro a ⟨ha,he⟩
    have hp := join_meet_square hn ha
    exact ⟨(join_two_cases ha.1 hp).resolve_right (fun hz => inverter_projection_ne u hz he),
      (join_two_cases ha.2 hp).resolve_right (fun hz => inverter_projection_ne v hz he)⟩
  · exact le_inf (diag_meet_le u S v T) (fun a ha => six_central_kernel u S a ha.1.1)

def jointInverters (u : CubeFiber K h) (v : CubeFiber K k) : Set (Effective H K) :=
  {z | orderOf z = 2 ∧ z*u.val*z⁻¹ = u.val⁻¹ ∧ z*v.val*z⁻¹ = v.val⁻¹}

theorem joint_inverter_iff (S : ThroughSix u.val) (T : ThroughSix v.val)
    (hn : Subgroup.zpowers u.val ≠ Subgroup.zpowers v.val) :
    a ∈ jointInverters u v ↔ a ∈ joinMeet S T ∧ projection H K a ≠ 1 := by
  constructor
  · rintro ⟨ho,hx,hy⟩
    exact ⟨⟨fiber_join_contains u S (generatedSix (cube_order u) ⟨a,ho,hx⟩) (six_members _ _).2,
      fiber_join_contains v T (generatedSix (cube_order v) ⟨a,ho,hy⟩) (six_members _ _).2⟩,
      inverter_projection_ne u hx⟩
  · rintro ⟨ha,he⟩
    have hp := join_meet_square hn ha
    exact ⟨orderOf_eq_prime hp (fun e => he (by rw [e,map_one])),
      (join_two_cases ha.1 hp).resolve_left (fun hc => he (six_central_kernel u S a hc.1)),
      (join_two_cases ha.2 hp).resolve_left (fun hc => he (six_central_kernel v T a hc.1))⟩

#print axioms commuting_join_two
#print axioms join_two_cases
#print axioms inverter_projection_ne
#print axioms join_meet_diagonal
#print axioms joint_inverter_iff

end Effective
end ChebyshevLocal
