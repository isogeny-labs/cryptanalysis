import DirectRefinement

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

theorem short_not_split (q : Six K) (h : shortTurnMask (positions q)) : ¬ inSplit q := by
  have hk : completePairs (positions q) = 0 := by
    rcases h with h|h
    · rw [card_eq_zero.mp h]; decide
    · exact h.2
  rw [inSplit,split_sparse q (by omega),pathMask,hk]
  simp

theorem cyclic_split_iff (q : Six K) (hf : (positions q).card = 6)
    (z : K) (hz : z^3 = 1) (hb : opp q 1 = z*opp q 0) (hc : opp q 2 = z^2*opp q 0) :
    inSplit q ↔ z ≠ 1 := by
  have hu : positions q = univ := eq_of_subset_of_card_le (subset_univ _) (by simp [hf])
  have hk : 3 ≤ completePairs (positions q) := by rw [hu]; decide
  have hn := (six_iff_full q).mp hf
  have ha : opp q 0 ≠ 0 := mul_ne_zero (hn _) (hn _)
  have h0 : z ≠ 0 := by intro h; simp [h] at hz
  rw [inSplit,split_three_products q hk,← distinct_test,distinctProducts,decide_eq_true_eq,hb,hc]
  constructor
  · rintro ⟨h,_,_⟩ he
    exact h (by rw [he,one_mul])
  · intro h
    refine ⟨fun he => ?_,fun he => ?_,fun he => ?_⟩
    · exact h (mul_right_cancel₀ ha (he.symm.trans (one_mul _).symm))
    · have hh : z^2 = 1 := mul_right_cancel₀ ha (he.symm.trans (one_mul _).symm)
      rw [pow_succ,hh,one_mul] at hz
      exact h hz
    · have hh : z^2 = z := mul_right_cancel₀ ha he.symm
      rw [sq] at hh
      exact h (mul_left_cancel₀ h0 (hh.trans (mul_one _).symm))

def exceptionalPair (q : Six K) : Prop :=
  (∀ i, q i ≠ 0) ∧ ∃ z : K, z^3 = 1 ∧ z ≠ 1 ∧
    opp q 1 = z * opp q 0 ∧ opp q 2 = z^2 * opp q 0

theorem two_classes_iff [Fintype K] (q : Six K) : refinesTo 2 q ↔ exceptionalPair q := by
  rw [refinement_two,klein_criterion,exceptionalPair,← six_iff_full]
  constructor
  · rintro ⟨hs,hm|⟨hf,hp⟩⟩
    · exact (short_not_split q hm hs).elim
    obtain ⟨z,hz,hb,hc⟩ := (turn_cube_root q hf).mp hp
    exact ⟨hf,z,hz,(cyclic_split_iff q hf z hz hb hc).mp hs,hb,hc⟩
  · rintro ⟨hf,z,hz,hn,hb,hc⟩
    exact ⟨(cyclic_split_iff q hf z hz hb hc).mpr hn,
      Or.inr ⟨hf,(turn_cube_root q hf).mpr ⟨z,hz,hb,hc⟩⟩⟩

-- The trivial cube root gives just the diagonal class of the all-ones vector.
theorem unit_class_iff (q : Six K) :
    related 1 q ↔ (positions q).card = 6 ∧ opp q 1 = opp q 0 ∧ opp q 2 = opp q 0 := by
  rw [orbit_iff,six_iff_full]
  have he : sameZeros 1 q ↔ ∀ i, q i ≠ 0 := by simp [sameZeros]
  rw [he]
  constructor
  · rintro ⟨hf,t,ht⟩
    have hu (i : Fin 3) : opp q i = ↑t := by simpa [opp] using (opp_iff _ _ _).mp ht i
    exact ⟨hf,by rw [hu,hu],by rw [hu,hu]⟩
  · rintro ⟨hf,hb,hc⟩
    have hn : opp q 0 ≠ 0 := mul_ne_zero (hf _) (hf _)
    refine ⟨hf,Units.mk0 (opp q 0) hn,?_⟩
    rw [opp_iff]
    intro i
    have hu : opp (1 : Six K) i = 1 := by simp [opp]
    rw [hu,mul_one,Units.val_mk0]
    fin_cases i
    · rfl
    · exact hb
    · exact hc

theorem full_refinement_one [Fintype K] (q : Six K) :
    (refinesTo 1 q ∧ (positions q).card = 6) ↔ related 1 q := by
  rw [unit_class_iff]
  constructor
  · rintro ⟨h,hf⟩
    have hs := (refinement_stays q).mpr (Or.inl h)
    have hp := ((stays_products q).mp hs).2
    obtain ⟨z,hz,hb,hc⟩ := (turn_cube_root q hf).mp hp
    have he : z = 1 := by
      by_contra hn
      have ht := (refinement_two q).mpr ⟨(cyclic_split_iff q hf z hz hb hc).mpr hn,hs⟩
      exact (by decide : (1 : ℕ) ≠ 2) (h.symm.trans ht)
    exact ⟨hf,by simpa [he] using hb,by simpa [he] using hc⟩
  · rintro ⟨hf,hb,hc⟩
    have he : opp q 1 = 1 * opp q 0 := by simpa using hb
    have hg : opp q 2 = (1 : K)^2 * opp q 0 := by simpa using hc
    have hs : staysKlein q := (klein_criterion q).mpr
      (Or.inr ⟨hf,(turn_cube_root q hf).mpr ⟨1,one_pow _,he,hg⟩⟩)
    refine ⟨((refinement_stays q).mp hs).resolve_right ?_,hf⟩
    intro ht
    exact (cyclic_split_iff q hf 1 (one_pow _) he hg).mp ((refinement_two q).mp ht).1 rfl

#print axioms short_not_split
#print axioms cyclic_split_iff
#print axioms two_classes_iff
#print axioms unit_class_iff
#print axioms full_refinement_one

end ChebyshevLocal
