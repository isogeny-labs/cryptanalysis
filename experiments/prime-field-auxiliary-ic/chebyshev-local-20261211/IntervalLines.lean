import IntervalProducts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

abbrev SignPoint (u : CubeFiber K h) (S : ThroughSix u.val) :=
  {c : ↥(centralTwos u S) // c ≠ 1}

theorem twos_finite (u : CubeFiber K h) (S : ThroughSix u.val) : Finite ↥(centralTwos u S) :=
  Nat.finite_of_card_ne_zero (by rw [central_twos_card u S]; split <;> decide)

theorem point_count (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2) :
    Nat.card (SignPoint u S) = 3 := by
  let _ := twos_finite u S
  let _ := Fintype.ofFinite ↥(centralTwos u S)
  have he := central_twos_card u S
  rw [ite_eq_right hc,Nat.card_eq_fintype_card] at he
  unfold SignPoint
  rw [Nat.card_eq_fintype_card,Fintype.card_subtype_compl (fun a => a = 1),he]
  simp

theorem point_order (u : CubeFiber K h) (S : ThroughSix u.val) (p : SignPoint u S) :
    orderOf p.val.val = 2 :=
  orderOf_eq_prime p.val.property.2 (fun he => p.property (Subtype.ext he))

theorem point_le (u : CubeFiber K h) (S : ThroughSix u.val) (p : SignPoint u S) :
    Subgroup.zpowers p.val.val ≤ centralTwos u S := Subgroup.zpowers_le.mpr p.val.property

theorem two_power_mem {G : Type*} [Group G] {a b : G} (ho : orderOf a = 2)
    (hb : b ∈ Subgroup.zpowers a) : b = 1 ∨ b = a := by
  obtain ⟨k,rfl⟩ := Subgroup.mem_zpowers_iff.mp hb
  rw [← zpow_mod_orderOf a k,ho]
  have ht : k % (↑(2 : ℕ) : ℤ) = 0 ∨ k % (↑(2 : ℕ) : ℤ) = 1 := by omega
  rcases ht with he|he <;> rw [he] <;> simp

theorem twos_cases (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2)
    {D : Subgroup (Effective H K)} (hd : D ≤ centralTwos u S) :
    D = ⊥ ∨ (∃ p : SignPoint u S, D = Subgroup.zpowers p.val.val) ∨ D = centralTwos u S := by
  let _ := twos_finite u S
  let _ : Finite ↥D := Finite.of_injective (Subgroup.inclusion hd) (Subgroup.inclusion_injective hd)
  have ht := Subgroup.card_dvd_of_le hd
  rw [central_twos_card u S,ite_eq_right hc] at ht
  by_cases hb : D = ⊥
  · exact Or.inl hb
  by_cases he : D = centralTwos u S
  · exact Or.inr (Or.inr he)
  have hl : Nat.card ↥D < 4 := by
    by_contra! hf
    exact he (Subgroup.eq_of_le_of_card_ge hd (by rw [central_twos_card u S,ite_eq_right hc]; exact hf))
  rw [Subgroup.eq_bot_iff_forall] at hb
  push Not at hb
  obtain ⟨c,hm,hn⟩ := hb
  let p : SignPoint u S := ⟨⟨c,hd hm⟩,fun e => hn (congrArg Subtype.val e)⟩
  refine Or.inr (Or.inl ⟨p,Eq.symm (Subgroup.eq_of_le_of_card_ge (Subgroup.zpowers_le.mpr hm) ?_)⟩)
  rw [Nat.card_zpowers,point_order u S p]
  have h3 : Nat.card ↥D ≠ 3 := fun e => (by rw [e] at ht; exact (by decide : ¬ 3 ∣ 4) ht)
  omega

#print axioms twos_finite
#print axioms point_count
#print axioms point_order
#print axioms point_le
#print axioms two_power_mem
#print axioms twos_cases

end Effective
end ChebyshevLocal
