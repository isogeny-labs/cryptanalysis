import CliqueTotals

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {x y z w : OrientedLift K h}
variable {i j k : Fin 3}

variable {A B : Set (OrientedLift K h)}

variable [Fintype K]

theorem clique_counts_four (hc : IsConj h.val h.val⁻¹) (hq : Fintype.card K = 4) :
    Nat.card (MaximalSets K h) = 27 ∧ Nat.card (MaximumSets K h) = 27 := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  have h2 : ringChar K = 2 := by
    by_contra hn
    let x := (liftChart K hc).symm (1,1)
    exact no_four_over_four hq (block_exceptional x hn)
  have he : Nat.card (MaximumSets K h) = Nat.card (LineSets K h) + Nat.card (RigidSets K h) :=
    split_types _ _ _ (fun _ => maximum_four hc hq) (fun _ hl hr => rigid_not_line hr hl)
  constructor
  · have hm := maximal_total K hc hq.ge
    dsimp only at hm
    rw [hm,sign_card_all,h2,hq]
    decide
  · rw [he,line_count_distinct K hc (by omega),rigid_count K hc,sign_card_all,h2,hq]
    decide

theorem clique_counts_five (hc : IsConj h.val h.val⁻¹) (hq : Fintype.card K = 5) :
    Nat.card (MaximalSets K h) = 48 ∧ Nat.card (MaximumSets K h) = 16 := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  obtain ⟨_,_,_,_,_,hf,_⟩ := five_tie hc hq
  have h2 := (sign_clique_iff.mp hf).1
  have he : Nat.card (MaximumSets K h) = Nat.card (LineSets K h) + Nat.card (ExceptionalSets K h) :=
    split_types _ _ _ (fun _ => maximum_five hc hq) (fun _ hl hs => exceptional_not_line hs hl)
  constructor
  · have hm := maximal_total K hc (by omega)
    dsimp only at hm
    rw [hm,sign_card_all,ite_eq_right h2,ite_eq_right h2,hq]
    decide
  · rw [he,line_count_distinct K hc (by omega),exceptional_count K hc,ite_eq_right h2,hq]
    decide

theorem maximum_total (K : Type*) [Field K] [Fintype K] (hc : IsConj h.val h.val⁻¹) :
    Nat.card (MaximumSets K h) =
      if Fintype.card K ≤ 3 then 1 else if Fintype.card K = 4 then 27
      else if Fintype.card K = 5 then 16 else 3*(Fintype.card K - 1) := by
  split
  next hq => exact (small_clique_counts hq h).2
  split
  next hq => exact (clique_counts_four hc hq).2
  split
  next hq => exact (clique_counts_five hc hq).2
  exact maximum_total_large hc (by omega)

#print axioms clique_counts_four
#print axioms clique_counts_five
#print axioms maximum_total

end Effective
end ChebyshevLocal
