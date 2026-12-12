import SharpOrbits

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def orbitMass : JointClasses K → ℕ :=
  Quotient.lift jointSize (fun _ _ h => joint_size_congr ((joint_eq _ _).mpr h))

variable [Fintype K]

def isLargest (z : JointClasses K) : Prop :=
  orbitMass z = 12*(Fintype.card K-1)^4

theorem largest_mk (q : Six K) :
    isLargest (jointClass q) ↔ jointSize q = 12*(Fintype.card K-1)^4 := Iff.rfl

-- Weight each fixed unit twice, so each inversion orbit contributes twice.
theorem weighted_inverse (f : InverseClasses K → ℕ) :
    2 * ∑ z, f z = ∑ x : Kˣ, (1 + tick (x^2=1)) * f (invClass x) := by
  have he (z : InverseClasses K) :
      2 * f z = ∑ x : Kˣ, tick (invClass x = z) * (1 + tick (x^2=1)) * f z := by
    rw [← sum_mul,inverse_weight]
  rw [mul_sum]
  simp_rw [he]
  rw [sum_comm]
  apply sum_congr rfl
  intro x _
  rw [sum_eq_single_of_mem (invClass x) (mem_univ _)]
  · simp [tick]
  · intro z _ h
    simp [tick,Ne.symm h]

variable [DecidableEq K]

theorem diamond_largest (x : Kˣ) :
    isLargest (doubleFiber true (invClass x)).val ↔ x^2 ≠ 1 := by
  change jointSize (doubleVec true x) = 12*(Fintype.card K-1)^4 ↔ _
  rw [double_joint_size]
  change 6*(Fintype.card K-1)^4 * reciprocalWidth x = _ ↔ _
  have ht : 0 < Fintype.card K-1 := Nat.sub_pos_of_lt Fintype.one_lt_card
  have hp : 0 < (Fintype.card K-1)^4 := pow_pos ht _
  unfold reciprocalWidth
  split
  next h => simp only [h,ne_eq,not_true_eq_false,iff_false,mul_one]; omega
  next h => exact ⟨fun _ => h,fun _ => by ring⟩

theorem diamond_extrema :
    let t := Fintype.card K-1
    ∑ z : GraphFiber K 9, tick (isLargest z.val) = (t-Nat.gcd 2 t)/2 := by
  let f : InverseClasses K → ℕ := fun z => tick (isLargest (doubleFiber true z).val)
  have he (x : Kˣ) : (1 + tick (x^2=1)) * f (invClass x) + tick (x^2=1) = 1 := by
    by_cases h : x^2=1 <;> simp [f,tick,diamond_largest,h]
  have hc := sum_congr (s₁ := univ) rfl (fun x : Kˣ => fun _ => he x)
  have hI : (∑ x : Kˣ, (1 + tick (x^2=1)) * f (invClass x)) = 2 * ∑ z, f z := by
    convert (weighted_inverse f).symm using 1 <;> congr 3 <;> apply Subsingleton.elim
  have hS : ∑ x : Kˣ, tick (x^2=1) = Nat.gcd 2 (Fintype.card K-1) := by
    convert square_unit_count (K := K) using 1
    congr 3
    apply Subsingleton.elim
  rw [sum_add_distrib,hI,hS,sum_const,card_univ,
    Fintype.card_units,smul_eq_mul,mul_one] at hc
  let e : InverseClasses K ≃ GraphFiber K 9 := Equiv.ofBijective _ (double_bijective (K := K) true)
  dsimp only
  rw [← Equiv.sum_comp e (fun z => tick (isLargest z.val))]
  change ∑ z, f z = _
  omega

#print axioms largest_mk
#print axioms weighted_inverse
#print axioms diamond_largest
#print axioms diamond_extrema

end ChebyshevLocal
