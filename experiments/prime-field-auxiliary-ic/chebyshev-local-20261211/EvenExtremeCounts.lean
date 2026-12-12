import EvenKernel

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

-- Restrict both sides of a constant-fiber count to the selected classes.
theorem selected_fibers {X Y : Type*} [Finite X] [Finite Y]
    (f : X → Y) (P : Y → Prop) (k : ℕ)
    (h : ∀ y, P y → Nat.card {x // f x = y} = k) :
    Nat.card {x // P (f x)} = Nat.card {y // P y} * k := by
  let g : {x // P (f x)} → {y // P y} := fun x => ⟨f x.val,x.property⟩
  apply card_fibers g
  intro y
  refine Eq.trans ?_ (h y.val y.property)
  apply Nat.card_congr
  exact {
    toFun := fun x => ⟨x.val.val,congrArg Subtype.val x.property⟩
    invFun := fun x => ⟨⟨x.val,x.property.symm ▸ y.property⟩,Subtype.ext x.property⟩
    left_inv := fun _ => rfl
    right_inv := fun _ => rfl }

variable [Fintype K]

def evenLargest (a : EvenClasses K) : Prop :=
  Nat.card (EvenVectors a) = 12*(Fintype.card K-1)^4

def extremeSupport (z : JointClasses K) : Prop :=
  classShape z = 7 ∨ (Fintype.card K = 2 ∧ classShape z = 2)

theorem even_largest_iff (a : EvenClasses K) :
    evenLargest a ↔ extremeSupport (forgetEven a) := by
  induction a using Quotient.inductionOn with
  | _ x =>
    induction x using Quotient.inductionOn with
    | _ q => exact even_extreme_cases q

theorem extreme_unsplit (z : JointClasses K) (h : extremeSupport z) :
    parityCount z = 1 := by
  induction z using Quotient.inductionOn with
  | _ q =>
    have he := (even_largest_iff (evenOf q)).mpr h
    exact (parity_cases _).resolve_right ((even_sharp q).2.mp he).2

def evenExtremeNumber (Q : ℕ) := if Q = 2 then 2 else 1

theorem extreme_support_count :
    Nat.card {z : JointClasses K // extremeSupport z} = evenExtremeNumber (Fintype.card K) := by
  unfold extremeSupport evenExtremeNumber
  by_cases h : Fintype.card K = 2
  · simp only [h,true_and]
    rw [disjoint_count _ _ (fun _ ha hb =>
      (by decide : (7 : Fin 11) ≠ 2) (ha.symm.trans hb))]
    exact congrArg₂ (· + ·) (small_count (K := K) 7 (by decide)) (small_count 2 (by decide))
  · simp only [h,false_and,or_false]
    exact small_count 7 (by decide)

theorem largest_even_classes :
    Nat.card {a : EvenClasses K // evenLargest a} = evenExtremeNumber (Fintype.card K) := by
  have he := selected_fibers (forgetEven (K := K)) extremeSupport 1 extreme_unsplit
  rw [extreme_support_count,mul_one] at he
  exact (Nat.card_congr (Equiv.subtypeEquivRight even_largest_iff)).trans he

theorem largest_even_vectors :
    Nat.card {q : Six K // evenVectorSize q = 12*(Fintype.card K-1)^4} =
      evenExtremeNumber (Fintype.card K) * (12*(Fintype.card K-1)^4) := by
  rw [← largest_even_classes (K := K)]
  exact selected_fibers evenOf evenLargest _ (fun _ h => h)

theorem minimal_even_vectors :
    Nat.card {q : Six K // evenFixCount q = Fintype.card K-1} =
      evenExtremeNumber (Fintype.card K) * (12*(Fintype.card K-1)^4) := by
  exact (Nat.card_congr (Equiv.subtypeEquivRight (fun q : Six K =>
    (even_fixing_sharp q).2))).trans largest_even_vectors

#print axioms selected_fibers
#print axioms even_largest_iff
#print axioms extreme_unsplit
#print axioms extreme_support_count
#print axioms largest_even_classes
#print axioms largest_even_vectors
#print axioms minimal_even_vectors

end ChebyshevLocal
