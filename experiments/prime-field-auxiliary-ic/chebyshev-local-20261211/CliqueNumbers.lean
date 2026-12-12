import SignCliques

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

def MaximumJoinClique (A : Set (OrientedLift K h)) :=
  JoinClique A ∧ ∀ B : Set (OrientedLift K h), JoinClique B → B.ncard ≤ A.ncard

theorem exceptional_not_line (ha : ExceptionalFour A) : ¬FullLine A := by
  obtain ⟨x,y,z,w,t,hn,e,rfl⟩ := ha
  rintro ⟨l,a,he⟩
  have hw (v : OrientedLift K h) (hv : v ∈ ({x,y,z,w} : Set _)) : weightAt v l = a := by
    rw [he] at hv
    exact hv
  exact hn ⟨l,(hw x (by simp)).trans (hw y (by simp)).symm,
    (hw x (by simp)).trans (hw z (by simp)).symm⟩

variable [Fintype K]

theorem maximum_maximal (ha : MaximumJoinClique A) : Maximal JoinClique A := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  exact ⟨ha.1,fun B hb he => (Set.eq_of_subset_of_ncard_le he (ha.2 B hb)).ge⟩

theorem small_complete (hq : Fintype.card K ≤ 3) :
    JoinClique (Set.univ : Set (OrientedLift K h)) := by
  intro x _ y _ hn
  exact ⟨hn,(complete_at_iff x).mpr hq y hn.symm⟩

theorem small_maximal (hq : Fintype.card K ≤ 3) :
    Maximal JoinClique A ↔ A = Set.univ := by
  refine ⟨fun hm => hm.eq_of_le (small_complete hq) (Set.subset_univ _),?_⟩
  rintro rfl
  exact ⟨small_complete hq,fun _ _ _ => Set.subset_univ _⟩

theorem small_maximum (hq : Fintype.card K ≤ 3) :
    MaximumJoinClique A ↔ A = Set.univ := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  refine ⟨fun hm => (small_maximal hq).mp (maximum_maximal hm),?_⟩
  rintro rfl
  exact ⟨small_complete hq,fun _ _ => Set.ncard_le_ncard (Set.subset_univ _)⟩

theorem no_four_over_four (hq : Fintype.card K = 4) : ¬ExceptionalFour A := by
  rintro ⟨x,y,z,w,t,hn,e,_⟩
  have hs := (extension_criterion t hn).2.mp ⟨⟨w,e⟩⟩
  have hc := nonaligned_count t hn
  rw [extension_field_four t hq,ite_eq_left hs] at hc
  contradiction

theorem join_clique_bound (hc : IsConj h.val h.val⁻¹) (hq : 4 ≤ Fintype.card K)
    (ha : JoinClique A) : A.ncard ≤ Fintype.card K - 1 := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  obtain ⟨B,hm,he⟩ := clique_extend_maximal ha
  apply (Set.ncard_le_ncard he).trans
  rcases maximal_shapes hm with hl|ht|hf
  · exact (line_size hc hl).le
  · rw [rigid_size ht]; omega
  · have hn : Fintype.card K ≠ 4 := fun he => no_four_over_four he hf
    rw [exceptional_size hf]; omega

theorem large_maximum (hc : IsConj h.val h.val⁻¹) (hq : 4 ≤ Fintype.card K) :
    MaximumJoinClique A ↔ JoinClique A ∧ A.ncard = Fintype.card K - 1 := by
  constructor
  · intro hm
    have hl := hm.2 _ (line_clique h 0 (1 : Kˣ))
    rw [line_size hc ⟨0,1,rfl⟩] at hl
    exact ⟨hm.1,le_antisymm (join_clique_bound hc hq hm.1) hl⟩
  · rintro ⟨ha,he⟩
    exact ⟨ha,fun B hb => (join_clique_bound hc hq hb).trans_eq he.symm⟩

theorem join_clique_number (K : Type*) [Field K] [Fintype K] (hc : IsConj h.val h.val⁻¹) :
    IsGreatest {n | ∃ A : Set (OrientedLift K h), JoinClique A ∧ A.ncard = n}
      (if Fintype.card K = 2 then 1 else if Fintype.card K = 3 then 4 else Fintype.card K - 1) := by
  suffices ∃ A : Set (OrientedLift K h), MaximumJoinClique A ∧ A.ncard =
      (if Fintype.card K = 2 then 1 else if Fintype.card K = 3 then 4 else Fintype.card K - 1) by
    obtain ⟨A,ha,he⟩ := this
    refine ⟨⟨A,ha.1,he⟩,?_⟩
    rintro n ⟨B,hb,rfl⟩
    exact (ha.2 B hb).trans_eq he
  by_cases hq : Fintype.card K ≤ 3
  · refine ⟨Set.univ,(small_maximum hq).mpr rfl,?_⟩
    rw [Set.ncard_univ,lift_count K hc]
    have ht := Fintype.one_lt_card (α := K)
    rcases (show Fintype.card K = 2 ∨ Fintype.card K = 3 by omega) with he|he <;> rw [he] <;> decide
  · have hs := line_size (K := K) hc (A := joinLine h 0 1) ⟨0,1,rfl⟩
    exact ⟨_,(large_maximum hc (by omega)).mpr ⟨line_clique h 0 1,hs⟩,
      by rw [hs,ite_eq_right (by omega : Fintype.card K ≠ 2),
        ite_eq_right (by omega : Fintype.card K ≠ 3)]⟩

#print axioms exceptional_not_line
#print axioms maximum_maximal
#print axioms small_complete
#print axioms small_maximal
#print axioms small_maximum
#print axioms no_four_over_four
#print axioms join_clique_bound
#print axioms large_maximum
#print axioms join_clique_number

end Effective
end ChebyshevLocal
