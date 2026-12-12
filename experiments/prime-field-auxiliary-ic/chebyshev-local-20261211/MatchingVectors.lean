import MatchingMaskCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Polynomial

def intactEntries (t : ℕ) : Fin 7 → ℕ :=
  let h := Nat.gcd 2 t
  ![1,2*t,5*t^2,8*t^3,4*t^4+h*t^3,2*h*t^4,t^5]

def pairedEntries (t : ℕ) (i : Fin 7) :=
  allVectorEntries t i - intactEntries t i

def pairedMatching (q : Six K) := matchingMultiplicity (matchingOf q) = 2

theorem intact_singleton (q : Six K) :
    matchingMultiplicity (matchingOf q) = 1 ↔ intactMatching q := by
  rw [matchingOf,matching_multiplicity,intactMatching]
  split <;> simp_all

theorem paired_complement (q : Six K) : pairedMatching q ↔ ¬ intactMatching q := by
  rw [pairedMatching,← intact_singleton]
  have h := matching_one_or_two (matchingOf q)
  omega

theorem balanced_pattern (a b c d e f : Bool) :
    balancedEdges (maskEquiv (a,b,c,d,e,f)) ↔ b.toNat + e.toNat = c.toNat + d.toNat := by
  change balancedEdges (bitSet _) ↔ _
  simp [balancedEdges,bitSet_mem,edgeMask]

set_option maxHeartbeats 4000000 in
theorem matching_mask_sum (t : ℕ) :
    ∑ S : EdgeSet, C (matchingMaskLaw t S) * X^S.card = vectorRow (intactEntries t) := by
  rw [← Equiv.sum_comp maskEquiv (fun S => C (matchingMaskLaw t S) * X^S.card)]
  simp only [Fintype.sum_prod_type,matchingMaskLaw,balanced_pattern,
    (mask_data _ _ _ _ _ _).1,(mask_data _ _ _ _ _ _).2,Fintype.sum_bool]
  norm_num [Bool.toNat,matchingLabelCount,vectorRow,Fin.sum_univ_succ,intactEntries]
  ring

variable [Fintype K]

theorem intact_series :
    vectorSeries (intactMatching (K := K)) = vectorRow (intactEntries (Fintype.card K-1)) := by
  rw [series_by_mask,← matching_mask_sum]
  simp only [matching_mask_count]

theorem matching_vector_total :
    vectorSeries (intactMatching (K := K)) + vectorSeries (pairedMatching (K := K)) =
      vectorRow (allVectorEntries (Fintype.card K-1)) := by
  rw [series_indicator,series_indicator,← sum_add_distrib,← all_vector_row,← all_vectors (K := K)]
  apply sum_congr rfl
  intro q _
  by_cases h : intactMatching q <;> simp [paired_complement,h]

theorem intact_histogram (n : ℕ) :
    Nat.card {q : {q : Six K // intactMatching q} // (positions q.val).card = n} =
      atWeight (intactEntries (Fintype.card K-1)) n := by
  rw [← series_coeff,intact_series,vector_row_coeff,atWeight]

theorem paired_histogram (n : ℕ) :
    Nat.card {q : {q : Six K // pairedMatching q} // (positions q.val).card = n} =
      atWeight (pairedEntries (Fintype.card K-1)) n := by
  have h := congrArg (fun p : ℕ[X] => p.coeff n) (matching_vector_total (K := K))
  simp only [coeff_add,intact_series,vector_row_coeff] at h
  rw [← series_coeff,atWeight]
  unfold pairedEntries
  split at h <;> split <;> omega

#print axioms intact_singleton
#print axioms paired_complement
#print axioms balanced_pattern
#print axioms matching_mask_sum
#print axioms intact_series
#print axioms matching_vector_total
#print axioms intact_histogram
#print axioms paired_histogram

end ChebyshevLocal
