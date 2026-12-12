import FanoPencils

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {u : CubeFiber K h} {S : ThroughSix u.val}
variable {A B L M : Subgroup (Effective H K)}

theorem shared_direction (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2)
    (P Q : FiberPair u.val) (hne : P ≠ Q) :
    directionPoint u S P = directionPoint u S Q ↔ Disjoint P.val Q.val := by
  have hl : pairBranch u P ≠ pairBranch u Q := fun he => hne (pair_branch_injective u he)
  have hm := line_meet_point hc (pair_line_mem u S P) (pair_line_mem u S Q) hl
  constructor
  · intro he
    apply Finset.disjoint_left.mpr
    intro U hp hq
    have hu : U.val ∈ sixLayer u S := Or.inr ⟨U,rfl⟩
    have ht := point_eq_of_le hu hm (le_inf ((pair_incidence u P U).mpr hp)
      ((pair_incidence u Q U).mpr hq))
    have hd : directionPoint u S P ≤ pairBranch u Q := he.le.trans inf_le_left
    exact direction_ne_fiber u S U P
      ((point_eq_of_le (direction_mem u S hc P) hm (le_inf inf_le_left hd)).trans ht.symm)
  · intro hd
    have hf : pairBranch u P ⊓ pairBranch u Q ≤ abelianLine u S := by
      rcases hm with ⟨p,he⟩|⟨U,he⟩
      · rw [← he]
        exact sup_le_sup_left (point_le u S p) _
      · change U.val = pairBranch u P ⊓ pairBranch u Q at he
        exact (Finset.disjoint_left.mp hd ((pair_incidence u P U).mp (he.le.trans inf_le_left))
          ((pair_incidence u Q U).mp (he.le.trans inf_le_right))).elim
    exact (point_eq_of_le hm (direction_mem u S hc P) (le_inf inf_le_left hf)).symm.trans
      (point_eq_of_le hm (direction_mem u S hc Q) (le_inf inf_le_right hf))

theorem unique_complement (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2)
    (P : FiberPair u.val) :
    ∃! Q : FiberPair u.val, P ≠ Q ∧ directionPoint u S P = directionPoint u S Q := by
  let _ := through_finite u S
  let _ := Fintype.ofFinite (ThroughSix u.val)
  have hn : Fintype.card (ThroughSix u.val) = 4 := by
    rw [← Nat.card_eq_fintype_card,through_count_all u S,ite_eq_right hc]
  let Q : FiberPair u.val := ⟨univ \ P.val,by
    rw [card_sdiff_of_subset (subset_univ _),card_univ,hn,P.property]⟩
  have hd : Disjoint P.val Q.val := by
    apply Finset.disjoint_left.mpr
    exact fun _ hp hq => (mem_sdiff.mp hq).2 hp
  have he : P ≠ Q := by
    intro he
    have hb := (Finset.card_pos.mp (show 0 < P.val.card by rw [P.property]; decide))
    obtain ⟨U,hu⟩ := hb
    exact Finset.disjoint_left.mp hd hu (he ▸ hu)
  refine ⟨Q,⟨he,(shared_direction u S hc P Q he).mpr hd⟩,?_⟩
  rintro W ⟨hw,hs⟩
  have ht := (shared_direction u S hc P W hw).mp hs
  apply Subtype.ext
  apply Finset.eq_of_subset_of_card_le _ (by rw [Q.property,W.property])
  exact fun U hu => mem_sdiff.mpr ⟨mem_univ _,fun hp => Finset.disjoint_left.mp ht hp hu⟩

#print axioms shared_direction
#print axioms unique_complement

end Effective
end ChebyshevLocal
