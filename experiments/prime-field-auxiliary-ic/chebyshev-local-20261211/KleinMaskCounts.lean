import DirectKlein

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

theorem full_klein_fixed (q : Six K) (h : positions q = univ) :
    staysKlein q ↔ moveClass (turnLift 0) (diagClass q) = diagClass q := by
  rw [stays_products,fixed_products q (turn_matching 0),h]
  simp [maskStable,turnProducts]

def singleMaskLaw (t n k : ℕ) :=
  if n = 6 then t^4 * Nat.gcd 3 t else if n = 0 ∨ (n = 3 ∧ k = 0) then t^n else 0

variable [Fintype K]

theorem turn_fixed_count :
    ∑ z : MaskClasses K univ, tick (moveClass (turnLift 0) z.val = z.val) =
      Nat.gcd 3 (Fintype.card K-1) := by
  have h := mask_full (K := K) (S := univ) (turn_matching 0) (by decide)
  rw [show matchingFixes (permList 4) = 0 by decide +kernel] at h
  refine Eq.trans ?_ h
  rw [← tally,tally_card,← Fintype.card_subtype,← Nat.card_eq_fintype_card]
  apply Nat.card_congr
  exact {
    toFun := fun z => ⟨⟨z.val.val,z.property⟩,z.val.property⟩
    invFun := fun z => ⟨⟨z.val.val,z.property⟩,z.val.property⟩
    left_inv := fun _ => rfl
    right_inv := fun _ => rfl }

theorem full_klein_vectors :
    ∑ q : MaskVectors K univ, tick (staysKlein q.val) =
      (Fintype.card K-1)^4 * Nat.gcd 3 (Fintype.card K-1) := by
  rw [← Fintype.sum_fiberwise (labelOn (K := K) univ),← turn_fixed_count (K := K),mul_sum]
  apply sum_congr rfl
  intro z _
  have he (r : {q : MaskVectors K univ // labelOn univ q = z}) :
      tick (staysKlein r.val.val) = tick (moveClass (turnLift 0) z.val = z.val) := by
    rw [full_klein_fixed _ r.val.property]
    exact congrArg (fun u : MaskClasses K univ =>
      tick (moveClass (turnLift 0) u.val = u.val)) r.property
  simp only [he,sum_const,card_univ,← Nat.card_eq_fintype_card,mask_fiber_size,smul_eq_mul]
  rw [Nat.card_eq_fintype_card (α := Fin 6),Fintype.card_fin,
    show orbitExponent univ = 2 by decide +kernel]

theorem klein_mask_law (S : EdgeSet) :
    ∑ q : MaskVectors K S, tick (staysKlein q.val) =
      singleMaskLaw (Fintype.card K-1) S.card (completePairs S) := by
  unfold singleMaskLaw
  split
  next h =>
    have hs : S = univ := eq_of_subset_of_card_le (subset_univ _) (by simp [h])
    subst S
    exact full_klein_vectors
  next h =>
    have he (q : MaskVectors K S) : staysKlein q.val ↔ shortTurnMask S := by
      rw [klein_criterion,q.property]
      simp [h]
    simp only [he,sum_const,card_univ,← Nat.card_eq_fintype_card,vectors_on,
      smul_eq_mul,tick,shortTurnMask]
    split <;> simp

#print axioms full_klein_fixed
#print axioms turn_fixed_count
#print axioms full_klein_vectors
#print axioms klein_mask_law

end ChebyshevLocal
