import EvenBurnside

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Polynomial

def evenFull (t : ℕ) := (t^2 + 2*Nat.gcd 3 t)/3

theorem triple_evenFull (t : ℕ) : 3 * evenFull t = t^2 + 2*Nat.gcd 3 t := by
  unfold evenFull
  apply Nat.mul_div_cancel'
  rw [Nat.dvd_iff_mod_eq_zero,Nat.add_mod,sq,Nat.mul_mod t t 3,Nat.gcd_rec]
  have h : t%3 = 0 ∨ t%3 = 1 ∨ t%3 = 2 := by omega
  rcases h with h|h|h <;> rw [h] <;> decide

def evenPolynomial (t : ℕ) : ℕ[X] :=
  1 + X + 2*X^2 + 4*X^3 + C (1+t)*X^4 + C t*X^5 + C (evenFull t)*X^6

theorem even_row_sum (t : ℕ) :
    diagonalPolynomial t + 3*doubleSwapPolynomial t + 8*threeCyclePolynomial t =
      12 * evenPolynomial t := by
  let low : ℕ[X] := 1 + X + 2*X^2 + 4*X^3 + C (1+t)*X^4 + C t*X^5
  calc
    _ = 12*low + 4*C (t^2+2*Nat.gcd 3 t)*X^6 := by
      simp [diagonalPolynomial,doubleSwapPolynomial,threeCyclePolynomial,low]
      ring
    _ = _ := by
      rw [← triple_evenFull t,map_mul,map_ofNat]
      unfold low evenPolynomial
      ring

variable [Fintype K]

theorem even_fixed_sum :
    ∑ s : EvenPerm, invariantPolynomial K s.val =
      12 * evenPolynomial (Fintype.card K-1) := by
  simp only [five_polynomials]
  rw [even_rows]
  exact even_row_sum _

theorem even_polynomial :
    ∑ a : EvenClasses K, (X : ℕ[X])^evenWeight a = evenPolynomial (Fintype.card K-1) := by
  have h := even_burnside (fun a : EvenClasses K => (X : ℕ[X])^evenWeight a)
  simp only [even_weight_mk,nsmul_eq_mul] at h
  change ∑ s : EvenPerm, invariantPolynomial K s.val =
    (↑(12 : ℕ) : ℕ[X]) * ∑ a : EvenClasses K, X^evenWeight a at h
  rw [even_fixed_sum,Nat.cast_ofNat] at h
  exact (mul_left_cancel₀ (by norm_num : (12 : ℕ[X]) ≠ 0) h).symm

def evenCount (K : Type*) [Field K] (j : ℕ) :=
  Nat.card {a : EvenClasses K // evenWeight a = j}

theorem even_coefficient (j : ℕ) :
    (evenPolynomial (Fintype.card K-1)).coeff j = evenCount K j := by
  rw [← even_polynomial (K := K),finsetSum_coeff,evenCount,Nat.card_eq_fintype_card,
    Fintype.card_subtype,card_filter]
  simp [coeff_X_pow,eq_comm]

def evenEntries (t : ℕ) : Fin 7 → ℕ := ![1,1,2,4,1+t,t,evenFull t]

theorem even_expansion (t : ℕ) :
    evenPolynomial t = ∑ j : Fin 7, C (evenEntries t j) * X^j.val := by
  simp [Fin.sum_univ_succ,evenEntries,evenPolynomial]
  ring

theorem even_histogram (n : ℕ) :
    evenCount K n =
      if h : n < 7 then evenEntries (Fintype.card K-1) ⟨n,h⟩ else 0 := by
  rw [← even_coefficient,even_expansion,finsetSum_coeff]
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

#print axioms triple_evenFull
#print axioms even_row_sum
#print axioms even_fixed_sum
#print axioms even_polynomial
#print axioms even_coefficient
#print axioms even_expansion
#print axioms even_histogram

end ChebyshevLocal
