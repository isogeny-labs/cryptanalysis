import InversionTotals

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G]

def strong (x : G) := ∃ z : G, orderOf z = 2 ∧ z*x*z⁻¹ = x⁻¹

theorem strong_real {x : G} (hx : strong x) : IsConj x x⁻¹ := by
  obtain ⟨z,_,hz⟩ := hx
  exact isConj_iff.mpr ⟨z,hz⟩

theorem three_not_self {x : G} (hx : orderOf x = 3) : x ≠ x⁻¹ := by
  intro he
  have hd := orderOf_dvd_of_pow_eq_one (show x^2 = 1 by
    rw [pow_two,mul_eq_one_iff_eq_inv.mpr he])
  rw [hx] at hd
  omega

theorem strong_of_square {x z : G} (hx : orderOf x = 3) (hz : z^2 = 1)
    (he : z*x*z⁻¹ = x⁻¹) : strong x := by
  refine ⟨z,orderOf_eq_prime hz ?_,he⟩
  intro hu
  exact three_not_self hx (by simpa [hu] using he)

theorem move_inverter (a : G) {x z : G} (ho : orderOf z = 2) (he : z*x*z⁻¹ = x⁻¹) :
    orderOf (a*z*a⁻¹) = 2 ∧ (a*z*a⁻¹)*(a*x*a⁻¹)*(a*z*a⁻¹)⁻¹ = (a*x*a⁻¹)⁻¹ := by
  constructor
  · exact (MulEquiv.orderOf_eq (MulAut.conj a) z).trans ho
  · simpa only [map_mul,map_inv,MulAut.conj_apply] using congrArg (MulAut.conj a) he

theorem strong_move {x y : G} (h : IsConj x y) (hx : strong x) : strong y := by
  obtain ⟨a,rfl⟩ := isConj_iff.mp h
  obtain ⟨z,ho,he⟩ := hx
  exact ⟨_,move_inverter a ho he⟩

theorem strong_conj {x y : G} (h : IsConj x y) : strong x ↔ strong y :=
  ⟨strong_move h,strong_move h.symm⟩

def flips (s : FourPerm) (c : CubeColors K) := c ∘ s = invColor ∘ c

theorem colored_flip_iff (z : Effective H K) (c : CubeColors K) :
    z * (coloredMap H c).val * z⁻¹ = (coloredMap H c).val⁻¹ ↔
      flips (projection H K z).val⁻¹ c := by
  rw [colored_inverse]
  change z * diagonalMap H K (colorTuple c).val * z⁻¹ =
    diagonalMap H K (colorTuple (invColor ∘ c)).val ↔ _
  rw [diagonal_conjugate_all,diagonal_injective.eq_iff]
  change relabelDiag K (projection H K z).val (colorTuple c).val = _ ↔ _
  have ht := color_transport c (projection H K z).val⁻¹
  rw [inv_inv] at ht
  rw [ht,← Subtype.ext_iff]
  exact (colorEquiv K).symm.injective.eq_iff

theorem strong_colored (H : Subgroup FourPerm) (c : CubeColors K)
    (ho : orderOf (coloredMap H c).val = 3) :
    strong (coloredMap H c).val ↔ ∃ w : H, w^2 = 1 ∧ flips w.val c := by
  constructor
  · rintro ⟨z,hz,he⟩
    refine ⟨(projection H K z)⁻¹,?_,(colored_flip_iff z c).mp he⟩
    rw [inv_pow,← map_pow,((order_two_iff _).mp hz).1,map_one,inv_one]
  · rintro ⟨w,hw,hc⟩
    refine strong_of_square (z := sectionMap H K w⁻¹) ho ?_ ?_
    · rw [← map_pow,inv_pow,hw,inv_one,map_one]
    · rw [colored_flip_iff,projection_section,Subgroup.coe_inv,inv_inv]
      exact hc

#print axioms strong_real
#print axioms three_not_self
#print axioms strong_of_square
#print axioms move_inverter
#print axioms strong_move
#print axioms strong_conj
#print axioms colored_flip_iff
#print axioms strong_colored

end Effective
end ChebyshevLocal
