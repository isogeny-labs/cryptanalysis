import KleinBurnside

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Polynomial

def kleinPolynomial (t : ℕ) : ℕ[X] :=
  1 + 3*X + 6*X^2 + 8*X^3 + C (3+3*t)*X^4 + C (3*t)*X^5 + C (t^2)*X^6

theorem klein_row_sum (t : ℕ) :
    diagonalPolynomial t + 3*doubleSwapPolynomial t = 4 * kleinPolynomial t := by
  simp [diagonalPolynomial,doubleSwapPolynomial,kleinPolynomial]
  ring

variable [Fintype K]

theorem klein_fixed_sum :
    ∑ s : KleinPerm, invariantPolynomial K s.val =
      4 * kleinPolynomial (Fintype.card K-1) := by
  simp only [five_polynomials]
  rw [klein_rows]
  exact klein_row_sum _

theorem klein_polynomial :
    ∑ a : KleinClasses K, (X : ℕ[X])^kleinWeight a = kleinPolynomial (Fintype.card K-1) := by
  have h := klein_burnside (fun a : KleinClasses K => (X : ℕ[X])^kleinWeight a)
  simp only [klein_weight_mk,nsmul_eq_mul] at h
  change ∑ s : KleinPerm, invariantPolynomial K s.val =
    (↑(4 : ℕ) : ℕ[X]) * ∑ a : KleinClasses K, X^kleinWeight a at h
  rw [klein_fixed_sum,Nat.cast_ofNat] at h
  exact (mul_left_cancel₀ (by norm_num : (4 : ℕ[X]) ≠ 0) h).symm

def kleinCount (K : Type*) [Field K] (j : ℕ) :=
  Nat.card {a : KleinClasses K // kleinWeight a = j}

theorem klein_coefficient (j : ℕ) :
    (kleinPolynomial (Fintype.card K-1)).coeff j = kleinCount K j := by
  rw [← klein_polynomial (K := K),finsetSum_coeff,kleinCount,Nat.card_eq_fintype_card,
    Fintype.card_subtype,card_filter]
  simp [coeff_X_pow,eq_comm]

def kleinEntries (t : ℕ) : Fin 7 → ℕ := ![1,3,6,8,3+3*t,3*t,t^2]

theorem klein_expansion (t : ℕ) :
    kleinPolynomial t = ∑ j : Fin 7, C (kleinEntries t j) * X^j.val := by
  simp [Fin.sum_univ_succ,kleinEntries,kleinPolynomial]
  ring

theorem klein_histogram (n : ℕ) :
    kleinCount K n =
      if h : n < 7 then kleinEntries (Fintype.card K-1) ⟨n,h⟩ else 0 := by
  rw [← klein_coefficient,klein_expansion,finsetSum_coeff]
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

#print axioms klein_row_sum
#print axioms klein_fixed_sum
#print axioms klein_polynomial
#print axioms klein_coefficient
#print axioms klein_expansion
#print axioms klein_histogram

end ChebyshevLocal
