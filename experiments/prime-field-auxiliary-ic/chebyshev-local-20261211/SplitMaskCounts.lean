import SplitLabelCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def labelLaw (t m k : ℕ) :=
  if k ≤ 1 then (if m = 3 ∧ k = 1 then 1 else 0)
  else if k = 2 then t-Nat.gcd 2 t else (t-1)*(t-2)

def splitMaskLaw (t m k : ℕ) := t^(m-(k-1)) * labelLaw t m k

abbrev MaskVectors (K : Type*) [Field K] (S : EdgeSet) := {q : Six K // positions q = S}

variable [Fintype K]

def splitOn (K : Type*) [Field K] [Fintype K] (S : EdgeSet) :=
  ∑ q : MaskVectors K S, tick (splitsOrbit (jointClass q.val))

theorem label_law (S : EdgeSet) :
    splitLabels K S = labelLaw (Fintype.card K-1) S.card (completePairs S) := by
  unfold labelLaw
  split
  next hk =>
    rw [sparse_label_count S hk,tick,pathMask]
    split <;> simp_all
  next hk =>
    split
    next he => exact two_label_count S he
    next he =>
      rw [all_pairs S (by omega)]
      exact full_label_count

theorem mask_fiber_size (S : EdgeSet) (z : MaskClasses K S) :
    Nat.card {r : MaskVectors K S // labelOn S r = z} =
      (Fintype.card K-1)^(S.card-orbitExponent S) := by
  obtain ⟨z,hz⟩ := z
  induction z using Quotient.inductionOn with
  | _ q =>
    change positions q = S at hz
    rw [support_fiber S q hz,orbit_size,hz]

theorem split_on_mask (S : EdgeSet) :
    splitOn K S = splitMaskLaw (Fintype.card K-1) S.card (completePairs S) := by
  rw [splitOn,← Fintype.sum_fiberwise (labelOn (K := K) S),splitMaskLaw,← label_law,
    splitLabels,mul_sum]
  apply sum_congr rfl
  intro z _
  have he (r : {r : MaskVectors K S // labelOn S r = z}) :
      tick (splitsOrbit (jointClass r.val.val)) = tick (splitLabel z.val) := by
    change tick (splitLabel (labelOn S r.val).val) = _
    rw [r.property]
  simp only [he,sum_const,card_univ,← Nat.card_eq_fintype_card,mask_fiber_size,
    smul_eq_mul,orbitExponent]

open Polynomial

def splitVectorPolynomial (t : ℕ) : ℕ[X] :=
  C (12*t^3)*X^3 + C (3*t^3*(t-Nat.gcd 2 t))*X^4 +
    C (6*t^4*(t-Nat.gcd 2 t))*X^5 + C (t^4*(t-1)*(t-2))*X^6

set_option maxHeartbeats 3000000 in
theorem split_mask_sum (t : ℕ) :
    ∑ S : EdgeSet, C (splitMaskLaw t S.card (completePairs S)) * X^S.card =
      splitVectorPolynomial t := by
  rw [← Equiv.sum_comp maskEquiv (fun S =>
    C (splitMaskLaw t S.card (completePairs S)) * X^S.card)]
  simp only [Fintype.sum_prod_type,(mask_data _ _ _ _ _ _).1,
    (mask_data _ _ _ _ _ _).2,Fintype.sum_bool]
  norm_num [Bool.toNat,splitMaskLaw,labelLaw,splitVectorPolynomial]
  ring

set_option maxHeartbeats 2000000 in
theorem all_mask_sum (t : ℕ) :
    ∑ S : EdgeSet, C (t^S.card) * X^S.card = (1+C t*X : ℕ[X])^6 := by
  rw [← Equiv.sum_comp maskEquiv (fun S => C (t^S.card) * X^S.card)]
  simp only [Fintype.sum_prod_type,(mask_data _ _ _ _ _ _).1,Fintype.sum_bool]
  norm_num [Bool.toNat]
  ring

#print axioms label_law
#print axioms mask_fiber_size
#print axioms split_on_mask
#print axioms split_mask_sum
#print axioms all_mask_sum

end ChebyshevLocal
