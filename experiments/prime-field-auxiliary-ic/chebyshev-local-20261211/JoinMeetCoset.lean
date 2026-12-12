import JoinMeetInverters

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h k : ThreeVertex H} {u : CubeFiber K h} {v : CubeFiber K k}
variable {S : ThroughSix u.val} {T : ThroughSix v.val}

theorem equal_conj_cancel {G : Type*} [Group G] {x a b : G}
    (ha : a*x*a⁻¹ = x⁻¹) (hb : b*x*b⁻¹ = x⁻¹) :
    b⁻¹*a*x*(b⁻¹*a)⁻¹ = x := by
  calc
    _ = b⁻¹*(a*x*a⁻¹)*b := by simp [mul_assoc]
    _ = _ := by rw [ha,← hb]; simp [mul_assoc]

theorem join_meet_union (S : ThroughSix u.val) (T : ThroughSix v.val)
    (hn : Subgroup.zpowers u.val ≠ Subgroup.zpowers v.val) :
    (joinMeet S T : Set (Effective H K)) = (diagMeet u S v T : Set _) ∪ jointInverters u v := by
  ext a
  rw [Set.mem_union,joint_inverter_iff S T hn,← join_meet_diagonal S T hn]
  change a ∈ joinMeet S T ↔ (a ∈ joinMeet S T ∧ projection H K a = 1) ∨
    (a ∈ joinMeet S T ∧ projection H K a ≠ 1)
  tauto

theorem joint_coset (S : ThroughSix u.val) (T : ThroughSix v.val)
    (hn : Subgroup.zpowers u.val ≠ Subgroup.zpowers v.val)
    {z : Effective H K} (hz : z ∈ jointInverters u v) :
    jointInverters u v = (fun d => z*d) '' (diagMeet u S v T : Set _) := by
  obtain ⟨hm,hp⟩ := (joint_inverter_iff S T hn).mp hz
  ext a
  constructor
  · intro ha
    have hw := (joint_inverter_iff S T hn).mp ha
    have ht := (joinMeet S T).mul_mem ((joinMeet S T).inv_mem hm) hw.1
    have hs := join_meet_square hn ht
    exact ⟨z⁻¹*a,⟨commuting_join_two ht.1 hs (equal_conj_cancel ha.2.1 hz.2.1),
      commuting_join_two ht.2 hs (equal_conj_cancel ha.2.2 hz.2.2)⟩,mul_inv_cancel_left _ _⟩
  · rintro ⟨d,hd,rfl⟩
    refine (joint_inverter_iff S T hn).mpr ⟨(joinMeet S T).mul_mem hm (diag_meet_le u S v T hd),?_⟩
    rwa [map_mul,six_central_kernel u S d hd.1.1,mul_one]

theorem diag_meet_finite (u : CubeFiber K h) (S : ThroughSix u.val)
    (v : CubeFiber K k) (T : ThroughSix v.val) : Finite ↥(diagMeet u S v T) := by
  let _ := twos_finite u S
  have hl : diagMeet u S v T ≤ centralTwos u S := inf_le_left
  exact Finite.of_injective (Subgroup.inclusion hl) (Subgroup.inclusion_injective hl)

theorem join_meet_factor (S : ThroughSix u.val) (T : ThroughSix v.val)
    (hn : Subgroup.zpowers u.val ≠ Subgroup.zpowers v.val) :
    Nat.card ↥(joinMeet S T) = Nat.card ↥(diagMeet u S v T) *
      (if (jointInverters u v).Nonempty then 2 else 1) := by
  let D : Set (Effective H K) := diagMeet u S v T
  have hf : D.Finite := diag_meet_finite u S v T
  have hd : Disjoint D (jointInverters u v) := by
    apply Set.disjoint_left.mpr
    exact fun a ha hz => inverter_projection_ne u hz.2.1 (six_central_kernel u S a ha.1.1)
  change (joinMeet S T : Set (Effective H K)).ncard = D.ncard * _
  rw [join_meet_union S T hn]
  split
  next he =>
    obtain ⟨z,hz⟩ := he
    have ht := joint_coset S T hn hz
    have hi : Function.Injective (fun d => z*d) := fun _ _ => mul_left_cancel
    rw [Set.ncard_union_eq hd hf (by rw [ht]; exact hf.image _),ht,
      Set.ncard_image_of_injective _ hi,mul_two]
  next he =>
    rw [Set.not_nonempty_iff_eq_empty.mp he,Set.union_empty,mul_one]

#print axioms equal_conj_cancel
#print axioms join_meet_union
#print axioms joint_coset
#print axioms diag_meet_finite
#print axioms join_meet_factor

end Effective
end ChebyshevLocal
