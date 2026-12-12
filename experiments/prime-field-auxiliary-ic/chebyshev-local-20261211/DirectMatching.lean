import MatchingLifts

namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

theorem swap_product_test (a b c : K) :
    (∃ u : Kˣ, a = ↑u*a ∧ c = ↑u*b ∧ b = ↑u*c) ↔
      b = c ∨ (a = 0 ∧ b = -c) := by
  constructor
  · rintro ⟨u,ha,hc,hb⟩
    have hs : b^2 = c^2 := by
      calc
        b^2 = b*(↑u*c) := by rw [← hb,sq]
        _ = c*(↑u*b) := by ring
        _ = c^2 := by rw [← hc,sq]
    rcases sq_eq_sq_iff_eq_or_eq_neg.mp hs with he|he
    · exact Or.inl he
    · by_cases hz : a = 0
      · exact Or.inr ⟨hz,he⟩
      · have hu : (u : K) = 1 := mul_right_cancel₀ hz (ha.symm.trans (one_mul _).symm)
        exact Or.inl (by simpa only [hu,one_mul] using hb)
  · rintro (rfl|⟨rfl,rfl⟩)
    · exact ⟨1,by simp⟩
    · exact ⟨-1,by simp⟩

theorem reflection_equations (q : Six K) :
    reflectionProducts q ↔ opp q 1 = opp q 2 ∨ (opp q 0 = 0 ∧ opp q 1 = -opp q 2) := by
  rw [← swap_product_test]
  apply exists_congr
  intro u
  constructor
  · intro h
    exact ⟨h 0,h 1,h 2⟩
  · rintro ⟨ha,hc,hb⟩ i
    fin_cases i
    · exact ha
    · exact hc
    · exact hb

theorem matching_criterion (q : Six K) :
    intactMatching q ↔ balancedEdges (positions q) ∧
      (opp q 1 = opp q 2 ∨ (opp q 0 = 0 ∧ opp q 1 = -opp q 2)) := by
  rw [intact_products,balanced_lift,reflection_equations]

def directMatching [DecidableEq K] (q : Six K) : ℕ :=
  let left := (decide (q 1 ≠ 0)).toNat + (decide (q 4 ≠ 0)).toNat
  let right := (decide (q 2 ≠ 0)).toNat + (decide (q 3 ≠ 0)).toNat
  let a := q 5*q 0
  let b := q 4*q 1
  let c := q 3*q 2
  if left = right ∧ (b = c ∨ (a = 0 ∧ b = -c)) then 1 else 2

theorem direct_matching [inst : DecidableEq K] (q : Six K) :
    directMatching q = matchingMultiplicity (matchingOf q) := by
  have hi : inst = Classical.typeDecidableEq K := Subsingleton.elim _ _
  subst inst
  rw [matchingOf,matching_multiplicity]
  change _ = if intactMatching q then 1 else 2
  simp only [matching_criterion,balancedEdges,positions,mem_filter,mem_univ,true_and,
    directMatching]
  rfl

#print axioms swap_product_test
#print axioms reflection_equations
#print axioms matching_criterion
#print axioms direct_matching

end ChebyshevLocal
