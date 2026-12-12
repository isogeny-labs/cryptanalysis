import JoinMeetSigns

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h k : ThreeVertex H} {u : CubeFiber K h} {v : CubeFiber K k}
variable {S : ThroughSix u.val} {T : ThroughSix v.val}

theorem join_meet_two (S : ThroughSix u.val) (T : ThroughSix v.val)
    (hn : Subgroup.zpowers u.val ≠ Subgroup.zpowers v.val) (hc : ringChar K = 2) :
    diagMeet u S v T = ⊥ ∧
    Nat.card ↥(joinMeet S T) = if (jointInverters u v).Nonempty then 2 else 1 := by
  have hd : Nat.card ↥(diagMeet u S v T) = 1 := by rw [diag_meet_order,ite_eq_left hc]
  exact ⟨Subgroup.eq_bot_of_card_eq _ hd,by rw [join_meet_factor S T hn,hd,one_mul]⟩

theorem join_meet_odd (S : ThroughSix u.val) (T : ThroughSix v.val)
    (hn : Subgroup.zpowers u.val ≠ Subgroup.zpowers v.val) (hc : ringChar K ≠ 2) :
    Nat.card ↥(joinMeet S T) =
      if Subgroup.zpowers h.val = Subgroup.zpowers k.val then
        if (jointInverters u v).Nonempty then 8 else 4
      else if (jointInverters u v).Nonempty then 4 else 2 := by
  rw [join_meet_factor S T hn,diag_meet_order,ite_eq_right hc]
  split <;> split <;> rfl

theorem join_meet_three (S : ThroughSix u.val) (T : ThroughSix v.val)
    (hn : Subgroup.zpowers u.val ≠ Subgroup.zpowers v.val) (hc : ringChar K = 3) :
    Nat.card ↥(joinMeet S T) =
      if Subgroup.zpowers h.val = Subgroup.zpowers k.val then
        if (jointInverters u v).Nonempty then 8 else 4
      else if (jointInverters u v).Nonempty then 4 else 2 :=
  join_meet_odd S T hn (by omega)

theorem join_meet_diagonal_only (S : ThroughSix u.val) (T : ThroughSix v.val)
    (hn : Subgroup.zpowers u.val ≠ Subgroup.zpowers v.val) :
    joinMeet S T = diagMeet u S v T ↔ jointInverters u v = ∅ := by
  constructor
  · intro he
    apply Set.eq_empty_of_forall_notMem
    intro a ha
    obtain ⟨hm,hp⟩ := (joint_inverter_iff S T hn).mp ha
    rw [he] at hm
    exact hp (six_central_kernel u S a hm.1.1)
  · intro he
    apply SetLike.coe_injective
    rw [join_meet_union S T hn,he,Set.union_empty]

#print axioms join_meet_two
#print axioms join_meet_odd
#print axioms join_meet_three
#print axioms join_meet_diagonal_only

end Effective
end ChebyshevLocal
