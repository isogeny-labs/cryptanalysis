import MatchingFibers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Polynomial

def matchingEntries (t : ℕ) : Fin 7 → ℕ :=
  let h := Nat.gcd 2 t
  ![1,2,4,5,(4+3*t+h)/2,(3*t+h)/2,(t^2+t)/2]

def matchingPairs (t : ℕ) : Fin 7 → ℕ :=
  let h := Nat.gcd 2 t
  ![0,1,2,3,(2+3*t-h)/2,(3*t-h)/2,(t^2-t)/2]

def matchingPolynomial (t : ℕ) : ℕ[X] :=
  let h := Nat.gcd 2 t
  1 + 2*X + 4*X^2 + 5*X^3 + C ((4+3*t+h)/2)*X^4 +
    C ((3*t+h)/2)*X^5 + C ((t^2+t)/2)*X^6

theorem matching_expansion (t : ℕ) :
    matchingPolynomial t = vectorRow (matchingEntries t) := by
  simp [matchingPolynomial,vectorRow,matchingEntries,Fin.sum_univ_succ]
  ring

def matchingCount (K : Type*) [Field K] (n : ℕ) :=
  Nat.card {b : MatchingClasses K // matchingWeight b = n}

def matchingBin (K : Type*) [Field K] (n m : ℕ) :=
  matchingPart (fun b : MatchingClasses K => matchingWeight b = n) m

variable [Fintype K]

theorem matching_single_bin (n : ℕ) :
    matchingBin K n 1 = fixedWeightCount (byReflection (K := K)) n := by
  rw [matchingBin,matching_singletons,fixedWeightCount,
    Nat.card_congr (Equiv.subtypeSubtypeEquivSubtypeInter byReflection
      (fun a : KleinClasses K => kleinWeight a = n))]
  apply Nat.card_congr
  apply Equiv.subtypeEquivRight
  intro a
  rw [matching_weight_mk]

theorem matching_bin_total (n : ℕ) :
    matchingCount K n = matchingBin K n 1 + matchingBin K n 2 :=
  matching_total (fun b : MatchingClasses K => matchingWeight b = n)

theorem matching_bin_weighted (n : ℕ) :
    kleinCount K n = matchingBin K n 1 + 2 * matchingBin K n 2 := by
  have h := matching_weighted (fun b : MatchingClasses K => matchingWeight b = n)
  simp only [matching_weight_mk] at h
  exact h

theorem matching_table_solve (t : ℕ) (i : Fin 7) (u v : ℕ)
    (hu : u = reflectionTable t i) (hv : kleinEntries t i = u + 2*v) :
    u+v = matchingEntries t i ∧ v = matchingPairs t i := by
  fin_cases i <;> norm_num [reflectionTable,kleinEntries,matchingEntries,matchingPairs]
    at hu hv ⊢ <;> omega

theorem matching_histograms (n : ℕ) :
    let t := Fintype.card K-1
    matchingCount K n = atWeight (matchingEntries t) n ∧
    matchingBin K n 1 = atWeight (reflectionTable t) n ∧
    matchingBin K n 2 = atWeight (matchingPairs t) n := by
  dsimp only
  rw [matching_bin_total]
  have hw := matching_bin_weighted (K := K) n
  rw [klein_histogram] at hw
  by_cases h : n < 7
  · let i : Fin 7 := ⟨n,h⟩
    have hu : matchingBin K n 1 = reflectionTable (Fintype.card K-1) i :=
      (matching_single_bin n).trans (fixed_table i).2.1
    simp only [atWeight,dite_eq_left h] at hw ⊢
    obtain ⟨ht,hp⟩ := matching_table_solve _ _ _ _ hu hw
    exact ⟨ht,hu,hp⟩
  · simp only [atWeight,dite_eq_right h] at hw ⊢
    omega

theorem matching_polynomial :
    ∑ b : MatchingClasses K, (X : ℕ[X])^matchingWeight b =
      matchingPolynomial (Fintype.card K-1) := by
  ext n
  rw [matching_expansion,vector_row_coeff,← show matchingCount K n =
    (if h : n < 7 then matchingEntries (Fintype.card K-1) ⟨n,h⟩ else 0) from
      (matching_histograms n).1]
  rw [finsetSum_coeff,matchingCount,Nat.card_eq_fintype_card,Fintype.card_subtype,card_filter]
  simp [coeff_X_pow,eq_comm]

#print axioms matching_expansion
#print axioms matching_single_bin
#print axioms matching_bin_total
#print axioms matching_bin_weighted
#print axioms matching_table_solve
#print axioms matching_histograms
#print axioms matching_polynomial

end ChebyshevLocal
