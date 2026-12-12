import SixNormalizers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

theorem global_sign_classes (u : CubeFiber K h) (hr : cycleLabel u = unitColor K)
    (w : VertexReversers h) :
    Function.Bijective (throughClass ∘ signSix u hr w) :=
  (through_bijective u).comp (sign_six_bijective u hr w)

theorem empty_family (u : CubeFiber K h)
    (he : ¬ IsConj h.val h.val⁻¹ ∨ cycleLabel u ≠ unitColor K) :
    IsEmpty (SixFamily u.val) := by
  refine ⟨fun S => ?_⟩
  obtain ⟨T,_⟩ := family_through S
  obtain ⟨hp,hr⟩ := (six_exists u).mp ⟨T⟩
  exact he.elim (fun hn => hn hp) (fun hn => hn hr)

variable [Fintype K]

theorem global_six_classes (u : CubeFiber K h) (hc : IsConj h.val h.val⁻¹)
    (hr : cycleLabel u = unitColor K) :
    Nat.card (SixClasses u.val) = Nat.gcd 2 (Fintype.card K-1)^2 := by
  rw [← Nat.card_congr (Equiv.ofBijective _ (through_bijective u)),six_count u hc hr]

theorem global_six_product (u : CubeFiber K h) :
    Nat.card (SixFamily u.val) =
      Nat.card (SixClasses u.val) * (conjSize h.val * (Fintype.card K-1)^2 / 2) := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  exact card_fibers familyClass _ (fun C => (family_fiber C).trans (six_class_size u C))

theorem global_six_total (u : CubeFiber K h) (hc : IsConj h.val h.val⁻¹)
    (hr : cycleLabel u = unitColor K) :
    Nat.card (SixFamily u.val) =
      Nat.gcd 2 (Fintype.card K-1)^2 * conjSize h.val * (Fintype.card K-1)^2 / 2 := by
  obtain ⟨S⟩ := (six_exists u).mpr ⟨hc,hr⟩
  have he := six_class_double u (intoFamily S)
  rw [global_six_product u,global_six_classes u hc hr,mul_assoc _ (conjSize h.val),← he]
  rw [Nat.mul_div_cancel_left _ (by decide : 0 < 2),mul_left_comm _ 2,
    Nat.mul_div_cancel_left _ (by decide : 0 < 2)]

def sixGlobalProfile (x : Effective H K) := (Nat.card (SixClasses x),Nat.card (SixFamily x))

theorem global_six_char_two (u : CubeFiber K h) (hc : IsConj h.val h.val⁻¹)
    (hr : cycleLabel u = unitColor K) (ht : ringChar K = 2) :
    sixGlobalProfile u.val = (1,conjSize h.val * (Fintype.card K-1)^2 / 2) := by
  rw [sixGlobalProfile,global_six_product u,
    ← Nat.card_congr (Equiv.ofBijective _ (through_bijective u)),six_char_two u hc hr ht,one_mul]

theorem global_six_odd (u : CubeFiber K h) (hc : IsConj h.val h.val⁻¹)
    (hr : cycleLabel u = unitColor K) (ht : ringChar K ≠ 2) :
    sixGlobalProfile u.val = (4,2*conjSize h.val * (Fintype.card K-1)^2) := by
  have he := (six_count u hc hr).symm.trans (six_odd u hc hr ht)
  rw [sixGlobalProfile,global_six_classes u hc hr,global_six_total u hc hr,he,
    show 4 = 2*2 by rfl,mul_assoc 2 2,mul_assoc 2 (2 * conjSize h.val),
    Nat.mul_div_cancel_left _ (by decide : 0 < 2)]

theorem global_six_char_three (u : CubeFiber K h) (hc : IsConj h.val h.val⁻¹)
    (ht : ringChar K = 3) :
    sixGlobalProfile u.val = (4,2*conjSize h.val * (Fintype.card K-1)^2) := by
  have hs : Nat.card (CubeSign K) = 1 := by
    rw [cube_signs_card,← full_three_classes,full_three_char_three ht]
  exact global_six_odd u hc ((Nat.card_eq_one_iff_unique.mp hs).1.elim _ _) (by omega)

#print axioms global_sign_classes
#print axioms empty_family
#print axioms global_six_classes
#print axioms global_six_product
#print axioms global_six_total
#print axioms global_six_char_two
#print axioms global_six_odd
#print axioms global_six_char_three

end Effective
end ChebyshevLocal
