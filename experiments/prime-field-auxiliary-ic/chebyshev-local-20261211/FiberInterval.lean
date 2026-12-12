import IntervalTwelve

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

def joinInterval (u : CubeFiber K h) (S : ThroughSix u.val) :=
  Set.Icc (Subgroup.zpowers u.val) (fiberJoin S)

theorem interval_classification (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2) :
    joinInterval u S = insert (Subgroup.zpowers u.val)
      (insert (fiberJoin S) (sixLayer u S ∪ twelveLayer u S)) := by
  ext T
  constructor
  · rintro ⟨hl,ht⟩
    have hd : T ⊓ centralTwos u S ≤ centralTwos u S := inf_le_right
    simp only [Set.mem_insert_iff,Set.mem_union]
    rcases interval_split u S T (Subgroup.zpowers_le.mp hl) ht with he|⟨U,he⟩
    · rcases twos_cases u S hc hd with hm|⟨p,hm⟩|hm
      · exact Or.inl (by rw [he,hm,sup_bot_eq])
      · exact Or.inr (Or.inr (Or.inl (Or.inl ⟨p,(he.trans (by rw [hm]; rfl)).symm⟩)))
      · right; right; right
        exact Set.mem_insert_iff.mpr (Or.inl (he.trans (by rw [hm]; rfl)))
    · rcases twos_cases u S hc hd with hm|⟨p,hm⟩|hm
      · right; right; left; right
        exact ⟨U,by rw [he,hm,sup_bot_eq]⟩
      · right; right; right
        rw [he,hm]
        exact Set.mem_insert_iff.mpr (Or.inr (sign_join_pair u S U p))
      · right; left
        exact he.trans (by rw [hm,twos_same u S U,← fiber_join_eq u U,join_same u U S])
  · rintro (rfl|rfl|hs|ht)
    · exact ⟨le_rfl,join_rotation_le u S⟩
    · exact ⟨join_rotation_le u S,le_rfl⟩
    · exact six_layer_bounds u S hs
    · exact twelve_layer_bounds u S ht

theorem interval_count (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2) :
    (joinInterval u S).ncard = 16 := by
  have hs := six_layer_count u S hc
  have ht := twelve_layer_count u S hc
  have fs := Set.finite_of_ncard_pos (show 0 < (sixLayer u S).ncard by omega)
  have ft := Set.finite_of_ncard_pos (show 0 < (twelveLayer u S).ncard by omega)
  have hd : Disjoint (sixLayer u S) (twelveLayer u S) := by
    apply Set.disjoint_left.mpr
    intro T h₁ h₂
    have := (six_layer_order u S h₁).symm.trans (twelve_layer_order u S hc h₂)
    contradiction
  have hj : Nat.card ↥(fiberJoin S) = 24 := by rw [fiber_join_order u S,ite_eq_right hc]
  have hr : Nat.card ↥(Subgroup.zpowers u.val) = 3 := by rw [Nat.card_zpowers,cube_order u]
  have hn : fiberJoin S ∉ sixLayer u S ∪ twelveLayer u S := by
    rintro (hm|hm)
    · have := six_layer_order u S hm; omega
    · have := twelve_layer_order u S hc hm; omega
  have hp : Subgroup.zpowers u.val ∉ insert (fiberJoin S) (sixLayer u S ∪ twelveLayer u S) := by
    rintro (he|hm|hm)
    · rw [he] at hr; omega
    · have := six_layer_order u S hm; omega
    · have := twelve_layer_order u S hc hm; omega
  rw [interval_classification u S hc,Set.ncard_insert_of_notMem hp ((fs.union ft).insert _),
    Set.ncard_insert_of_notMem hn (fs.union ft),Set.ncard_union_eq hd fs ft,hs,ht]

theorem interval_two (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K = 2) :
    joinInterval u S = {Subgroup.zpowers u.val,S.val} := by
  have ht : centralTwos u S = ⊥ :=
    Subgroup.eq_bot_of_card_eq _ (by rw [central_twos_card u S,ite_eq_left hc])
  have hu := (Nat.card_eq_one_iff_unique.mp
    (show Nat.card (ThroughSix u.val) = 1 by rw [through_count_all u S,ite_eq_left hc])).1
  ext T
  constructor
  · rintro ⟨hl,hj⟩
    rcases interval_split u S T (Subgroup.zpowers_le.mp hl) hj with he|⟨U,he⟩
    · left; rw [he,ht,inf_bot_eq,sup_bot_eq]
    · right
      change T = S.val
      rw [he,ht,inf_bot_eq,sup_bot_eq,hu.elim U S]
  · rintro (rfl|rfl)
    · exact ⟨le_rfl,join_rotation_le u S⟩
    · exact ⟨rotation_in_six u S,fiber_join_contains u S S⟩

theorem interval_two_count (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K = 2) :
    (joinInterval u S).ncard = 2 := by
  rw [interval_two u S hc]
  apply Set.ncard_pair
  intro he
  have hr : Nat.card ↥(Subgroup.zpowers u.val) = 3 := by rw [Nat.card_zpowers,cube_order u]
  rw [he,S.property.2.1] at hr
  contradiction

theorem interval_three (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K = 3) :
    Nat.card (↥(fiberJoin S) ⧸ joinRotations u S) = 8 ∧ (sixLayer u S).ncard = 7 ∧
      (twelveLayer u S).ncard = 7 ∧ (joinInterval u S).ncard = 16 := by
  have hn : ringChar K ≠ 2 := by omega
  exact ⟨by rw [join_quotient_order,ite_eq_right hn],six_layer_count u S hn,
    twelve_layer_count u S hn,interval_count u S hn⟩

#print axioms interval_classification
#print axioms interval_count
#print axioms interval_two
#print axioms interval_two_count
#print axioms interval_three

end Effective
end ChebyshevLocal
