import SplitMaskCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Polynomial

variable [Fintype K]

def vectorSeries (P : Six K → Prop) : ℕ[X] :=
  ∑ q : {q : Six K // P q}, X^(positions q.val).card

theorem series_indicator (P : Six K → Prop) :
    vectorSeries P = ∑ q : Six K, if P q then X^(positions q).card else 0 := by
  rw [vectorSeries,← sum_filter]
  exact (sum_subtype _ (by simp) (fun q => (X : ℕ[X])^(positions q).card)).symm

theorem series_coeff (P : Six K → Prop) (n : ℕ) :
    (vectorSeries P).coeff n =
      Nat.card {q : {q : Six K // P q} // (positions q.val).card = n} := by
  rw [vectorSeries,finsetSum_coeff,Nat.card_eq_fintype_card,Fintype.card_subtype,card_filter]
  simp [coeff_X_pow,eq_comm]

theorem series_by_mask (P : Six K → Prop) :
    vectorSeries P = ∑ S : EdgeSet,
      C (∑ q : MaskVectors K S, tick (P q.val)) * X^S.card := by
  rw [series_indicator,← Fintype.sum_fiberwise (positions (K := K))]
  apply sum_congr rfl
  intro S _
  rw [map_sum,sum_mul]
  apply sum_congr rfl
  intro q _
  rw [q.property]
  by_cases hp : P q.val <;> simp [hp,tick]

def inSplit (q : Six K) := splitsOrbit (jointClass q)

theorem split_vectors :
    vectorSeries (inSplit (K := K)) = splitVectorPolynomial (Fintype.card K-1) := by
  rw [series_by_mask,← split_mask_sum]
  apply sum_congr rfl
  intro S _
  rw [← split_on_mask (K := K)]
  rfl

theorem all_vectors :
    ∑ q : Six K, (X : ℕ[X])^(positions q).card = (1+C (Fintype.card K-1)*X)^6 := by
  rw [← Fintype.sum_fiberwise (positions (K := K)),← all_mask_sum]
  apply sum_congr rfl
  intro S _
  have he (q : MaskVectors K S) :
      (X : ℕ[X])^(positions q.val).card = X^S.card := by rw [q.property]
  simp only [he,sum_const,card_univ,← Nat.card_eq_fintype_card,vectors_on,nsmul_eq_mul]
  simp

theorem complementary_vectors :
    splitVectorPolynomial (Fintype.card K-1) + vectorSeries (fun q : Six K => ¬ inSplit q) =
      (1+C (Fintype.card K-1)*X)^6 := by
  rw [← split_vectors (K := K),series_indicator,series_indicator,← sum_add_distrib,
    ← all_vectors (K := K)]
  apply sum_congr rfl
  intro q _
  by_cases h : inSplit q <;> simp [h]

def splitVectorEntries (t : ℕ) : Fin 7 → ℕ :=
  ![0,0,0,12*t^3,3*t^3*(t-Nat.gcd 2 t),6*t^4*(t-Nat.gcd 2 t),t^4*(t-1)*(t-2)]

theorem split_vector_expansion (t : ℕ) :
    splitVectorPolynomial t = ∑ j : Fin 7, C (splitVectorEntries t j) * X^j.val := by
  simp [Fin.sum_univ_succ,splitVectorEntries,splitVectorPolynomial]
  ring

theorem split_vector_histogram (n : ℕ) :
    Nat.card {q : {q : Six K // inSplit q} // (positions q.val).card = n} =
      if h : n < 7 then splitVectorEntries (Fintype.card K-1) ⟨n,h⟩ else 0 := by
  rw [← series_coeff,split_vectors,split_vector_expansion,finsetSum_coeff]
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

#print axioms series_indicator
#print axioms series_coeff
#print axioms series_by_mask
#print axioms split_vectors
#print axioms all_vectors
#print axioms complementary_vectors
#print axioms split_vector_expansion
#print axioms split_vector_histogram

end ChebyshevLocal
