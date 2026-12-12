import InverterOrbits

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

theorem central_cycle_empty (x : CubeFiber K h) (ha : ∀ w : H, w*h.val = h.val*w) :
    IsEmpty (Inverters x.val) := by
  apply no_inverters x
  left
  intro hc
  obtain ⟨w,hw⟩ := isConj_iff.mp hc
  rw [ha,mul_inv_cancel_right] at hw
  exact three_not_self (orderOf_eq_prime h.property.1 h.property.2) hw

def inverterProfile (x : Effective H K) :=
  (Nat.card (Inverters x),Nat.card (InverterClasses x))

theorem ineligible_profile (x : CubeFiber K h)
    (he : ¬ IsConj h.val h.val⁻¹ ∨ cycleLabel x ≠ unitColor K) :
    inverterProfile x.val = (0,0) := by
  let _ := no_inverters x he
  have : IsEmpty (InverterClasses x.val) := ⟨fun ⟨_,z,_⟩ => (no_inverters x he).false z⟩
  simp [inverterProfile]

variable [Fintype K]

theorem eligible_profile (x : CubeFiber K h) (hc : IsConj h.val h.val⁻¹)
    (hr : cycleLabel x = unitColor K) :
    let g := Nat.gcd 2 (Fintype.card K-1)
    inverterProfile x.val = (3*g^2,g^2) := by
  obtain ⟨v,hv⟩ := isConj_iff.mp hc
  let w : VertexReversers h := ⟨v,hv⟩
  dsimp only
  rw [inverterProfile,Nat.card_congr (inverterCoords x hr),
    ← Nat.card_congr (Equiv.ofBijective _ (sign_orbit_bijective x hr w)),
    Nat.card_prod,vertex_reversers_card h hc,Nat.card_prod,signs_card,pow_two,mul_comm _ 3]

theorem inverter_char_two (x : CubeFiber K h) (hc : IsConj h.val h.val⁻¹)
    (hr : cycleLabel x = unitColor K) (ht : ringChar K = 2) :
    inverterProfile x.val = (3,1) := by
  have hp : 1 < Fintype.card K := Fintype.one_lt_card
  have hq := FiniteField.even_card_of_char_two ht
  have hm : (Fintype.card K-1)%2 = 1 := by omega
  rw [eligible_profile x hc hr,Nat.gcd_rec,hm]
  rfl

theorem inverter_odd (x : CubeFiber K h) (hc : IsConj h.val h.val⁻¹)
    (hr : cycleLabel x = unitColor K) (ht : ringChar K ≠ 2) :
    inverterProfile x.val = (12,4) := by
  have hq := FiniteField.odd_card_of_char_ne_two ht
  have hm : (Fintype.card K-1)%2 = 0 := by omega
  rw [eligible_profile x hc hr,Nat.gcd_rec,hm]
  rfl

theorem inverter_char_three (x : CubeFiber K h) (hc : IsConj h.val h.val⁻¹)
    (ht : ringChar K = 3) : inverterProfile x.val = (12,4) := by
  have hs : Nat.card (CubeSign K) = 1 := by
    rw [cube_signs_card,← full_three_classes,full_three_char_three ht]
  exact inverter_odd x hc ((Nat.card_eq_one_iff_unique.mp hs).1.elim _ _) (by omega)

#print axioms central_cycle_empty
#print axioms ineligible_profile
#print axioms eligible_profile
#print axioms inverter_char_two
#print axioms inverter_odd
#print axioms inverter_char_three

end Effective
end ChebyshevLocal
