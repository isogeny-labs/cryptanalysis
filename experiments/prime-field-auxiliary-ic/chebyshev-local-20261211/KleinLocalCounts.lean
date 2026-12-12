import KleinFixedPoints

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

variable [Fintype K]

theorem parity_from_size (z : JointClasses K) :
    parityCount z = 1 ↔ jointMultiplicity z = 1 ∨ jointMultiplicity z = 3 := by
  obtain ⟨a,rfl⟩ := forget_surjective z
  rw [refinement_product]
  rcases parity_cases (forgetEven a) with h|h <;>
    rcases klein_one_or_three a with g|g <;> simp [h,g]

theorem rotation_from_size (a : KleinClasses K) :
    byRotation a ↔ jointMultiplicity (forgetAll a) = 1 ∨ jointMultiplicity (forgetAll a) = 2 := by
  rw [byRotation,← rotation_single,forgetAll,refinement_product]
  rcases parity_cases (forgetEven (forgetKlein a)) with h|h <;>
    rcases klein_one_or_three (forgetKlein a) with g|g <;> simp [h,g]

theorem rotation_restriction (P : KleinClasses K → Prop) (z : JointClasses K) :
    fixedOver (fun a => byRotation a ∧ P a) z =
      if jointMultiplicity z = 1 ∨ jointMultiplicity z = 2 then fixedOver P z else 0 := by
  split
  next h =>
    apply Nat.card_congr
    apply Equiv.subtypeEquivRight
    intro a
    exact ⟨fun g => ⟨g.1.2,g.2⟩,fun g =>
      ⟨⟨(rotation_from_size a).mpr (by rw [g.2]; exact h),g.1⟩,g.2⟩⟩
  next h =>
    have : IsEmpty {a // (byRotation a ∧ P a) ∧ forgetAll a = z} := by
      constructor
      rintro ⟨a,⟨ha,_⟩,rfl⟩
      exact h ((rotation_from_size a).mp ha)
    simp [fixedOver]

theorem rotation_count (z : JointClasses K) :
    fixedOver byRotation z =
      if jointMultiplicity z = 1 ∨ jointMultiplicity z = 2 then jointMultiplicity z else 0 := by
  have h := rotation_restriction (fun _ => True) z
  simp only [and_true,true_and,fixedOver,jointMultiplicity] at h ⊢
  exact h

theorem reflection_by_size (z : JointClasses K) :
    fixedOver byReflection z =
      if jointMultiplicity z = 1 ∨ jointMultiplicity z = 3 then 1 else 0 := by
  simp only [reflection_count,parity_from_size]

theorem common_count (z : JointClasses K) :
    fixedOver byBoth z = if jointMultiplicity z = 1 then 1 else 0 := by
  unfold byBoth
  rw [rotation_restriction,reflection_by_size]
  rcases refinement_cases z with h|h|h|h <;> simp [h]

theorem local_symmetries (z : JointClasses K) :
    let m := jointMultiplicity z
    (fixedOver byRotation z, fixedOver byReflection z, fixedOver byBoth z) =
      if m = 1 then (1,1,1) else if m = 2 then (2,0,0) else
        if m = 3 then (0,1,0) else (0,0,0) := by
  dsimp only
  rw [rotation_count,reflection_by_size,common_count]
  rcases refinement_cases z with h|h|h|h <;> simp [h]

#print axioms parity_from_size
#print axioms rotation_from_size
#print axioms rotation_restriction
#print axioms rotation_count
#print axioms reflection_by_size
#print axioms common_count
#print axioms local_symmetries

end ChebyshevLocal
