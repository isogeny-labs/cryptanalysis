import LiftDegrees

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

def orientedJoin (x : OrientedLift K h) := fiberJoin x.property.some

theorem oriented_join_eq (x : OrientedLift K h) (S : ThroughSix x.val.val) :
    orientedJoin x = fiberJoin S := join_same x.val _ _

theorem oriented_rotation_ne {x y : OrientedLift K h} (hne : x ≠ y) :
    Subgroup.zpowers x.val.val ≠ Subgroup.zpowers y.val.val := by
  intro he
  have hm := Subgroup.mem_zpowers x.val.val
  rw [he] at hm
  have hn : x.val.val ≠ 1 := by
    intro hx
    exact h.property.2 (by rw [← x.val.property.1,hx,map_one])
  rcases three_generators (cube_order y.val) hn hm with ht|ht
  · exact hne (Subtype.ext (Subtype.ext ht))
  · have hp := congrArg (projection H K) ht
    rw [map_inv,x.val.property.1,y.val.property.1] at hp
    exact three_not_self (third_order_vertex h) hp

theorem oriented_squares (x : OrientedLift K h) :
    subgroupSquares (orientedJoin x) = (Subgroup.zpowers x.val.val : Set (Effective H K)) :=
  interval_squares (u := x.val) (S := x.property.some)
    ⟨join_rotation_le x.val x.property.some,le_rfl⟩

theorem oriented_injective : Function.Injective (orientedJoin (h := h) (K := K)) := by
  intro x y he
  by_contra hn
  apply oriented_rotation_ne hn
  apply SetLike.coe_injective
  rw [← oriented_squares,← oriented_squares,he]

theorem orient_join {k : ThreeVertex H} (u : CubeFiber K k) (S : ThroughSix u.val)
    (he : Subgroup.zpowers h.val = Subgroup.zpowers k.val) :
    ∃! x : OrientedLift K h, orientedJoin x = fiberJoin S := by
  suffices ∃ x : OrientedLift K h, orientedJoin x = fiberJoin S by
    obtain ⟨x,hx⟩ := this
    exact ⟨x,hx,fun _ hy => oriented_injective (hy.trans hx.symm)⟩
  have hm := Subgroup.mem_zpowers k.val
  rw [← he] at hm
  rcases three_generators (third_order_vertex h) k.property.2 hm with ht|ht
  · have hk : k = h := Subtype.ext ht
    subst k
    exact ⟨⟨u,⟨S⟩⟩,oriented_join_eq (K := K) (h := h) ⟨u,⟨S⟩⟩ S⟩
  · let v : CubeFiber K h := ⟨u.val⁻¹,by rw [map_inv,u.property.1,ht,inv_inv],
      by rw [inv_pow,u.property.2,inv_one]⟩
    let T : ThroughSix v.val := ⟨S.val,S.val.inv_mem S.property.1,S.property.2⟩
    refine ⟨⟨v,⟨T⟩⟩,(oriented_join_eq (K := K) (h := h) ⟨v,⟨T⟩⟩ T).trans ?_⟩
    rw [fiber_join_eq v T,fiber_join_eq u S]
    rfl

theorem oriented_intersection {x y : OrientedLift K h} (hne : x ≠ y) :
    Nat.card ↥(orientedJoin x ⊓ orientedJoin y) =
      (if ringChar K = 2 then 1 else 4) *
      (if shareCoord (liftPair x) (liftPair y) then 2 else 1) := by
  change Nat.card ↥(joinMeet x.property.some y.property.some) = _
  rw [join_meet_factor _ _ (oriented_rotation_ne hne),diag_meet_order,← lift_adjacency]
  simp

theorem oriented_three {x y : OrientedLift K h} (hne : x ≠ y) (hc : ringChar K = 3) :
    Nat.card ↥(orientedJoin x ⊓ orientedJoin y) =
      if shareCoord (liftPair x) (liftPair y) then 8 else 4 := by
  rw [oriented_intersection hne,hc,ite_eq_right (by decide : (3 : ℕ) ≠ 2)]
  split <;> rfl

theorem oriented_two {x y : OrientedLift K h} (hne : x ≠ y) (hc : ringChar K = 2) :
    Nat.card ↥(orientedJoin x ⊓ orientedJoin y) =
      if shareCoord (liftPair x) (liftPair y) then 2 else 1 := by
  rw [oriented_intersection hne,ite_eq_left hc,one_mul]

#print axioms oriented_join_eq
#print axioms oriented_rotation_ne
#print axioms oriented_squares
#print axioms oriented_injective
#print axioms orient_join
#print axioms oriented_intersection
#print axioms oriented_three
#print axioms oriented_two

end Effective
end ChebyshevLocal
