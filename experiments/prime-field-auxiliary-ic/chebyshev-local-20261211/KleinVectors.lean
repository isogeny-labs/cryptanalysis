import KleinMaskCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Polynomial

def singleVectorEntries (t : ℕ) : Fin 7 → ℕ :=
  ![1,0,0,8*t^3,0,0,t^4*Nat.gcd 3 t]

def allVectorEntries (t : ℕ) : Fin 7 → ℕ :=
  ![1,6*t,15*t^2,20*t^3,15*t^4,6*t^5,t^6]

def tripleVectorEntries (t : ℕ) (i : Fin 7) :=
  allVectorEntries t i - singleVectorEntries t i

def vectorRow (v : Fin 7 → ℕ) := ∑ j : Fin 7, C (v j) * (X : ℕ[X])^j.val

theorem vector_row_coeff (v : Fin 7 → ℕ) (n : ℕ) :
    (vectorRow v).coeff n = if h : n < 7 then v ⟨n,h⟩ else 0 := by
  rw [vectorRow,finsetSum_coeff]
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

set_option maxHeartbeats 3000000 in
theorem single_mask_sum (t : ℕ) :
    ∑ S : EdgeSet, C (singleMaskLaw t S.card (completePairs S)) * X^S.card =
      vectorRow (singleVectorEntries t) := by
  rw [← Equiv.sum_comp maskEquiv (fun S =>
    C (singleMaskLaw t S.card (completePairs S)) * X^S.card)]
  simp only [Fintype.sum_prod_type,(mask_data _ _ _ _ _ _).1,
    (mask_data _ _ _ _ _ _).2,Fintype.sum_bool]
  norm_num [Bool.toNat,singleMaskLaw,vectorRow,Fin.sum_univ_succ,singleVectorEntries]
  ring

theorem all_vector_row (t : ℕ) :
    (1+C t*X : ℕ[X])^6 = vectorRow (allVectorEntries t) := by
  simp [vectorRow,Fin.sum_univ_succ,allVectorEntries]
  ring

def triplesKlein (q : Six K) := kleinMultiplicity (evenOf q) = 3

variable [Fintype K]

theorem single_vector_series :
    vectorSeries (staysKlein (K := K)) = vectorRow (singleVectorEntries (Fintype.card K-1)) := by
  rw [series_by_mask,← single_mask_sum]
  simp only [klein_mask_law]

theorem klein_vector_total :
    vectorSeries (staysKlein (K := K)) + vectorSeries (triplesKlein (K := K)) =
      vectorRow (allVectorEntries (Fintype.card K-1)) := by
  rw [series_indicator,series_indicator,← sum_add_distrib,← all_vector_row,← all_vectors (K := K)]
  apply sum_congr rfl
  intro q _
  rcases klein_one_or_three (evenOf q) with h|h <;> simp [staysKlein,triplesKlein,h]

theorem single_vector_histogram (n : ℕ) :
    Nat.card {q : {q : Six K // staysKlein q} // (positions q.val).card = n} =
      if h : n < 7 then singleVectorEntries (Fintype.card K-1) ⟨n,h⟩ else 0 := by
  rw [← series_coeff,single_vector_series,vector_row_coeff]

theorem triple_vector_histogram (n : ℕ) :
    Nat.card {q : {q : Six K // triplesKlein q} // (positions q.val).card = n} =
      if h : n < 7 then tripleVectorEntries (Fintype.card K-1) ⟨n,h⟩ else 0 := by
  have h := congrArg (fun p : ℕ[X] => p.coeff n) (klein_vector_total (K := K))
  simp only [coeff_add,single_vector_series,vector_row_coeff] at h
  rw [← series_coeff]
  unfold tripleVectorEntries
  split at h <;> split <;> omega

#print axioms vector_row_coeff
#print axioms single_mask_sum
#print axioms all_vector_row
#print axioms single_vector_series
#print axioms klein_vector_total
#print axioms single_vector_histogram
#print axioms triple_vector_histogram

end ChebyshevLocal
