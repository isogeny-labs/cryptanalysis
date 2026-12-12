import MatchingClasses

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def matchingPart (P : MatchingClasses K → Prop) (m : ℕ) :=
  Nat.card {b // matchingMultiplicity b = m ∧ P b}

theorem matching_partition {X : Type*} [Fintype X] (f : X → MatchingClasses K)
    (P : MatchingClasses K → Prop) :
    Nat.card {x // P (f x)} =
      Nat.card {x // matchingMultiplicity (f x) = 1 ∧ P (f x)} +
      Nat.card {x // matchingMultiplicity (f x) = 2 ∧ P (f x)} := by
  rw [← disjoint_count _ _ (fun _ h g =>
    (by decide : (1 : ℕ) ≠ 2) (h.1.symm.trans g.1))]
  apply Nat.card_congr
  apply Equiv.subtypeEquivRight
  intro x
  rw [← or_and_right]
  simp only [matching_one_or_two,true_and]

variable [Fintype K]

theorem matching_total (P : MatchingClasses K → Prop) :
    Nat.card {b // P b} = matchingPart P 1 + matchingPart P 2 :=
  matching_partition id P

theorem matching_lift (P : MatchingClasses K → Prop) (m : ℕ) :
    Nat.card {a // matchingMultiplicity (matchingClass a) = m ∧ P (matchingClass a)} =
      matchingPart P m * m :=
  selected_fibers matchingClass (fun b => matchingMultiplicity b = m ∧ P b) m
    (fun _ h => h.1)

theorem matching_weighted (P : MatchingClasses K → Prop) :
    Nat.card {a // P (matchingClass a)} = matchingPart P 1 + 2 * matchingPart P 2 := by
  rw [matching_partition matchingClass P,matching_lift,matching_lift,mul_one,mul_comm 2]

theorem matching_singletons (P : MatchingClasses K → Prop) :
    matchingPart P 1 = Nat.card {a // byReflection a ∧ P (matchingClass a)} := by
  have h := matching_lift P 1
  rw [mul_one] at h
  rw [← h]
  apply Nat.card_congr
  apply Equiv.subtypeEquivRight
  intro a
  rw [matching_multiplicity]
  split <;> simp_all

def matchingOver (z : JointClasses K) (b : MatchingClasses K) := forgetMatching b = z

def matchingFiberCount (z : JointClasses K) :=
  Nat.card {b // matchingOver z b}

theorem matching_over_single (z : JointClasses K) :
    matchingPart (matchingOver z) 1 = fixedOver byReflection z :=
  matching_singletons (matchingOver z)

theorem matching_over_weighted (z : JointClasses K) :
    jointMultiplicity z = matchingPart (matchingOver z) 1 + 2 * matchingPart (matchingOver z) 2 :=
  matching_weighted (matchingOver z)

-- Entries are (total classes, classes with one Klein class, classes with two).
theorem matching_local (z : JointClasses K) :
    let m := jointMultiplicity z
    (matchingFiberCount z, matchingPart (matchingOver z) 1, matchingPart (matchingOver z) 2) =
      if m = 1 then (1,1,0) else if m = 2 then (1,0,1) else
        if m = 3 then (2,1,1) else (3,0,3) := by
  have hf := matching_over_single z
  rw [reflection_by_size] at hf
  have hw := matching_over_weighted z
  dsimp only
  rw [matchingFiberCount,matching_total]
  rcases refinement_cases z with h|h|h|h <;> simp [h] at hf hw ⊢ <;> omega

#print axioms matching_partition
#print axioms matching_total
#print axioms matching_lift
#print axioms matching_weighted
#print axioms matching_singletons
#print axioms matching_over_single
#print axioms matching_over_weighted
#print axioms matching_local

end ChebyshevLocal
