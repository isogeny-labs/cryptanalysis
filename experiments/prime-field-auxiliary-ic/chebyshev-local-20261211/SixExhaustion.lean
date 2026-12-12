import SixReflections

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G] {x : G}

theorem six_has_inverter (hx : orderOf x = 3) (hg : Nat.card G = 6)
    (hn : ¬ IsMulCommutative G) : Nonempty (Inverters x) := by
  let _ : Finite G := Nat.finite_of_card_ne_zero (by omega)
  obtain ⟨z,hz⟩ := exists_prime_orderOf_dvd_card' (G := G) 2 (by rw [hg]; decide)
  have hi : (Subgroup.zpowers x).index = 2 := by
    have he := (Subgroup.zpowers x).index_mul_card
    rw [Nat.card_zpowers,hx,hg] at he
    omega
  have hm := (Subgroup.normal_of_index_eq_two hi).conj_mem x (Subgroup.mem_zpowers x) z
  have he : z*x*z⁻¹ ≠ 1 := by
    intro h
    have ht := isConj_one_left.mp (isConj_iff.mpr ⟨z,h⟩)
    simp [ht] at hx
  rcases three_generators hx he hm with hc|hc
  · have hp : Commute z x := mul_inv_eq_iff_eq_mul.mp hc
    have ho := hp.orderOf_mul_eq_mul_orderOf_of_coprime (by rw [hz,hx]; decide)
    rw [hz,hx] at ho
    let _ : IsCyclic G := isCyclic_of_orderOf_eq_card (z*x) (by rw [ho,hg])
    exact (hn (isMulCommutative_iff.mpr (fun a b => IsCyclic.commGroup.mul_comm a b))).elim
  · exact ⟨⟨z,hz,hc⟩⟩

abbrev ThroughSix (x : G) :=
  {S : Subgroup G // x ∈ S ∧ Nat.card S = 6 ∧ ¬ IsMulCommutative ↥S}

def generatedSix (hx : orderOf x = 3) (z : Inverters x) : ThroughSix x :=
  ⟨sixGroup x z.val,(six_members _ _).1,six_card hx z,six_nonabelian hx z⟩

theorem generated_six_surjective (hx : orderOf x = 3) :
    Function.Surjective (generatedSix hx) := by
  rintro ⟨S,hm,hc,hn⟩
  let y : S := ⟨x,hm⟩
  have hy : orderOf y = 3 := (Subgroup.orderOf_coe y).symm.trans hx
  obtain ⟨z⟩ := six_has_inverter hy hc hn
  let w : Inverters x := ⟨z.val.val,(Subgroup.orderOf_coe _).trans z.property.1,
    congrArg Subtype.val z.property.2⟩
  let _ : Finite S := Nat.finite_of_card_ne_zero (by omega)
  refine ⟨w,Subtype.ext ?_⟩
  change sixGroup x w.val = S
  apply Subgroup.eq_of_le_of_card_ge (six_le.mpr ⟨hm,z.val.property⟩)
  rw [six_card hx w,hc]

theorem generated_six_eq (hx : orderOf x = 3) (z w : Inverters x) :
    generatedSix hx z = generatedSix hx w ↔ w.val ∈ reflectionSet x z.val := by
  rw [Subtype.ext_iff]
  change sixGroup x z.val = sixGroup x w.val ↔ _
  constructor
  · intro h
    apply (six_twos hx z _).mp
    rw [h]
    exact ⟨(six_members _ _).2,w.property.1⟩
  · intro h
    let _ : Finite ↥(sixGroup x z.val) := Nat.finite_of_card_ne_zero (by rw [six_card hx z]; decide)
    symm
    apply Subgroup.eq_of_le_of_card_ge (six_le.mpr ⟨(six_members x z.val).1,
      ((six_twos hx z _).mpr h).1⟩)
    rw [six_card hx z,six_card hx w]

#print axioms six_has_inverter
#print axioms generated_six_surjective
#print axioms generated_six_eq

end Effective
end ChebyshevLocal
