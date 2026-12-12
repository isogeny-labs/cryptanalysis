import OddRelabelling

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

abbrev ParityFiber (z : JointClasses K) := {a : EvenClasses K // forgetEven a = z}

def parityCount (z : JointClasses K) := Nat.card (ParityFiber z)

def splitsOrbit (z : JointClasses K) : Prop := parityCount z = 2

theorem parity_count (a : EvenClasses K) :
    parityCount (forgetEven a) = if oddFlip a = a then 1 else 2 := by
  let S : Finset (EvenClasses K) := {a,oddFlip a}
  have he : ParityFiber (forgetEven a) ≃ ↥S := by
    apply Equiv.subtypeEquivRight
    intro b
    simp only [S,forget_fiber_iff,mem_insert,mem_singleton]
  rw [parityCount,Nat.card_congr he,Nat.card_eq_fintype_card,Fintype.card_coe]
  by_cases h : oddFlip a = a
  · simp [S,h]
  · simp [S,h,Ne.symm h]

theorem parity_cases (z : JointClasses K) : parityCount z = 1 ∨ parityCount z = 2 := by
  obtain ⟨a,rfl⟩ := forget_surjective z
  rw [parity_count]
  split <;> simp

theorem single_iff (x : Classes K) :
    parityCount (forgetLabels x) = 1 ↔ oddFixes x := by
  change parityCount (forgetEven (evenClass x)) = 1 ↔ _
  rw [parity_count,← odd_fixed_iff]
  split <;> simp_all

theorem split_iff (x : Classes K) :
    splitsOrbit (forgetLabels x) ↔ ¬ oddFixes x := by
  rw [splitsOrbit,← single_iff]
  have h := parity_cases (forgetLabels x)
  omega

theorem single_vector_iff (q : Six K) :
    parityCount (jointClass q) = 1 ↔
      ∃ s : FourPerm, Equiv.Perm.sign s = -1 ∧ ∃ g : Scales K, rescale g (permSix s q) = q :=
  (single_iff (diagClass q)).trans (odd_vector_iff q)

theorem split_exchange {a b : EvenClasses K} (hf : forgetEven b = forgetEven a)
    (hne : b ≠ a) : oddFlip a = b ∧ oddFlip b = a := by
  have he := ((forget_fiber_iff a b).mp hf).resolve_left hne
  exact ⟨he.symm,by rw [he,odd_involution]⟩

theorem split_odd_pair (a : EvenClasses K) (h : splitsOrbit (forgetEven a)) :
    oddFlip a ≠ a ∧ forgetEven (oddFlip a) = forgetEven a ∧ oddFlip (oddFlip a) = a := by
  rw [splitsOrbit,parity_count] at h
  exact ⟨by intro he; simp [he] at h,odd_forget a,odd_involution a⟩

theorem parity_indicator (z : JointClasses K) :
    parityCount z = 1 + if splitsOrbit z then 1 else 0 := by
  rcases parity_cases z with h|h <;> simp [splitsOrbit,h]

open Polynomial
variable [Fintype K]

def splitEnumerator (K : Type*) [Field K] [Fintype K] :=
  ∑ z : {z : JointClasses K // splitsOrbit z}, (X : ℕ[X])^classWeight z.val

theorem split_partition :
    evenPolynomial (Fintype.card K-1) =
      orbitPolynomial (Fintype.card K-1) + splitEnumerator K := by
  rw [← even_polynomial (K := K),← class_polynomial (K := K),
    ← Fintype.sum_fiberwise (forgetEven (K := K))]
  have h (z : JointClasses K) :
      ∑ a : ParityFiber z, (X : ℕ[X])^evenWeight a.val =
        X^classWeight z + if splitsOrbit z then X^classWeight z else 0 := by
    have he (a : ParityFiber z) : evenWeight a.val = classWeight z := by
      rw [← forget_weight,a.property]
    simp only [he,sum_const,card_univ,← Nat.card_eq_fintype_card]
    change parityCount z • (X : ℕ[X])^classWeight z = _
    rw [parity_indicator]
    split <;> simp [two_mul]
  simp only [h,sum_add_distrib]
  rw [← sum_filter,splitEnumerator]
  congr 1
  exact sum_subtype _ (by simp) (fun z => (X : ℕ[X])^classWeight z)

#print axioms parity_count
#print axioms parity_cases
#print axioms single_iff
#print axioms split_iff
#print axioms single_vector_iff
#print axioms split_exchange
#print axioms split_odd_pair
#print axioms parity_indicator
#print axioms split_partition

end ChebyshevLocal
