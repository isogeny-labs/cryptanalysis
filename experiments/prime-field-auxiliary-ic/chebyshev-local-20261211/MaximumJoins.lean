import CliqueNumbers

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

theorem maximum_four (hc : IsConj h.val h.val⁻¹) (hq : Fintype.card K = 4) :
    MaximumJoinClique A ↔ FullLine A ∨ RigidTriangle A := by
  constructor
  · intro hm
    rcases maximal_shapes (maximum_maximal hm) with hl|ht|hf
    · exact Or.inl hl
    · exact Or.inr ht
    · exact (no_four_over_four hq hf).elim
  · rw [large_maximum hc hq.ge]
    rintro (hl|ht)
    · exact ⟨(line_maximal hc hq.ge hl).1,line_size hc hl⟩
    · exact ⟨(rigid_maximal ht).1,by rw [rigid_size ht,hq]⟩

theorem maximum_five (hc : IsConj h.val h.val⁻¹) (hq : Fintype.card K = 5) :
    MaximumJoinClique A ↔ FullLine A ∨ ExceptionalFour A := by
  have h4 : 4 ≤ Fintype.card K := by omega
  constructor
  · intro hm
    have hs := ((large_maximum hc h4).mp hm).2
    rcases maximal_shapes (maximum_maximal hm) with hl|ht|hf
    · exact Or.inl hl
    · rw [rigid_size ht] at hs
      omega
    · exact Or.inr hf
  · rw [large_maximum hc h4]
    rintro (hl|hf)
    · exact ⟨(line_maximal hc h4 hl).1,line_size hc hl⟩
    · exact ⟨(exceptional_maximal hf).1,by rw [exceptional_size hf,hq]⟩

theorem five_tie (hc : IsConj h.val h.val⁻¹) (hq : Fintype.card K = 5) :
    ∃ A B : Set (OrientedLift K h), MaximumJoinClique A ∧ MaximumJoinClique B ∧
      FullLine A ∧ ExceptionalFour B ∧ A ≠ B := by
  have hd : 2 ∣ Fintype.card Kˣ := by rw [Fintype.card_units,hq]; decide
  obtain ⟨s,hs⟩ := exists_prime_orderOf_dvd_card 2 hd
  let u := (liftChart K hc).symm (1,1)
  have he := block_exceptional u (order_two_negative hs).2
  have hl : FullLine (joinLine h 0 (1:Kˣ)) := ⟨0,1,rfl⟩
  refine ⟨_,_,(maximum_five hc hq).mpr (Or.inl hl),
    (maximum_five hc hq).mpr (Or.inr he),hl,he,?_⟩
  intro eq
  exact exceptional_not_line he (eq ▸ hl)

theorem maximum_above_five (hc : IsConj h.val h.val⁻¹) (hq : 5 < Fintype.card K) :
    MaximumJoinClique A ↔ FullLine A := by
  have h4 : 4 ≤ Fintype.card K := by omega
  constructor
  · intro hm
    have hs := ((large_maximum hc h4).mp hm).2
    rcases maximal_shapes (maximum_maximal hm) with hl|ht|hf
    · exact hl
    · rw [rigid_size ht] at hs
      omega
    · rw [exceptional_size hf] at hs
      omega
  · intro hl
    exact (large_maximum hc h4).mpr ⟨(line_maximal hc h4 hl).1,line_size hc hl⟩

theorem maximal_explicit (hc : IsConj h.val h.val⁻¹) (hq : 4 ≤ Fintype.card K) :
    Maximal JoinClique A ↔ FullLine A ∨ RigidTriangle A ∨
      (ringChar K ≠ 2 ∧ ∃ x, A = signBlock x) := by
  rw [maximal_join_iff hc hq,sign_clique_iff]

#print axioms maximum_four
#print axioms maximum_five
#print axioms five_tie
#print axioms maximum_above_five
#print axioms maximal_explicit

end Effective
end ChebyshevLocal
