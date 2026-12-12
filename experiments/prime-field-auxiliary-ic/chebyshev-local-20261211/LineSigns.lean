import LineIntersections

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

variable {a b : Kˣ}

theorem two_other_axes (i : Fin 3) : ∃ j k : Fin 3, i ≠ j ∧ i ≠ k ∧ j ≠ k := by
  fin_cases i <;> decide +kernel

theorem sign_pair_mem (hij : i ≠ j) (hik : i ≠ k) (hjk : j ≠ k)
    (hi : weightAt y i = weightAt x i ∨ weightAt y i = -weightAt x i)
    (hj : weightAt y j = weightAt x j ∨ weightAt y j = -weightAt x j) :
    y ∈ signBlock x := by
  intro l
  rcases three_cover hij hik hjk l with rfl|rfl|rfl
  · exact hi
  · exact hj
  · have hp := weight_prod y hij hik hjk
    have hq := weight_prod x hij hik hjk
    rcases hi with hi|hi <;> rcases hj with hj|hj <;>
      simp only [hi,hj,neg_mul,mul_neg,neg_neg] at hp
    · exact Or.inl (mul_left_cancel (hp.trans hq.symm))
    · right
      apply (mul_right_inj (weightAt x i * weightAt x j)).mp
      rw [mul_neg,hq,← neg_eq_iff_eq_neg]
      exact hp
    · right
      apply (mul_right_inj (weightAt x i * weightAt x j)).mp
      rw [mul_neg,hq,← neg_eq_iff_eq_neg]
      exact hp
    · exact Or.inl (mul_left_cancel (hp.trans hq.symm))

theorem line_sign_meet (hc : ringChar K ≠ 2) (x : OrientedLift K h) (i : Fin 3) (a : Kˣ) :
    (joinLine h i a ∩ signBlock x).ncard =
      if a = weightAt x i ∨ a = -weightAt x i then 2 else 0 := by
  split
  next ha =>
    obtain ⟨j,k,hij,hik,hjk⟩ := two_other_axes i
    obtain ⟨u,⟨hu,hu'⟩,_⟩ := weight_cross x hij a (weightAt x j)
    obtain ⟨v,⟨hv,hv'⟩,_⟩ := weight_cross x hij a (-weightAt x j)
    have hn : u ≠ v := by
      rintro rfl
      exact unit_ne_neg hc _ (hu'.symm.trans hv')
    apply Set.ncard_eq_two.mpr
    refine ⟨u,v,hn,?_⟩
    ext w
    constructor
    · rintro ⟨hw,hs⟩
      have ht : weightAt w i = a := hw
      rcases hs j with he|he
      · exact Or.inl (two_weights_determine hij (ht.trans hu.symm) (he.trans hu'.symm))
      · exact Or.inr (two_weights_determine hij (ht.trans hv.symm) (he.trans hv'.symm))
    · rintro (rfl|rfl)
      · exact ⟨hu,sign_pair_mem hij hik hjk (by rw [hu]; exact ha) (Or.inl hu')⟩
      · exact ⟨hv,sign_pair_mem hij hik hjk (by rw [hv]; exact ha) (Or.inr hv')⟩
  next hn =>
    have he : joinLine h i a ∩ signBlock x = ∅ := by
      apply Set.eq_empty_of_forall_notMem
      rintro w ⟨hw,hs⟩
      exact hn (by rw [← show weightAt w i = a from hw]; exact hs i)
    rw [he,Set.ncard_empty]

theorem sign_no_singleton (ha : ExceptionalFour A) (hb : FullLine B ∨ ExceptionalFour B) :
    (A ∩ B).ncard ≠ 1 := by
  obtain ⟨hc,x,rfl⟩ := sign_clique_iff.mp ha
  rcases hb with ⟨i,a,rfl⟩|hb
  · rw [Set.inter_comm,line_sign_meet hc]
    split <;> decide
  · obtain ⟨_,y,rfl⟩ := sign_clique_iff.mp hb
    rw [signs_meet hc]
    split <;> decide

#print axioms two_other_axes
#print axioms sign_pair_mem
#print axioms line_sign_meet
#print axioms sign_no_singleton

end Effective
end ChebyshevLocal
