import LiftNeighbors

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

abbrev LiftNonneighbors (x : OrientedLift K h) :=
  {y : OrientedLift K h // y ≠ x ∧ ¬ (jointInverters x.val y.val).Nonempty}

theorem excluded_card {α : Type*} [Finite α] (a : α) :
    Nat.card {b : α // b ≠ a} = Nat.card α - 1 := by
  let := Fintype.ofFinite α
  rw [Nat.card_eq_fintype_card,Nat.card_eq_fintype_card,
    Fintype.card_subtype_compl (fun b => b = a),Fintype.card_subtype_eq]

variable [Fintype K]

theorem lift_count (K : Type*) [Field K] [Fintype K] (hc : IsConj h.val h.val⁻¹) :
    Nat.card (OrientedLift K h) = (Fintype.card K - 1)^2 := by
  rw [Nat.card_congr (liftChart K hc),Nat.card_prod,Nat.card_eq_fintype_card,
    Fintype.card_units,pow_two]

theorem lift_degree (x : OrientedLift K h) :
    Nat.card (LiftNeighbors x) = 3 * ((Fintype.card K - 1) - 1) := by
  rw [Nat.card_congr (neighborChart x),← Nat.card_congr
    (Equiv.ofBijective _ (neighbor_bijective (liftPair x))),Nat.card_sum,Nat.card_sum]
  unfold OtherUnit
  rw [excluded_card,excluded_card,Nat.card_eq_fintype_card,Fintype.card_units]
  omega

theorem lift_partition (x : OrientedLift K h) :
    Nat.card (LiftNeighbors x) + Nat.card (LiftNonneighbors x) =
      Nat.card (OrientedLift K h) - 1 := by
  let : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  let p := fun y : OrientedLift K h => y ≠ x
  let q := fun y : OrientedLift K h => (jointInverters x.val y.val).Nonempty
  have he := Nat.card_congr (Equiv.sumCompl (fun y : Subtype p => q y.val))
  rw [Nat.card_sum,Nat.card_congr (Equiv.subtypeSubtypeEquivSubtypeInter p q),
    Nat.card_congr (Equiv.subtypeSubtypeEquivSubtypeInter p (fun y => ¬q y)),
    excluded_card] at he
  exact he

theorem lift_nonneighbors (x : OrientedLift K h) :
    Nat.card (LiftNonneighbors x) =
      ((Fintype.card K - 1) - 1) * ((Fintype.card K - 1) - 2) := by
  have hp := lift_partition x
  rw [lift_count K ((six_exists x.val).mp x.property).1,lift_degree] at hp
  have ht : 0 < Fintype.card K - 1 := Nat.sub_pos_of_lt Fintype.one_lt_card
  generalize Fintype.card K - 1 = t at hp ht ⊢
  match t with
  | 0 => omega
  | 1 => simp at hp ⊢; exact hp
  | u+2 =>
    rw [Nat.add_sub_cancel,show u+2-1 = u+1 by omega] at *
    have he : (u+2)^2 = 3*(u+1)+(u+1)*u+1 := by ring
    omega

#print axioms excluded_card
#print axioms lift_count
#print axioms lift_degree
#print axioms lift_partition
#print axioms lift_nonneighbors

end Effective
end ChebyshevLocal
