import ScaleFibers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Polynomial

def diagonalPolynomial (t : ℕ) : ℕ[X] :=
  C 1*X^0 + C 6*X^1 + C 15*X^2 + C 20*X^3 + C (12+3*t)*X^4 + C (6*t)*X^5 + C (t^2)*X^6

variable [Fintype K]

def invariantPolynomial (K : Type*) [Field K] [Fintype K] (s : FourPerm) :=
  ∑ z : InvariantClasses K s, (X : ℕ[X])^(classSupport z.val).card

def scaleSum (K : Type*) [Field K] [Fintype K] (s : FourPerm) :=
  ∑ g : Scales K, cyclePolynomial (edgePerm s) (edgeWeights g)

theorem scale_polynomial (s : FourPerm) :
    scaleSum K s = C ((Fintype.card K-1)^5) * invariantPolynomial K s := by
  have h := scale_burnside s (fun z : Classes K => (X : ℕ[X])^(classSupport z).card)
  have hp (g : Scales K) :
      ∑ q : TupleFixed (s,g), (X : ℕ[X])^(classSupport (diagClass q.val)).card =
        cyclePolynomial (edgePerm s) (edgeWeights g) := tuple_enumerator (s,g)
  simp only [hp,nsmul_eq_mul] at h
  simpa [scaleSum,invariantPolynomial] using h

theorem invariant_conjugacy (s u : FourPerm) :
    invariantPolynomial K (u⁻¹*s*u) = invariantPolynomial K s := by
  unfold invariantPolynomial
  rw [← Equiv.sum_comp (transportFixed (K := K) s u)
    (fun z => (X : ℕ[X])^(classSupport z.val).card)]
  apply sum_congr rfl
  intro z _
  exact congrArg (fun n : ℕ => (X : ℕ[X])^n) (move_size u z.val)

theorem scale_conjugacy (s u : FourPerm) : scaleSum K (u⁻¹*s*u) = scaleSum K s := by
  rw [scale_polynomial,scale_polynomial,invariant_conjugacy]

theorem all_invariants :
    ∑ s : FourPerm, invariantPolynomial K s = 24 * orbitPolynomial (Fintype.card K-1) := by
  have h := burnside_polynomial (K := K)
  rw [cycleSum,Fintype.sum_prod_type] at h
  change ∑ s : FourPerm, scaleSum K s = _ at h
  simp only [scale_polynomial,← mul_sum] at h
  have ht : 0 < Fintype.card K - 1 := Nat.sub_pos_of_lt Fintype.one_lt_card
  have hn : C ((Fintype.card K-1)^5) ≠ (0 : ℕ[X]) := by
    exact C_ne_zero.mpr (by positivity)
  apply mul_left_cancel₀ hn
  rw [h,tupleNumber,map_mul,map_ofNat]
  ring

theorem invariant_coeff (s : FourPerm) (n : ℕ) :
    (invariantPolynomial K s).coeff n =
      Nat.card {z : InvariantClasses K s // (classSupport z.val).card = n} := by
  rw [invariantPolynomial,finsetSum_coeff,Nat.card_eq_fintype_card,Fintype.card_subtype,card_filter]
  simp [coeff_X_pow,eq_comm]

theorem identity_coeff (n : ℕ) :
    (invariantPolynomial K 1).coeff n = census (Fintype.card K-1) (fun j => if j=n then 1 else 0) := by
  rw [invariantPolynomial,finsetSum_coeff,← class_census (K := K)]
  simp only [coeff_X_pow, @eq_comm ℕ n]
  exact (sum_subtype (p := fun z : Classes K => moveClass 1 z = z)
    univ (by simp [move_one]) (fun z => if (classSupport z).card = n then 1 else 0)).symm

theorem identity_polynomial :
    invariantPolynomial K 1 = diagonalPolynomial (Fintype.card K-1) := by
  ext n
  rw [identity_coeff]
  simp only [census,diagonalPolynomial,coeff_add,coeff_C_mul,coeff_X_pow]
  simp [eq_comm]


#print axioms scale_polynomial
#print axioms invariant_conjugacy
#print axioms scale_conjugacy
#print axioms all_invariants
#print axioms invariant_coeff
#print axioms identity_coeff
#print axioms identity_polynomial

end ChebyshevLocal
