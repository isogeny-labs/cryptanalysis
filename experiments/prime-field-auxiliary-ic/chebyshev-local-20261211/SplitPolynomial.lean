import OrbitSplitting

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Polynomial

def splitTwo (t : ℕ) := (t-Nat.gcd 2 t)/2
def splitFull (t : ℕ) := (t^2+2*Nat.gcd 3 t-3*t)/6

theorem split_two_exact (t : ℕ) (ht : 0 < t) :
    2 * splitTwo t + Nat.gcd 2 t = t := by
  have h := twice_inverse t
  have hl := Nat.gcd_le_right 2 ht
  unfold splitTwo
  omega

theorem six_full (t : ℕ) : 6 * fullNumber t = t^2 + 3*t + 2*Nat.gcd 3 t := by
  have hs : t^2 % 2 = t % 2 := by
    rw [sq,Nat.mul_mod]
    have he : t % 2 = 0 ∨ t % 2 = 1 := by omega
    rcases he with h|h <;> rw [h]
  have h := triple_evenFull t
  unfold fullNumber
  omega

theorem split_full_exact (t : ℕ) :
    6 * splitFull t + 3*t = t^2 + 2*Nat.gcd 3 t := by
  have h := six_full t
  have hl : 3*t ≤ t^2 + 2*Nat.gcd 3 t := by
    by_cases ht : t < 3
    · interval_cases t <;> decide
    · have he := Nat.mul_le_mul_right t (show 3 ≤ t by omega)
      rw [← sq] at he
      omega
  unfold splitFull
  omega

theorem split_two_sum (t : ℕ) (ht : 0 < t) :
    t = inverseNumber t + splitTwo t := by
  have h := split_two_exact t ht
  have hi := twice_inverse t
  omega

theorem split_full_sum (t : ℕ) :
    evenFull t = fullNumber t + splitFull t := by
  have h := triple_evenFull t
  have he := six_full t
  have hl := split_full_exact t
  omega

def splitPolynomial (t : ℕ) : ℕ[X] :=
  X^3 + C (splitTwo t)*X^4 + C (splitTwo t)*X^5 + C (splitFull t)*X^6

theorem split_identity (t : ℕ) (ht : 0 < t) :
    evenPolynomial t = orbitPolynomial t + splitPolynomial t := by
  have he : C t = (C (inverseNumber t) + C (splitTwo t) : ℕ[X]) := by
    rw [← map_add,← split_two_sum t ht]
  unfold evenPolynomial orbitPolynomial splitPolynomial
  simp only [split_full_sum,map_add,he]
  ring

def splitEntries (t : ℕ) : Fin 7 → ℕ := ![0,0,0,1,splitTwo t,splitTwo t,splitFull t]

theorem split_expansion (t : ℕ) :
    splitPolynomial t = ∑ i : Fin 7, C (splitEntries t i) * X^i.val := by
  simp [Fin.sum_univ_succ,splitEntries,splitPolynomial]
  ring

variable [Fintype K]

theorem split_enumerator :
    splitEnumerator K = splitPolynomial (Fintype.card K-1) := by
  have ht : 0 < Fintype.card K - 1 := Nat.sub_pos_of_lt Fintype.one_lt_card
  have h := split_partition (K := K)
  rw [split_identity _ ht] at h
  ext n
  have hn := congrArg (fun q : ℕ[X] => q.coeff n) h
  simp only [coeff_add] at hn
  exact (Nat.add_left_cancel hn).symm

def splitCount (K : Type*) [Field K] (n : ℕ) :=
  Nat.card {z : {z : JointClasses K // splitsOrbit z} // classWeight z.val = n}

theorem split_coefficient (n : ℕ) :
    (splitPolynomial (Fintype.card K-1)).coeff n = splitCount K n := by
  rw [← split_enumerator (K := K),splitEnumerator,finsetSum_coeff,splitCount,
    Nat.card_eq_fintype_card,Fintype.card_subtype,card_filter]
  simp [coeff_X_pow,eq_comm]

theorem split_histogram (n : ℕ) :
    splitCount K n =
      if h : n < 7 then splitEntries (Fintype.card K-1) ⟨n,h⟩ else 0 := by
  rw [← split_coefficient,split_expansion,finsetSum_coeff]
  simp only [coeff_C_mul,coeff_X_pow]
  split
  next h =>
    rw [sum_eq_single_of_mem (⟨n,h⟩ : Fin 7) (mem_univ _)]
    · simp
    · intro j _ hj
      have hn : n ≠ j.val := fun he => hj (Fin.ext he.symm)
      simp [hn]
  next h =>
    apply sum_eq_zero
    intro j _
    have hn : n ≠ j.val := by omega
    simp [hn]

#print axioms split_two_exact
#print axioms six_full
#print axioms split_full_exact
#print axioms split_two_sum
#print axioms split_full_sum
#print axioms split_identity
#print axioms split_expansion
#print axioms split_enumerator
#print axioms split_coefficient
#print axioms split_histogram

end ChebyshevLocal
