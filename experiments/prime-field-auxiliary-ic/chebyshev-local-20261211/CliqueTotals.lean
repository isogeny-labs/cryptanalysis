import CoordinateLineCounts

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

abbrev MaximalSets (K : Type*) [Field K] (h : ThreeVertex H) :=
  {A : Set (OrientedLift K h) // Maximal JoinClique A}

abbrev MaximumSets (K : Type*) [Field K] (h : ThreeVertex H) :=
  {A : Set (OrientedLift K h) // MaximumJoinClique A}

theorem split_types {α : Type*} [Finite α] (P Q R : α → Prop)
    (he : ∀ a, P a ↔ Q a ∨ R a) (hd : ∀ a, Q a → R a → False) :
    Nat.card (Subtype P) = Nat.card (Subtype Q) + Nat.card (Subtype R) := by
  have hh : Disjoint {a | Q a} {a | R a} := Set.disjoint_left.mpr hd
  have e : Subtype P ≃ ↥({a | Q a} ∪ {a | R a}) := Equiv.subtypeEquivRight he
  rw [Nat.card_congr (e.trans (Equiv.Set.union hh)),Nat.card_sum]
  rfl

variable [Fintype K]

theorem maximal_total (K : Type*) [Field K] [Fintype K] (hc : IsConj h.val h.val⁻¹)
    (hq : 4 ≤ Fintype.card K) :
    let t := Fintype.card K - 1
    Nat.card (MaximalSets K h) =
      3*t + t^2 * (t - Nat.card (Signs K)) + (if ringChar K = 2 then 0 else t^2 / 4) := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  let both := fun A : Set (OrientedLift K h) => FullLine A ∨ RigidTriangle A
  have he : Nat.card (MaximalSets K h) = Nat.card (Subtype both) + Nat.card (ExceptionalSets K h) :=
    split_types _ both _ (fun _ => (maximal_join_iff hc hq).trans or_assoc.symm)
      (fun _ ha hf => ha.elim (exceptional_not_line hf) (exceptional_not_rigid hf))
  have ht : Nat.card (Subtype both) = Nat.card (LineSets K h) + Nat.card (RigidSets K h) :=
    split_types both _ _ (fun _ => Iff.rfl) (fun _ hl hr => rigid_not_line hr hl)
  rw [he,ht,line_count_distinct K hc (by omega),rigid_count K hc,exceptional_count K hc]

theorem small_clique_counts (hq : Fintype.card K ≤ 3) (h : ThreeVertex H) :
    Nat.card (MaximalSets K h) = 1 ∧ Nat.card (MaximumSets K h) = 1 := by
  have one : Nat.card {A : Set (OrientedLift K h) // A = Set.univ} = 1 :=
    Nat.card_eq_one_iff_unique.mpr
      ⟨⟨fun a b => Subtype.ext (a.property.trans b.property.symm)⟩,⟨⟨_,rfl⟩⟩⟩
  exact ⟨(Nat.card_congr (Equiv.subtypeEquivRight (fun _ => small_maximal hq))).trans one,
    (Nat.card_congr (Equiv.subtypeEquivRight (fun _ => small_maximum hq))).trans one⟩

theorem maximum_total_large (hc : IsConj h.val h.val⁻¹) (hq : 5 < Fintype.card K) :
    Nat.card (MaximumSets K h) = 3 * (Fintype.card K - 1) := by
  have e : MaximumSets K h ≃ LineSets K h :=
    Equiv.subtypeEquivRight (fun _ => maximum_above_five hc hq)
  exact (Nat.card_congr e).trans (line_count_distinct K hc (by omega))

#print axioms split_types
#print axioms maximal_total
#print axioms small_clique_counts
#print axioms maximum_total_large

end Effective
end ChebyshevLocal
