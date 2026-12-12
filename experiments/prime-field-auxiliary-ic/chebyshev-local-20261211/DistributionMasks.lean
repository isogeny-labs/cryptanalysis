import MatchingExtrema

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

-- The first three arguments specify a query, the next three an observation.
def hit (n s f w r g : ℕ) : ℕ := if w = n ∧ r = s ∧ g = f then 1 else 0

def kleinContribution (t n s f : ℕ) (S : EdgeSet) :=
  let r := kleinSizeAt t S
  t^S.card * hit n s f S.card r (4*t^5 / r)

def matchingContribution (t n s f : ℕ) (S : EdgeSet) :=
  let r := kleinSizeAt t S
  let a := matchingMaskLaw t S
  a * hit n s f S.card r (8*t^5 / r) +
    (t^S.card - a) * hit n s f S.card (r*2) (8*t^5 / (r*2))

def kleinVectorBin (Q n s f : ℕ) :=
  ∑ w : Pattern6, kleinContribution (Q-1) n s f (bitSet w)

def matchingVectorBin (Q n s f : ℕ) :=
  ∑ w : Pattern6, matchingContribution (Q-1) n s f (bitSet w)

theorem sum_by_flag {X : Type*} [Fintype X] (P : X → Prop) (g : X → ℕ) (a b : ℕ)
    (yes : ∀ x, P x → g x = a) (no : ∀ x, ¬ P x → g x = b) :
    ∑ x, g x = tally P * a + (Nat.card X - tally P) * b := by
  have ht : tally P + tally (fun x => ¬ P x) = Nat.card X := by
    rw [tally,tally,← sum_add_distrib]
    have ho (x : X) : tick (P x) + tick (¬ P x) = 1 := by
      by_cases h : P x <;> simp [tick,h]
    simp [ho,Nat.card_eq_fintype_card]
  rw [show Nat.card X - tally P = tally (fun x => ¬ P x) by omega,
    tally,tally,sum_mul,sum_mul,← sum_add_distrib]
  apply sum_congr rfl
  intro x _
  by_cases h : P x
  · simp [tick,h,yes x h]
  · simp [tick,h,no x h]

theorem direct_on_flag (q : Six K) :
    (intactMatching q → directMatching q = 1) ∧
    (¬ intactMatching q → directMatching q = 2) := by
  rw [direct_matching,matchingOf,matching_multiplicity]
  change (intactMatching q → (if intactMatching q then 1 else 2) = 1) ∧
    (¬ intactMatching q → (if intactMatching q then 1 else 2) = 2)
  split <;> simp_all

variable [Fintype K]

theorem klein_contribution (S : EdgeSet) (n s f : ℕ) :
    ∑ q : MaskVectors K S, hit n s f (positions q.val).card (kleinSize q.val)
      (groupFixers kleinSubgroup q.val) = kleinContribution (Fintype.card K-1) n s f S := by
  have hc : Fintype.card (MaskVectors K S) = (Fintype.card K-1)^S.card := by
    rw [← Nat.card_eq_fintype_card]
    exact vectors_on S
  have hs (x : MaskVectors K S) : positions x.val = S := x.property
  simp only [klein_size,klein_fixers,hs,sum_const,card_univ,smul_eq_mul,
    hc,kleinContribution]

theorem matching_contribution (S : EdgeSet) (n s f : ℕ) :
    ∑ q : MaskVectors K S, hit n s f (positions q.val).card (matchingSize q.val)
      (groupFixers matchingSubgroup q.val) =
        matchingContribution (Fintype.card K-1) n s f S := by
  let t := Fintype.card K-1
  let r := kleinSizeAt t S
  rw [sum_by_flag (fun q : MaskVectors K S => intactMatching q.val) _
    (hit n s f S.card r (8*t^5 / r)) (hit n s f S.card (r*2) (8*t^5 / (r*2)))]
  · rw [tally,matching_mask_count,show Nat.card (MaskVectors K S) = t^S.card from vectors_on S]
    rfl
  · intro q h
    rw [matching_size_direct,matching_fixers,q.property,(direct_on_flag q.val).1 h,mul_one]
  · intro q h
    rw [matching_size_direct,matching_fixers,q.property,(direct_on_flag q.val).2 h]

#print axioms sum_by_flag
#print axioms direct_on_flag
#print axioms klein_contribution
#print axioms matching_contribution

end ChebyshevLocal
