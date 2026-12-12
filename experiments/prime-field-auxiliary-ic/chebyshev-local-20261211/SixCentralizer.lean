import SixFullGroup

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G] {x : G}

abbrev subCentral (S : Subgroup G) := Subgroup.centralizer (S : Set G)
abbrev subNormal (S : Subgroup G) := Subgroup.normalizer (S : Set G)

theorem six_central_iff (x z a : G) :
    a ∈ subCentral (sixGroup x z) ↔ a*x = x*a ∧ a*z = z*a := by
  rw [subCentral,sixGroup,Subgroup.centralizer_closure,Subgroup.mem_centralizer_iff]
  constructor
  · intro h
    exact ⟨(h x (by simp)).symm,(h z (by simp)).symm⟩
  · rintro ⟨hx,hz⟩ b hb
    rcases (show b = x ∨ b = z from hb) with rfl|rfl
    · exact hx.symm
    · exact hz.symm

theorem commuting_power_trivial (hx : orderOf x = 3) (z : Inverters x) {a : G}
    (he : a*z.val = z.val*a) (ha : a = 1 ∨ a = x ∨ a = x⁻¹) : a = 1 := by
  rcases ha with rfl|rfl|rfl
  · rfl
  · exact (inverter_not_commute hx z he.symm).elim
  · have hc : Commute z.val x⁻¹ := he.symm
    exact (inverter_not_commute hx z (by simpa using hc.inv_right)).elim

theorem six_intersection (hx : orderOf x = 3) (S : ThroughSix x)
    (a : G) (hm : a ∈ S.val) (hc : a ∈ subCentral S.val) : a = 1 := by
  obtain ⟨z,rfl⟩ := generated_six_surjective hx S
  obtain ⟨he,hz⟩ := (six_central_iff _ _ _).mp hc
  rcases (six_elements hx z a).mp hm with h|h|h|h
  · exact h
  · exact commuting_power_trivial hx z hz (Or.inr (Or.inl h))
  · exact commuting_power_trivial hx z hz (Or.inr (Or.inr h))
  · let w : Inverters x := ⟨a,reflection_inverts hx z (y := a) h⟩
    exact (inverter_not_commute hx w he).elim

variable {h : ThreeVertex H}

theorem project_inverter (u : CubeFiber K h) (z : Inverters u.val) :
    projection H K z.val * h.val * (projection H K z.val)⁻¹ = h.val⁻¹ := by
  have he := congrArg (projection H K) z.property.2
  rwa [map_mul,map_mul,map_inv,map_inv,u.property.1] at he

theorem six_central_kernel (u : CubeFiber K h) (S : ThroughSix u.val)
    (a : Effective H K) (ha : a ∈ subCentral S.val) : projection H K a = 1 := by
  obtain ⟨z,rfl⟩ := generated_six_surjective (cube_order u) S
  obtain ⟨hx,hz⟩ := (six_central_iff _ _ _).mp ha
  have he := congrArg (projection H K) hx
  have hw := congrArg (projection H K) hz
  rw [map_mul,map_mul,u.property.1] at he
  rw [map_mul,map_mul] at hw
  let w : Inverters h.val :=
    ⟨_,reversing_order h _ (project_inverter u z),project_inverter u z⟩
  exact commuting_power_trivial (orderOf_eq_prime h.property.1 h.property.2)
    w hw (three_commuters h _ he)

theorem fixed_central_iff (u : CubeFiber K h) (S : ThroughSix u.val) (d : DiagCoords K) :
    diagonalMap H K d ∈ subCentral S.val ↔ d ∈ fixedDiagonal K h.val.val := by
  obtain ⟨z,rfl⟩ := generated_six_surjective (cube_order u) S
  change diagonalMap H K d ∈ subCentral (sixGroup u.val z.val) ↔ _
  rw [six_central_iff,commutes_diagonal,commutes_diagonal,u.property.1]
  exact ⟨And.left,fun hd => ⟨hd,reverse_fixes (h := h) ⟨_,project_inverter u z⟩ d hd⟩⟩

theorem six_central_map (u : CubeFiber K h) (S : ThroughSix u.val) :
    subCentral S.val = (fixedDiagonal K h.val.val).map (diagonalMap H K) := by
  ext a
  rw [Subgroup.mem_map]
  constructor
  · intro ha
    obtain ⟨d,rfl⟩ := (kernel_image a).mp (six_central_kernel u S _ ha)
    exact ⟨d,(fixed_central_iff u S d).mp ha,rfl⟩
  · rintro ⟨d,hd,rfl⟩
    exact (fixed_central_iff u S d).mpr hd

#print axioms six_central_iff
#print axioms commuting_power_trivial
#print axioms six_intersection
#print axioms project_inverter
#print axioms six_central_kernel
#print axioms fixed_central_iff
#print axioms six_central_map

end Effective
end ChebyshevLocal
