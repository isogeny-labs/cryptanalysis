import QuotientWalks

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {R : OrientedLift K h → OrientedLift K h → Prop}
variable {D S : Subgroup Kˣ} {U V : Subgroup ↥(productTriples K)}
variable {x x' y y' : OrientedLift K h} {i : Fin 3}
variable (hc : IsConj h.val h.val⁻¹)

variable {g : ℕ}

variable [Fintype K]

abbrev MiddleVertex (x y : OrientedLift K h) := {z // JoinEdge x z ∧ JoinEdge z y}

omit [Fintype K] in
theorem reverse_join : JoinEdge x y ↔ JoinEdge y x := by
  rw [edge_match,edge_match]
  exact and_congr ne_comm (exists_congr fun _ => eq_comm)

omit [Fintype K] in
theorem middle_count (x y : OrientedLift K h) :
    Nat.card (MiddleVertex x y) = Nat.card (CommonNeighbors x y) := by
  apply Nat.card_congr
  apply Equiv.subtypeEquivRight
  intro z
  rw [reverse_join (x := z) (y := y),JoinEdge,JoinEdge,ne_comm (a := x),ne_comm (a := y)]
  exact and_and_and_comm.trans and_assoc

theorem two_step_vertex (x y : OrientedLift K h) :
    Nat.card (MiddleVertex x y) + 6 * (if JoinEdge x y then 1 else 0) +
        6 * (if x = y then 1 else 0) =
      3 * (Fintype.card K - 1 - 1) * (if x = y then 1 else 0) +
        (Fintype.card K - 1) * (if JoinEdge x y then 1 else 0) + 6 := by
  rw [middle_count]
  by_cases he : x = y
  · subst y
    have hc : Nat.card (CommonNeighbors x x) = Nat.card (LiftNeighbors x) := by
      apply Nat.card_congr
      exact Equiv.subtypeEquivRight fun z => by simp only [and_self,and_self_left]
    have hn : ¬ JoinEdge x x := fun e => e.1 rfl
    simp only [hc,lift_degree,hn,ite_false,ite_true,mul_zero,mul_one,add_zero]
  by_cases ha : (jointInverters x.val y.val).Nonempty
  · rw [(adjacent_neighbors he ha).1,ite_eq_left (show JoinEdge x y from ⟨he,ha⟩),
      ite_eq_right he]
    omega
  · have hn : ¬ JoinEdge x y := fun e => ha e.2
    rw [(nonadjacent_neighbors ha).2,ite_eq_right hn,ite_eq_right he]
    omega

abbrev BlockMembers (b : TargetBlock h U) := {y // blockRelation h U y b.out}

def exchangeSteps (x : OrientedLift K h) (b : TargetBlock h U) :
    (Σ y : BlockMembers b, MiddleVertex x y.val) ≃
    (Σ z : {z // JoinEdge x z}, {y : OrientedLift K h // blockRelation h U y b.out ∧ JoinEdge z.val y}) where
  toFun p := ⟨⟨p.2.val,p.2.property.1⟩,⟨p.1.val,p.1.property,p.2.property.2⟩⟩
  invFun p := ⟨⟨p.2.val,p.2.property.1⟩,⟨p.1.val,p.1.property,p.2.property.2⟩⟩
  left_inv _ := rfl
  right_inv _ := rfl

include hc in
theorem two_step_sum (hr : CoordinateRule U D S) (x : OrientedLift K h) (b : TargetBlock h U)
    [Fintype (BlockMembers b)] :
    ∑ y : BlockMembers b, Nat.card (MiddleVertex x y.val) =
      walkPower U 2 (targetOf U x) b := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  let _ := Fintype.ofFinite {z // JoinEdge x z}
  have he := Nat.card_congr (exchangeSteps x b)
  rw [Nat.card_sigma,Nat.card_sigma] at he
  rw [he,walkPower]
  have ht (z : OrientedLift K h) : rowDegree z b = walkPower U 1 (targetOf U z) b := by
    rw [walkPower_one]
    have hw := weight_representatives hc hr z b.out
    rw [show targetOf U b.out = b from Quotient.out_eq b] at hw
    exact hw.symm
  change (∑ z : {z // JoinEdge x z}, rowDegree z.val b) = _
  simp only [ht]
  rw [sum_by_block x (fun c => walkPower U 1 c b)]
  apply sum_congr rfl
  intro c _
  have hw := weight_representatives hc hr x c.out
  rw [show targetOf U c.out = c from Quotient.out_eq c] at hw
  rw [hw]
  rfl

#print axioms reverse_join
#print axioms middle_count
#print axioms two_step_vertex
#print axioms two_step_sum

end Effective
end ChebyshevLocal
