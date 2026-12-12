import SixIntersections

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} [Fintype K]

theorem lift_central_order (u : CubeFiber K h) :
    centralOrder u.val = 3*(Fintype.card K-1)^2 := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  have hp : 0 < conjSize u.val :=
    Nat.card_pos_iff.mpr ⟨⟨toConjugate u.val 1⟩,inferInstance⟩
  apply Nat.eq_of_mul_eq_mul_left hp
  rw [class_product,effective_order,cube_class_size u,← class_product h.val,three_central_order]
  ring

theorem through_normalizer (u : CubeFiber K h) (S : ThroughSix u.val) :
    Nat.card (Subgroup.normalizer (S.val : Set (Effective H K))) =
      6*(Fintype.card K-1)^2 := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  have hm : Nat.card (sixMeeting u.val S.val) = 2 :=
    six_meeting_count (cube_order u) (intoFamily S)
  rw [card_fibers (normalizerImage u S) _ (normalizer_fiber u S),hm,lift_central_order u]
  ring

theorem family_normalizer (u : CubeFiber K h) (S : SixFamily u.val) :
    Nat.card (Subgroup.normalizer (S.val : Set (Effective H K))) =
      6*(Fintype.card K-1)^2 := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  obtain ⟨T,ht⟩ := family_through S
  have hp : 0 < Nat.card (subgroupClass S.val) :=
    Nat.card_pos_iff.mpr ⟨⟨⟨S.val,subgroup_mem_class _⟩⟩,inferInstance⟩
  apply Nat.eq_of_mul_eq_mul_left hp
  rw [sub_class_product,← ht,← through_normalizer u T,sub_class_product]

theorem six_class_double (u : CubeFiber K h) (S : SixFamily u.val) :
    2 * Nat.card (subgroupClass S.val) = conjSize h.val * (Fintype.card K-1)^2 := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  have hp : 0 < centralOrder u.val := Nat.card_pos
  apply Nat.eq_of_mul_eq_mul_right hp
  rw [← cube_class_size u,class_product,← sub_class_product S.val,family_normalizer u S,
    lift_central_order u]
  ring

theorem six_class_size (u : CubeFiber K h) (C : SixClasses u.val) :
    Nat.card C.val = conjSize h.val * (Fintype.card K-1)^2 / 2 := by
  obtain ⟨_,S,rfl⟩ := C
  exact Nat.eq_div_of_mul_eq_left (by decide : 2 ≠ 0) ((mul_comm _ 2).trans (six_class_double u S))

#print axioms lift_central_order
#print axioms through_normalizer
#print axioms family_normalizer
#print axioms six_class_double
#print axioms six_class_size

end Effective
end ChebyshevLocal
