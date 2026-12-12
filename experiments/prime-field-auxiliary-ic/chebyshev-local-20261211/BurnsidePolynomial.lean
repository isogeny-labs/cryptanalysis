import BurnsideCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Polynomial

def orbitPolynomial (t : ℕ) : ℕ[X] :=
  1 + X + 2*X^2 + 3*X^3 + C (1+inverseNumber t)*X^4 +
    C (inverseNumber t)*X^5 + C (fullNumber t)*X^6

theorem graph_polynomial (t : ℕ) :
    ∑ n : Fin 11, graphNumber t n • (X : ℕ[X])^graphWeight n = orbitPolynomial t := by
  simp [Fin.sum_univ_succ,graphNumber,graphWeight,orbitPolynomial,nsmul_eq_mul]
  ring

variable [Fintype K]

theorem class_polynomial :
    ∑ z : JointClasses K, (X : ℕ[X])^classWeight z = orbitPolynomial (Fintype.card K-1) := by
  rw [← Fintype.sum_fiberwise (classShape (K := K)),← graph_polynomial]
  apply sum_congr rfl
  intro n _
  have he (z : GraphFiber K n) : classWeight z.val = graphWeight n := by
    rw [classWeight,z.property]
  have hc := graph_count (K := K) n
  rw [Nat.card_eq_fintype_card] at hc
  simp only [he,sum_const,card_univ,hc]

def cycleSum (K : Type*) [Field K] [Fintype K] : ℕ[X] :=
  ∑ p : Transforms K, cyclePolynomial (edgePerm p.1) (edgeWeights p.2)

theorem burnside_polynomial :
    cycleSum K = C (tupleNumber K) * orbitPolynomial (Fintype.card K-1) := by
  have h := weighted_burnside (fun z : JointClasses K => (X : ℕ[X])^classWeight z)
  rw [class_polynomial,nsmul_eq_mul] at h
  have hp (p : Transforms K) :
      ∑ q : TupleFixed p, (X : ℕ[X])^classWeight (jointClass q.val) =
        cyclePolynomial (edgePerm p.1) (edgeWeights p.2) := by
    simp only [weight_mk]
    exact tuple_enumerator p
  simp only [hp] at h
  simpa [cycleSum] using h

theorem cycle_sum_coeff (m : ℕ) :
    (cycleSum K).coeff m = tupleNumber K * jointCount K m := by
  rw [cycleSum,finsetSum_coeff]
  simp only [tuple_coefficient]
  exact weight_burnside m

theorem orbit_polynomial_coeff (m : ℕ) :
    (orbitPolynomial (Fintype.card K-1)).coeff m = jointCount K m := by
  have h := cycle_sum_coeff (K := K) m
  rw [burnside_polynomial,coeff_C_mul] at h
  have ht : 0 < Fintype.card K - 1 := Nat.sub_pos_of_lt Fintype.one_lt_card
  exact Nat.eq_of_mul_eq_mul_left (show 0 < tupleNumber K by unfold tupleNumber; positivity) h

theorem endpoint_coefficients :
    (cycleSum K).coeff 0 = tupleNumber K ∧
    (cycleSum K).coeff 6 = tupleNumber K * fullNumber (Fintype.card K-1) := by
  rw [cycle_sum_coeff,cycle_sum_coeff,(all_histogram (K := K)).1,
    (all_histogram (K := K)).2.2.2.2.2.2,mul_one]
  exact ⟨rfl,rfl⟩

#print axioms graph_polynomial
#print axioms class_polynomial
#print axioms burnside_polynomial
#print axioms cycle_sum_coeff
#print axioms orbit_polynomial_coeff
#print axioms endpoint_coefficients

end ChebyshevLocal
