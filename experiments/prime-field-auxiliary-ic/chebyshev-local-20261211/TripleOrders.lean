import TripleInverters

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

variable {x y z : OrientedLift K h}

abbrev tripleMeet (x y z : OrientedLift K h) :=
  orientedJoin x ⊓ orientedJoin y ⊓ orientedJoin z

abbrev orientedTwos (x : OrientedLift K h) := centralTwos x.val x.property.some

theorem oriented_union (hne : x ≠ y) :
    (↑(orientedJoin x ⊓ orientedJoin y) : Set (Effective H K)) =
      (orientedTwos x : Set _) ∪ jointInverters x.val y.val := by
  have he := join_meet_union x.property.some y.property.some (oriented_rotation_ne hne)
  rw [diagMeet,← same_projected_twos x.val x.property.some y.val y.property.some rfl,
    inf_idem] at he
  exact he

theorem triple_union (hxy : x ≠ y) (hxz : x ≠ z) :
    (tripleMeet x y z : Set (Effective H K)) =
      (orientedTwos x : Set _) ∪ tripleInverters x y z := by
  have he : tripleMeet x y z = (orientedJoin x ⊓ orientedJoin y) ⊓
      (orientedJoin x ⊓ orientedJoin z) := by
    unfold tripleMeet
    rw [← inf_assoc,inf_eq_left.mpr (inf_le_left : orientedJoin x ⊓ orientedJoin y ≤ orientedJoin x)]
  rw [he,Subgroup.coe_inf,oriented_union hxy,oriented_union hxz]
  ext a
  simp only [tripleInverters,Set.mem_inter_iff,Set.mem_union]
  tauto

theorem triple_subgroup (hxy : x ≠ y) (hxz : x ≠ z) :
    tripleMeet x y z = if aligned x y z then orientedJoin x ⊓ orientedJoin y
      else orientedTwos x := by
  apply SetLike.coe_injective
  rw [triple_union hxy hxz]
  split
  next ha => rw [triple_all_inverters hxy ha,oriented_union hxy]
  next ha =>
    rw [Set.not_nonempty_iff_eq_empty.mp (mt (triple_inversion x y z).mp ha),Set.union_empty]

theorem triple_order (hxy : x ≠ y) (hxz : x ≠ z) :
    Nat.card ↥(tripleMeet x y z) =
      (if ringChar K = 2 then 1 else 4) * (if aligned x y z then 2 else 1) := by
  rw [triple_subgroup hxy hxz]
  by_cases ha : aligned x y z
  · have he := (lift_adjacency x y).mp (Set.Nonempty.mono Set.inter_subset_left
      ((triple_inversion x y z).mpr ha))
    rw [ite_eq_left ha,oriented_intersection hxy,ite_eq_left he,ite_eq_left ha]
  · rw [ite_eq_right ha,ite_eq_right ha,mul_one]
    exact central_twos_card _ _

theorem triple_two (hxy : x ≠ y) (hxz : x ≠ z) (hc : ringChar K = 2) :
    Nat.card ↥(tripleMeet x y z) = if aligned x y z then 2 else 1 := by
  rw [triple_order hxy hxz,ite_eq_left hc,one_mul]

theorem triple_three (hxy : x ≠ y) (hxz : x ≠ z) (hc : ringChar K = 3) :
    Nat.card ↥(tripleMeet x y z) = if aligned x y z then 8 else 4 := by
  rw [triple_order hxy hxz,ite_eq_right (by omega : ringChar K ≠ 2)]
  split <;> rfl

#print axioms oriented_union
#print axioms triple_union
#print axioms triple_subgroup
#print axioms triple_order
#print axioms triple_two
#print axioms triple_three

end Effective
end ChebyshevLocal
