import CyclicGenerators

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

-- A sum over a subset expressed as an indicator on the ambient type.
theorem predicate_card {A : Type*} [Fintype A] (p : A → Prop) [DecidablePred p] :
    Nat.card {a // p a} = ∑ a, if p a then 1 else 0 := by
  rw [Nat.card_eq_fintype_card,Fintype.card_subtype,sum_boole,Nat.cast_id]

theorem pair_count {A B : Type*} [Fintype A] [Fintype B] (f : A → B) (r : A → A)
    (hr : Function.Involutive r) (hf : Function.Surjective f)
    (he : ∀ x y, f x = f y ↔ x = y ∨ x = r y) :
    2 * Nat.card B = Nat.card A + Nat.card {a // a = r a} := by
  let weight := fun a : A => 1 + if a = r a then 1 else 0
  have hw (b : B) : (∑ a, if f a = b then weight a else 0) = 2 := by
    obtain ⟨y,rfl⟩ := hf b
    have hv (a : A) : (if f a = f y then weight a else 0) =
        (if a = y then 1 else 0) + (if a = r y then 1 else 0) := by
      unfold weight
      simp only [he]
      by_cases h : a = y
      · subst a
        simp
      by_cases k : a = r y
      · subst a
        simp [hr y,h]
      simp [h,k]
    simp only [hv,sum_add_distrib]
    simp
  rw [predicate_card,Nat.card_eq_fintype_card,Nat.card_eq_fintype_card]
  calc
    _ = ∑ b, ∑ a, if f a = b then weight a else 0 := by simp [hw,mul_comm]
    _ = ∑ a, weight a := by rw [sum_comm]; simp
    _ = _ := by simp [weight,sum_add_distrib]

abbrev RealThrees (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  {C : AllThrees H K // realClass C.val}

theorem three_group_total (H : Subgroup FourPerm) [Fintype K] :
    2 * Nat.card (ThreeGroups H K) = Nat.card (AllThrees H K) + Nat.card (RealThrees H K) := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  let _ : Finite (ConjClasses (Effective H K)) := Finite.of_surjective _ ConjClasses.mk_surjective
  let _ := Fintype.ofFinite (AllThrees H K)
  let f : AllThrees H K → ThreeGroups H K := fun C => ⟨threeGroup C,C,rfl⟩
  have hf : Function.Surjective f := by rintro ⟨_,C,rfl⟩; exact ⟨C,rfl⟩
  let _ := Fintype.ofSurjective f hf
  have hr : Function.Involutive (reverseThree (H := H) (K := K)) :=
    fun C => Subtype.ext (inverse_twice C.val)
  have he (C D : AllThrees H K) : f C = f D ↔ C = D ∨ C = reverseThree D :=
    Subtype.ext_iff.trans (three_group_eq C D)
  rw [pair_count f reverseThree hr hf he]
  congr 1
  exact Nat.card_congr (Equiv.subtypeEquivRight (fun _ => Subtype.ext_iff))

#print axioms predicate_card
#print axioms pair_count
#print axioms three_group_total

end Effective
end ChebyshevLocal
