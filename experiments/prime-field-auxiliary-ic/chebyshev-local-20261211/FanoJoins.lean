import FanoMeets

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {u : CubeFiber K h} {S : ThroughSix u.val}
variable {A B L M : Subgroup (Effective H K)}

theorem mixed_line (u : CubeFiber K h) (S U : ThroughSix u.val) (p : SignPoint u S) :
    U.val ⊔ cyclicBranch u S p ∈ twelveLayer u S := by
  rw [cyclicBranch,flatJoin,← sup_assoc,sup_of_le_left (rotation_in_six u U)]
  exact Set.mem_insert_iff.mpr (Or.inr (sign_join_pair u S U p))

theorem common_line (ha : A ∈ sixLayer u S) (hb : B ∈ sixLayer u S) (hne : A ≠ B) :
    ∃ L ∈ twelveLayer u S, A ⊔ B ≤ L := by
  rcases ha with ⟨p,rfl⟩|⟨U,rfl⟩ <;> rcases hb with ⟨q,rfl⟩|⟨V,rfl⟩
  · exact ⟨_,abelian_line_mem u S,sup_le (sup_le_sup_left (point_le u S p) _)
      (sup_le_sup_left (point_le u S q) _)⟩
  · exact ⟨_,mixed_line u S V p,le_of_eq (sup_comm _ _)⟩
  · exact ⟨_,mixed_line u S U q,le_rfl⟩
  · have hn : U ≠ V := fun he => hne (congrArg Subtype.val he)
    let P : FiberPair u.val := ⟨{U,V},by simp [hn]⟩
    exact ⟨_,pair_line_mem u S P,(pair_eq u P U V rfl).symm.le⟩

theorem point_join_line (hc : ringChar K ≠ 2) (ha : A ∈ sixLayer u S)
    (hb : B ∈ sixLayer u S) (hne : A ≠ B) : A ⊔ B ∈ twelveLayer u S := by
  obtain ⟨L,hl,hle⟩ := common_line ha hb hne
  have hi : A ⊔ B ∈ joinInterval u S :=
    ⟨(six_layer_bounds u S ha).1.trans le_sup_left,hle.trans (twelve_layer_bounds u S hl).2⟩
  rw [interval_classification u S hc] at hi
  simp only [Set.mem_insert_iff,Set.mem_union] at hi
  rcases hi with he|he|hp|ht
  · have ht : A ≤ Subgroup.zpowers u.val := le_sup_left.trans he.le
    have ho := six_layer_order u S ha
    rw [le_antisymm ht (six_layer_bounds u S ha).1,Nat.card_zpowers,cube_order u] at ho
    contradiction
  · rw [he] at hle
    have ho := twelve_layer_order u S hc hl
    rw [le_antisymm (twelve_layer_bounds u S hl).2 hle,fiber_join_order u S,ite_eq_right hc] at ho
    contradiction
  · exact (hne ((point_eq_of_le ha hp le_sup_left).trans
      (point_eq_of_le hb hp le_sup_right).symm)).elim
  · exact ht

theorem unique_join_line (hc : ringChar K ≠ 2) (ha : A ∈ sixLayer u S)
    (hb : B ∈ sixLayer u S) (hne : A ≠ B) :
    ∃! L, L ∈ twelveLayer u S ∧ A ≤ L ∧ B ≤ L := by
  have hl := point_join_line hc ha hb hne
  exact ⟨A ⊔ B,⟨hl,le_sup_left,le_sup_right⟩,fun _ ht =>
    (line_eq_of_le hc hl ht.1 (sup_le ht.2.1 ht.2.2)).symm⟩

theorem abelian_points (u : CubeFiber K h) (S : ThroughSix u.val) :
    pointsOn u S (abelianLine u S) = Set.range (cyclicBranch u S) := by
  ext A
  constructor
  · rintro ⟨hp,hl⟩
    rcases hp with hp|⟨U,rfl⟩
    · exact hp
    · exact (fiber_not_flat u S U hl).elim
  · rintro ⟨p,rfl⟩
    exact ⟨Or.inl ⟨p,rfl⟩,sup_le_sup_left (point_le u S p) _⟩

#print axioms mixed_line
#print axioms common_line
#print axioms point_join_line
#print axioms unique_join_line
#print axioms abelian_points

end Effective
end ChebyshevLocal
