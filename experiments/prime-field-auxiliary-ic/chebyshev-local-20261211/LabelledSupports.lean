import JointStabilizers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def labellings : Fin 11 → ℕ := ![1,6,12,3,4,4,12,12,3,6,1]

abbrev MasksOf (n : Fin 11) := {w : Pattern6 // shape w = n}

set_option maxHeartbeats 5000000 in
theorem labelled_count (n : Fin 11) : Nat.card (MasksOf n) = labellings n := by
  rw [Nat.card_eq_fintype_card,Fintype.card_subtype]
  revert n; decide +kernel

theorem tuple_mask (w : Pattern6) : tuple6 (edgeMask w) = w := rfl

theorem move_injective (s : FourPerm) : Function.Injective (moveBits (edgeIndex s)) := by
  have hi (w : Pattern6) : moveBits (edgeIndex s⁻¹) (moveBits (edgeIndex s) w) = w := by
    have he (p : Six Bool) : edgeMask (tuple6 p) = p := by
      funext i; fin_cases i <;> rfl
    have hp : (edgeMask w ∘ edgeIndex s) ∘ edgeIndex s⁻¹ = edgeMask w := by
      funext i
      simp only [Function.comp_apply,← edgeIndex_mul,mul_inv_cancel]
      fin_cases i <;> rfl
    rw [moveBits,moveBits,he,hp,tuple_mask]
  exact Function.LeftInverse.injective hi

def relabelling (s : FourPerm) : Six K ≃ Six K where
  toFun := permSix s
  invFun := permSix s⁻¹
  left_inv q := by rw [permSix_mul,mul_inv_cancel,permSix_one]
  right_inv q := by rw [permSix_mul,inv_mul_cancel,permSix_one]

theorem joint_size_congr {q r : Six K} (h : jointClass q = jointClass r) :
    jointSize q = jointSize r := by
  apply Nat.card_congr
  apply Equiv.subtypeEquivRight
  intro v
  rw [← joint_eq,← joint_eq,h]

variable [DecidableEq K]

abbrev OnMask (q : Six K) (w : Pattern6) :=
  {r : Six K // jointOrbit q r ∧ vectorBits r = w}

theorem move_mask (s : FourPerm) (q : Six K) (w : Pattern6) :
    Nat.card (OnMask q w) = Nat.card (OnMask q (moveBits (edgeIndex s) w)) := by
  apply Nat.card_congr
  refine Equiv.subtypeEquiv (relabelling s) ?_
  intro r
  change _ ↔ jointOrbit q (permSix s r) ∧ vectorBits (permSix s r) = _
  rw [← joint_eq,← joint_eq,← perm_class,bits_perm,(move_injective s).eq_iff]

def targetMask (q : Six K) (r : {r : Six K // jointOrbit q r}) : MasksOf (vectorShape q) :=
  ⟨vectorBits r.val,(class_shape_eq ((joint_eq _ _).mpr r.property)).symm⟩

theorem target_fiber (q : Six K) (w : MasksOf (vectorShape q)) :
    Nat.card {r // targetMask q r = w} =
      Nat.card (OnMask q (graphBits (vectorShape q))) := by
  obtain ⟨s,h⟩ := normalize_graph w.val
  rw [w.property] at h
  rw [← h,← move_mask]
  apply Nat.card_congr
  refine (Equiv.subtypeEquivRight ?_).trans
    (Equiv.subtypeSubtypeEquivSubtypeInter (jointOrbit q) (fun r => vectorBits r = w.val))
  intro r
  exact Subtype.ext_iff

theorem split_support [Fintype K] (q : Six K) :
    jointSize q = labellings (vectorShape q) *
      Nat.card (OnMask q (graphBits (vectorShape q))) := by
  rw [← labelled_count]
  exact card_fibers (targetMask q) _ (target_fiber q)

#print axioms labelled_count
#print axioms tuple_mask
#print axioms move_injective
#print axioms joint_size_congr
#print axioms move_mask
#print axioms target_fiber
#print axioms split_support

end ChebyshevLocal
