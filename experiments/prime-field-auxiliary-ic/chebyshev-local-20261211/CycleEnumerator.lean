import ExactCycleCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Polynomial
open Function Equiv
variable {I : Type*} (σ : Perm I)
variable [Fintype I] (w : I → Kˣ)

variable [Fintype K]

def fixedEnumerator : ℕ[X] :=
  ∑ v : FixedVectors σ w, X^(nonzeroSet v.val).card

def cyclePolynomial : ℕ[X] :=
  ∏ c : GoodCycle σ w, (1 + C (Fintype.card K-1) * X^cycleLength σ c.val)

def supportTerm (S : Finset (GoodCycle σ w)) : ℕ[X] :=
  C ((Fintype.card K-1)^S.card) * X^(∑ c ∈ S, cycleLength σ c.val)

theorem selected_expansion :
    fixedEnumerator σ w = ∑ S, supportTerm σ w S := by
  rw [fixedEnumerator,← Fintype.sum_fiberwise (selected σ w)]
  apply sum_congr rfl
  intro S _
  have he (v : {v : FixedVectors σ w // selected σ w v = S}) :
      (nonzeroSet v.val.val).card = ∑ c ∈ S, cycleLength σ c.val := by
    rw [fixed_support_size,v.property]
  have hc := selected_count σ w S
  rw [Nat.card_eq_fintype_card] at hc
  simp only [he,sum_const,card_univ,hc,nsmul_eq_mul,supportTerm]
  simp

theorem cycle_expansion :
    cyclePolynomial σ w = ∑ S, supportTerm σ w S := by
  rw [cyclePolynomial,prod_one_add,powerset_univ]
  apply sum_congr rfl
  intro S _
  rw [prod_mul_distrib,prod_const,prod_pow_eq_pow_sum,supportTerm,map_pow]

theorem fixed_enumerator_product : fixedEnumerator σ w = cyclePolynomial σ w :=
  (selected_expansion σ w).trans (cycle_expansion σ w).symm

def fixedAt (n : ℕ) :=
  Nat.card {v : FixedVectors σ w // (nonzeroSet v.val).card = n}

theorem enumerator_coeff (n : ℕ) : (fixedEnumerator σ w).coeff n = fixedAt σ w n := by
  rw [fixedEnumerator,finsetSum_coeff,fixedAt,Nat.card_eq_fintype_card,
    Fintype.card_subtype,card_filter]
  apply sum_congr rfl
  intro v _
  simp only [coeff_X_pow,@eq_comm _ n _]

theorem product_coeff (n : ℕ) : (cyclePolynomial σ w).coeff n = fixedAt σ w n := by
  rw [← fixed_enumerator_product,enumerator_coeff]

theorem support_distribution (n : ℕ) :
    fixedAt σ w n = ∑ S : Finset (GoodCycle σ w),
      if (∑ c ∈ S, cycleLength σ c.val) = n then (Fintype.card K-1)^S.card else 0 := by
  rw [← product_coeff,cycle_expansion,finsetSum_coeff]
  apply sum_congr rfl
  intro S _
  simp only [supportTerm,coeff_C_mul,coeff_X_pow,@eq_comm _ n _]
  split <;> simp

#print axioms selected_expansion
#print axioms cycle_expansion
#print axioms fixed_enumerator_product
#print axioms enumerator_coeff
#print axioms product_coeff
#print axioms support_distribution

end ChebyshevLocal
