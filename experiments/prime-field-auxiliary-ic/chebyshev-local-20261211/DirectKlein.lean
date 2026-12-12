import KleinProducts

namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

-- Executable test. No division or search for a root of unity.
def directKlein [DecidableEq K] (q : Six K) : ℕ :=
  let S := positions q
  let a := q 5 * q 0
  let b := q 4 * q 1
  let c := q 3 * q 2
  if S.card = 0 ∨ (S.card = 3 ∧ completePairs S = 0) ∨
      (S.card = 6 ∧ b^2 = a*c ∧ a^2 = b*c) then 1 else 3

theorem klein_support_iff (q : Six K) :
    staysKlein q ↔ q = 0 ∨ vectorShape q = 4 ∨ vectorShape q = 5 ∨
      ((∀ i, q i ≠ 0) ∧ ∃ z : K, z^3 = 1 ∧ opp q 1 = z*opp q 0 ∧ opp q 2 = z^2*opp q 0) := by
  rw [klein_criterion,short_turn_shapes,or_assoc,or_assoc,← six_iff_full]
  by_cases hf : (positions q).card = 6
  · rw [turn_cube_root q hf]
  · simp [hf]

theorem direct_klein [inst : DecidableEq K] (q : Six K) :
    directKlein q = kleinMultiplicity (evenOf q) := by
  have hi : inst = Classical.typeDecidableEq K := Subsingleton.elim _ _
  subst inst
  have he : staysKlein q ↔ (positions q).card = 0 ∨
      ((positions q).card = 3 ∧ completePairs (positions q) = 0) ∨
      ((positions q).card = 6 ∧ (opp q 1)^2 = opp q 0 * opp q 2 ∧
        (opp q 0)^2 = opp q 1 * opp q 2) := by
    rw [klein_criterion,shortTurnMask,or_assoc]
    by_cases hf : (positions q).card = 6
    · rw [turn_equations q hf]
    · simp [hf]
  unfold directKlein
  dsimp only
  split
  next h => exact (he.mpr h).symm
  next h => exact ((klein_one_or_three _).resolve_left (mt he.mp h)).symm

#print axioms klein_support_iff
#print axioms direct_klein

end ChebyshevLocal
