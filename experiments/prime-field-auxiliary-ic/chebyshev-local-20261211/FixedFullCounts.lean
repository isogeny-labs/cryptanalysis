import FixedFullLabels

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def matchingFixes (p : ThreePerm) : ℕ :=
  (if p 0 = 0 then 1 else 0) + (if p 1 = 1 then 1 else 0) + (if p 2 = 2 then 1 else 0)

def matchingNumber (t k : ℕ) : ℕ :=
  if k = 3 then t^2 else if k = 1 then t else Nat.gcd 3 t

theorem matching_cases (p : ThreePerm) :
    matchingFixes p = 3 ∨ matchingFixes p = 1 ∨ matchingFixes p = 0 := by
  obtain ⟨i,rfl⟩ := perm_bijective.2 p
  fin_cases i <;> decide +kernel

variable [Fintype K]

theorem fixed_label_count (p : ThreePerm) :
    Nat.card {x : Labels K // fixes x p} =
      matchingNumber (Fintype.card K-1) (matchingFixes p) := by
  rw [Nat.card_eq_fintype_card,Fintype.card_subtype,← tally_card,tally]
  obtain ⟨i,rfl⟩ := perm_bijective.2 p
  have hc := cyclic_count (K := K)
  rw [Fintype.sum_prod_type] at hc
  rw [Fintype.sum_prod_type]
  have hs (x : Kˣ) : ∑ y : Kˣ, tick (x=y) = 1 := by
    simp_rw [@eq_comm _ x]
    exact tick_unit x
  fin_cases i
  · change ∑ x : Kˣ, ∑ y : Kˣ, tick (fixes (x,y) 1) = (Fintype.card K-1)^2
    simp [fixes,relabel_one,tick,Fintype.card_units,sq]
  · change ∑ x : Kˣ, ∑ y : Kˣ, tick (fixes (x,y) (permList 1)) = Fintype.card K-1
    simp only [trans_first,sum_const,card_univ,smul_eq_mul,← mul_sum,tick_unit,
      mul_one,Fintype.card_units]
  · change ∑ x : Kˣ, ∑ y : Kˣ, tick (fixes (x,y) (permList 2)) = Fintype.card K-1
    simp only [trans_last,tick_unit,sum_const,card_univ,smul_eq_mul,mul_one,Fintype.card_units]
  · change ∑ x : Kˣ, ∑ y : Kˣ, tick (fixes (x,y) (permList 3)) = Fintype.card K-1
    simp only [trans_outer,hs,sum_const,card_univ,smul_eq_mul,mul_one,Fintype.card_units]
  · change ∑ x : Kˣ, ∑ y : Kˣ, tick (fixes (x,y) (permList 4)) =
      Nat.gcd 3 (Fintype.card K-1)
    simp only [fixed_other_cycle]
    exact hc
  · change ∑ x : Kˣ, ∑ y : Kˣ, tick (fixes (x,y) (permList 5)) =
      Nat.gcd 3 (Fintype.card K-1)
    simp only [fixed_cycle]
    exact hc

theorem full_coeff_matching (s : FourPerm) (p : ThreePerm)
    (h : realizes (edgeIndex s) p) :
    (invariantPolynomial K s).coeff 6 =
      matchingNumber (Fintype.card K-1) (matchingFixes p) := by
  rw [full_coeff_labels s p h,fixed_label_count]

theorem full_coeff_average :
    ∑ s : FourPerm, (invariantPolynomial K s).coeff 6 =
      24 * fullNumber (Fintype.card K-1) := by
  rw [← Polynomial.finsetSum_coeff,all_invariants]
  have he : (24 : Polynomial ℕ) = Polynomial.C 24 := by simp
  rw [he,Polynomial.coeff_C_mul,orbit_polynomial_coeff]
  exact congrArg (24 * ·) (all_histogram (K := K)).2.2.2.2.2.2

#print axioms matching_cases
#print axioms fixed_label_count
#print axioms full_coeff_matching
#print axioms full_coeff_average

end ChebyshevLocal
