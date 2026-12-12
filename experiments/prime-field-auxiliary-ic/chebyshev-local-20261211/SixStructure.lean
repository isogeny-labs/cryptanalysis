import DihedralLift

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G] {x : G}

open DihedralGroup

theorem inverter_not_commute (hx : orderOf x = 3) (z : Inverters x) : ¬ Commute z.val x := by
  intro h
  have he := z.property.2
  rw [h.eq,mul_inv_cancel_right] at he
  exact three_not_self hx he

theorem dihedral_injective (hx : orderOf x = 3) (z : Inverters x) :
    Function.Injective (dihedralHom hx z) := by
  apply (injective_iff_map_eq_one _).mpr
  rintro (i|i) he
  · have hd := orderOf_dvd_of_pow_eq_one (show x^i.val = 1 from he)
    rw [hx] at hd
    have hl := ZMod.val_lt i
    have hi : i.val = 0 := by omega
    rw [(ZMod.val_eq_zero _).mp hi,r_zero]
  · have ht : z.val = (x^i.val)⁻¹ := mul_eq_one_iff_eq_inv.mp he
    exact (inverter_not_commute hx z (ht.symm ▸ ((Commute.refl x).pow_left i.val).inv_left)).elim

def sixIso (hx : orderOf x = 3) (z : Inverters x) :
    DihedralGroup 3 ≃* ↥(sixGroup x z.val) := by
  rw [← dihedral_range hx z]
  exact MonoidHom.ofInjective (dihedral_injective hx z)

theorem six_card (hx : orderOf x = 3) (z : Inverters x) :
    Nat.card (sixGroup x z.val) = 6 := by
  rw [← Nat.card_congr (sixIso hx z).toEquiv,DihedralGroup.nat_card]

theorem six_nonabelian (hx : orderOf x = 3) (z : Inverters x) :
    ¬ IsMulCommutative ↥(sixGroup x z.val) := by
  intro ha
  obtain ⟨hp,hq⟩ := six_members x z.val
  exact inverter_not_commute hx z (congrArg Subtype.val
    (isMulCommutative_iff.mp ha ⟨z.val,hq⟩ ⟨x,hp⟩))

theorem six_elements (hx : orderOf x = 3) (z : Inverters x) (y : G) :
    y ∈ sixGroup x z.val ↔ y = 1 ∨ y = x ∨ y = x⁻¹ ∨
      y = z.val ∨ y = z.val*x ∨ y = z.val*x⁻¹ := by
  have hm (i : ZMod 3) : turn x i = 1 ∨ turn x i = x ∨ turn x i = x⁻¹ := by
    by_cases he : turn x i = 1
    · exact Or.inl he
    · exact Or.inr (three_generators hx he (Subgroup.npow_mem_zpowers _ _))
  constructor
  · rw [← dihedral_range hx z]
    rintro ⟨i,rfl⟩
    cases i with
    | r i =>
      change turn x i = 1 ∨ turn x i = x ∨ turn x i = x⁻¹ ∨ _
      exact (hm i).imp_right (fun h => h.imp_right Or.inl)
    | sr i =>
      right; right; right
      change z.val * turn x i = z.val ∨ z.val * turn x i = z.val*x ∨ z.val * turn x i = z.val*x⁻¹
      rcases hm i with h|h|h <;> simp [h]
  · obtain ⟨hp,hq⟩ := six_members x z.val
    rintro (rfl|rfl|rfl|rfl|rfl|rfl)
    · exact (sixGroup _ _).one_mem
    · exact hp
    · exact (sixGroup _ _).inv_mem hp
    · exact hq
    · exact (sixGroup _ _).mul_mem hq hp
    · exact (sixGroup _ _).mul_mem hq ((sixGroup _ _).inv_mem hp)

#print axioms inverter_not_commute
#print axioms dihedral_injective
#print axioms six_card
#print axioms six_nonabelian
#print axioms six_elements

end Effective
end ChebyshevLocal
