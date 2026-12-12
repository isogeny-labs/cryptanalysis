import InvolutionClasses

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

abbrev UnitClass (K : Type*) [Field K] := Kˣ ⧸ (powMonoidHom (α := Kˣ) 2).range

def unitClass (c : Kˣ) : UnitClass K := QuotientGroup.mk c

theorem unitClass_eq (c d : Kˣ) :
    unitClass c = unitClass d ↔ ∃ z : Kˣ, d = c*z^2 := by
  rw [unitClass,unitClass,QuotientGroup.eq]
  change (∃ z : Kˣ, z^2 = c⁻¹*d) ↔ _
  exact exists_congr fun z => by rw [eq_comm,inv_mul_eq_iff_eq_mul]

def classUnit (q : UnitClass K) : Kˣ :=
  if q = unitClass 1 then 1 else Quotient.out q

theorem classUnit_spec (q : UnitClass K) : unitClass (classUnit q) = q := by
  unfold classUnit
  split
  · exact ‹q = unitClass 1›.symm
  · exact Quotient.out_eq q

theorem classUnit_one : classUnit (unitClass (1 : Kˣ)) = 1 := by
  simp [classUnit]

variable [Fintype K]

theorem unitClass_card : Nat.card (UnitClass K) = Nat.gcd 2 (Fintype.card K-1) := by
  let S := (powMonoidHom (α := Kˣ) 2).range
  have hp : 0 < Nat.card S := Nat.card_pos
  apply Nat.eq_of_mul_eq_mul_left hp
  rw [show Nat.card (UnitClass K) = S.index from S.index_eq_card.symm,S.card_mul_index]
  unfold S
  rw [IsCyclic.card_powMonoidHom_range,Nat.card_eq_fintype_card (α := Kˣ),
    Fintype.card_units,Nat.gcd_comm 2,Nat.div_mul_cancel (Nat.gcd_dvd_left _ _)]

theorem unitClass_even (h : Fintype.card K % 2 = 0) : Subsingleton (UnitClass K) := by
  have hp : 1 < Fintype.card K := Fintype.one_lt_card
  have hm : (Fintype.card K-1) % 2 = 1 := by omega
  apply (Nat.card_eq_one_iff_unique.mp ?_).1
  rw [unitClass_card,Nat.gcd_rec,hm]
  decide

theorem unitClass_binary (h : Fintype.card K = 2) : Subsingleton (UnitClass K) :=
  unitClass_even (by rw [h])

theorem unitClass_char_two (h : ringChar K = 2) (c : Kˣ) : ∃ z : Kˣ, c = z^2 := by
  have he := (unitClass_even (FiniteField.even_card_of_char_two h)).allEq
    (unitClass 1) (unitClass c)
  simpa only [one_mul] using (unitClass_eq _ _).mp he

theorem unitClass_odd (h : ringChar K ≠ 2) : Nat.card (UnitClass K) = 2 := by
  have ho := FiniteField.odd_card_of_char_ne_two h
  have hm : (Fintype.card K-1) % 2 = 0 := by omega
  rw [unitClass_card,Nat.gcd_rec,hm]
  decide

theorem odd_representatives (h : ringChar K ≠ 2) :
    ∃ n : Kˣ, unitClass n ≠ unitClass 1 ∧
      ∀ q : UnitClass K, classUnit q = 1 ∨ classUnit q = n := by
  let _ := Fintype.ofFinite (UnitClass K)
  have hc := unitClass_odd h
  rw [Nat.card_eq_fintype_card] at hc
  have hn : ∃ q : UnitClass K, q ≠ unitClass 1 := by
    by_contra! he
    have hs : Subsingleton (UnitClass K) := ⟨fun a b => (he a).trans (he b).symm⟩
    have := Fintype.card_le_one_iff_subsingleton.mpr hs
    omega
  obtain ⟨q,hq⟩ := hn
  have hu : ({unitClass 1,q} : Finset (UnitClass K)) = univ := by
    apply eq_of_subset_of_card_le (subset_univ _)
    simp [hc,Ne.symm hq]
  refine ⟨classUnit q,by rwa [classUnit_spec],fun p => ?_⟩
  have hm := mem_univ p
  rw [← hu,mem_insert,mem_singleton] at hm
  rcases hm with rfl|rfl
  · exact Or.inl classUnit_one
  · exact Or.inr rfl

#print axioms unitClass_eq
#print axioms classUnit_spec
#print axioms classUnit_one
#print axioms unitClass_card
#print axioms unitClass_even
#print axioms unitClass_binary
#print axioms unitClass_char_two
#print axioms unitClass_odd
#print axioms odd_representatives

end Effective
end ChebyshevLocal
