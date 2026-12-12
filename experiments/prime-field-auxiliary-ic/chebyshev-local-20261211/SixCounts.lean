import SixFusion

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

def signSix (u : CubeFiber K h) (hr : cycleLabel u = unitColor K) (w : VertexReversers h)
    (r : CycleSigns K) : ThroughSix u.val :=
  generatedSix (cube_order u) ((inverterCoords u hr).symm (r,w))

theorem sign_six_bijective (u : CubeFiber K h) (hr : cycleLabel u = unitColor K)
    (w : VertexReversers h) : Function.Bijective (signSix u hr w) := by
  constructor
  · intro r t he
    have heq := (six_eq_iff_related u _ _).mp he
    have ht := (inverter_orbits u hr _ _).mp heq
    simpa only [Equiv.apply_symm_apply] using ht
  · intro S
    obtain ⟨z,rfl⟩ := generated_six_surjective (cube_order u) S
    refine ⟨(inverterCoords u hr z).1,?_⟩
    rw [signSix,six_eq_iff_related,inverter_orbits u hr,Equiv.apply_symm_apply]

theorem six_exists (u : CubeFiber K h) :
    Nonempty (ThroughSix u.val) ↔ IsConj h.val h.val⁻¹ ∧ cycleLabel u = unitColor K := by
  rw [← inverters_nonempty u]
  constructor
  · rintro ⟨S⟩
    obtain ⟨z,_⟩ := generated_six_surjective (cube_order u) S
    exact ⟨z⟩
  · exact fun ⟨z⟩ => ⟨generatedSix (cube_order u) z⟩

theorem no_six (u : CubeFiber K h) (he : ¬ IsConj h.val h.val⁻¹ ∨ cycleLabel u ≠ unitColor K) :
    Nat.card (ThroughSix u.val) = 0 := by
  have : IsEmpty (ThroughSix u.val) := by
    refine ⟨fun S => ?_⟩
    obtain ⟨hp,hr⟩ := (six_exists u).mp ⟨S⟩
    exact he.elim (fun h => h hp) (fun h => h hr)
  simp

variable [Fintype K]

theorem six_count (u : CubeFiber K h) (hc : IsConj h.val h.val⁻¹)
    (hr : cycleLabel u = unitColor K) :
    Nat.card (ThroughSix u.val) = Nat.gcd 2 (Fintype.card K-1)^2 := by
  obtain ⟨v,hv⟩ := isConj_iff.mp hc
  let w : VertexReversers h := ⟨v,hv⟩
  rw [← Nat.card_congr (Equiv.ofBijective _ (sign_six_bijective u hr w)),
    Nat.card_prod,signs_card,pow_two]

theorem six_char_two (u : CubeFiber K h) (hc : IsConj h.val h.val⁻¹)
    (hr : cycleLabel u = unitColor K) (ht : ringChar K = 2) :
    Nat.card (ThroughSix u.val) = 1 := by
  have he := inverter_char_two u hc hr ht
  rw [eligible_profile u hc hr,Prod.mk.injEq] at he
  exact (six_count u hc hr).trans he.2

theorem six_odd (u : CubeFiber K h) (hc : IsConj h.val h.val⁻¹)
    (hr : cycleLabel u = unitColor K) (ht : ringChar K ≠ 2) :
    Nat.card (ThroughSix u.val) = 4 := by
  have he := inverter_odd u hc hr ht
  rw [eligible_profile u hc hr,Prod.mk.injEq] at he
  exact (six_count u hc hr).trans he.2

theorem six_char_three (u : CubeFiber K h) (hc : IsConj h.val h.val⁻¹)
    (ht : ringChar K = 3) : Nat.card (ThroughSix u.val) = 4 := by
  have hs : Nat.card (CubeSign K) = 1 := by
    rw [cube_signs_card,← full_three_classes,full_three_char_three ht]
  exact six_odd u hc ((Nat.card_eq_one_iff_unique.mp hs).1.elim _ _) (by omega)

#print axioms sign_six_bijective
#print axioms six_exists
#print axioms no_six
#print axioms six_count
#print axioms six_char_two
#print axioms six_odd
#print axioms six_char_three

end Effective
end ChebyshevLocal
