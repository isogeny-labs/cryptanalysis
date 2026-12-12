import TwoStepPaths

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

omit [Fintype K] in
theorem member_edges (x : OrientedLift K h) (b : TargetBlock h U)
    [Fintype (BlockMembers b)] :
    (∑ y : BlockMembers b, if JoinEdge x y.val then 1 else 0) = rowDegree x b := by
  have he : Nat.card {y : BlockMembers b // JoinEdge x y.val} = rowDegree x b :=
    Nat.card_congr (Equiv.subtypeSubtypeEquivSubtypeInter
      (fun y => blockRelation h U y b.out) (JoinEdge x))
  rw [← he,Nat.card_eq_fintype_card,Fintype.card_subtype,sum_boole,Nat.cast_id]

omit [Fintype K] in
theorem member_delta (x : OrientedLift K h) (b : TargetBlock h U)
    [Fintype (BlockMembers b)] :
    (∑ y : BlockMembers b, if x = y.val then 1 else 0) =
      if targetOf U x = b then 1 else 0 := by
  by_cases he : targetOf U x = b
  · let w : BlockMembers b := ⟨x,(target_eq b).mp he⟩
    rw [ite_eq_left he,sum_eq_single w]
    · exact ite_eq_left (show x = w.val from rfl)
    · intro y _ hn
      exact ite_eq_right (fun e => hn (Subtype.ext (Eq.symm e)))
    · simp
  · rw [ite_eq_right he]
    apply sum_eq_zero
    intro y _
    exact ite_eq_right (fun e : x = y.val => he ((target_eq b).mpr (e.symm ▸ y.property)))

include hc in
theorem quotient_square (hr : CoordinateRule U D S) (a b : TargetBlock h U) :
    walkPower U 2 a b + 6 * quotientWeight a b + 6 * (if a = b then 1 else 0) =
      3 * (Fintype.card K - 1 - 1) * (if a = b then 1 else 0) +
        (Fintype.card K - 1) * quotientWeight a b + 6 * Nat.card U := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  let _ := Fintype.ofFinite (BlockMembers b)
  have he := sum_congr (s₁ := (univ : Finset (BlockMembers b))) rfl
    (fun y _ => two_step_vertex a.out y.val)
  have hm : Fintype.card (BlockMembers b) = Nat.card U :=
    (Nat.card_eq_fintype_card.symm.trans (class_size_block hc U b.out))
  simp only [sum_add_distrib,← mul_sum,two_step_sum hc hr,member_edges,member_delta,
    sum_const,card_univ,smul_eq_mul,hm,show targetOf U a.out = a from Quotient.out_eq a] at he
  rw [mul_comm (Nat.card U) 6] at he
  exact he

#print axioms member_edges
#print axioms member_delta
#print axioms quotient_square

end Effective
end ChebyshevLocal
