import LocalTotals

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
universe u
variable {K : Type u} [Field K]

-- Integrate any natural-valued function of the actual cardinal dimension.
def dimensionLaw (Q : ℕ) (f : Cardinal.{u} → ℕ) :=
  let t := Q-1
  (4*t^3+t^4)*Q^11*f 6 + 6*t^3*Q^10*f 7 + (4*t*Q^11+6*t^2*Q^10)*f 8 +
    nFour Q*Q^5*f 10 + nThree Q*Q^5*f 11 + nTwo Q*Q^5*f 12 +
    (Q^4-1)*Q*f 14 + t*f 15 + f 16

variable [Fintype K]

theorem residual_sum (f : Cardinal.{u} → ℕ) :
    ∑ c : Four K, ∑ d : K, f (residual c d) =
      let Q := Fintype.card K
      (Q^4-1)*Q*f 14 + (Q-1)*f 15 + f 16 := by
  have h (c : Four K) (d : K) : f (residual c d) =
      tick (c ≠ 0)*f 14 + tick (c = 0)*(tick (d ≠ 0)*f 15 + tick (d = 0)*f 16) := by
    by_cases hc : c = 0 <;> by_cases hd : d = 0 <;> simp [tick, residual, hc, hd]
  have zero {X : Type u} [Zero X] [Fintype X] : ∑ x : X, tick (x = 0) = 1 := by
    rw [sum_eq_single (0 : X)]
    · simp [tick]
    · intro x _ hx; simp [tick, hx]
    · simp
  simp_rw [h, sum_add_distrib, ← mul_sum, sum_add_distrib, ← sum_mul, zero, count_ne]
  simp [Four, Idx]
  ring

omit [Field K] in
theorem total_inputs : Fintype.card (CoeffData K) = (Fintype.card K)^15 := by
  simp [CoeffData, Four, Six, Idx]
  ring

section Point
variable (hQ : Odd (Fintype.card K)) (s : ℕ) (x : Four K)
  (ht : ∀ i, towerValue s (x i) = 1) (hx : ∀ i, x i ^ 2 ≠ 1)
include hQ ht hx

theorem dimension_sum (f : Cardinal.{u} → ℕ) :
    ∑ v : CoeffData K, f (localDim s x v) = dimensionLaw (Fintype.card K) f := by
  let e : (Four K × K) × Four K × Six K ≃ CoeffData K :=
    { toFun := fun v => (v.2.1,v.2.2,v.1)
      invFun := fun v => (v.2.2,v.1,v.2.1)
      left_inv := fun _ => rfl
      right_inv := fun _ => rfl }
  rw [← Equiv.sum_comp e (fun v => f (localDim s x v))]
  simp only [Fintype.sum_prod_type, e, Equiv.coe_fn_mk]
  simp_rw [fixed_higher (odd_two hQ) s x ht hx, sum_add_distrib, residual_sum]
  simp [dimensionLaw, bulk, Four, Idx]
  ring

theorem law_total :
    dimensionLaw (Fintype.card K) (fun _ : Cardinal.{u} => 1) = (Fintype.card K)^15 := by
  rw [← dimension_sum hQ s x ht hx]
  rw [sum_const, card_univ, total_inputs, smul_eq_mul, mul_one]

def dimCount (s : ℕ) (x : Four K) (n : Cardinal.{u}) :=
  tally (fun v : CoeffData K => localDim s x v = n)

theorem dimension_frequencies :
    let Q := Fintype.card K
    let t := Q-1
    dimCount s x 6 = (4*t^3+t^4)*Q^11 ∧
    dimCount s x 7 = 6*t^3*Q^10 ∧
    dimCount s x 8 = (4*t*Q^11+6*t^2*Q^10) ∧
    dimCount s x 10 = nFour Q*Q^5 ∧
    dimCount s x 11 = nThree Q*Q^5 ∧
    dimCount s x 12 = nTwo Q*Q^5 ∧
    dimCount s x 14 = (Q^4-1)*Q ∧
    dimCount s x 15 = t ∧
    dimCount s x 16 = 1 := by
  have h (n : Cardinal.{u}) : dimCount s x n =
      dimensionLaw (Fintype.card K) (fun m => tick (m = n)) :=
    dimension_sum hQ s x ht hx (fun m => tick (m = n))
  simp only [h]
  norm_num [dimensionLaw, tick]

theorem excluded (n : Cardinal.{u}) (hn : ¬Allowed n) : dimCount s x n = 0 := by
  apply sum_eq_zero
  intro v _
  have h : localDim s x v ≠ n := fun he =>
    hn (necessary (odd_two hQ) s x ht hx ⟨coupling v,coupling_zero v,he⟩)
  simp [tick, h]

end Point

#print axioms residual_sum
#print axioms total_inputs
#print axioms dimension_sum
#print axioms law_total
#print axioms dimension_frequencies
#print axioms excluded

end ChebyshevLocal
