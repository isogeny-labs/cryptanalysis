import SixGlobalCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex ⊤}

theorem all_three_vertices_conj (a b : ThreeVertex ⊤) : IsConj a.val b.val :=
  ConjClasses.mk_eq_mk_iff_isConj.mp (congrArg Subtype.val
    ((Nat.card_eq_one_iff_unique.mp full_three_vertex_count).1.elim (vertexThree a) (vertexThree b)))

-- In the full vertex group one eligible lift captures every subgroup
-- of this type, regardless of which projected three-cycle it contains.
theorem full_meeting_iff (u : CubeFiber K h) (hr : cycleLabel u = unitColor K)
    (S : Subgroup (Effective ⊤ K)) (hs : Nat.card S = 6) (hn : ¬ IsMulCommutative ↥S) :
    (∃ y, IsConj u.val y ∧ y ∈ S) ↔
      ∃ y ∈ S, orderOf y = 3 ∧ projection ⊤ K y ≠ 1 := by
  constructor
  · rintro ⟨y,hy,hm⟩
    refine ⟨y,hm,(conjugate_order hy).trans (cube_order u),?_⟩
    intro he
    have hp := conjugate_projection hy
    rw [he,u.property.1] at hp
    exact h.property.2 (isConj_one_left.mp hp)
  · rintro ⟨y,hm,ho,hp⟩
    let k := asThreeVertex (H := ⊤) (K := K) ⟨y,ho,hp⟩
    let v : CubeFiber K k := ⟨y,rfl,projected_cube ho⟩
    have hv := ((six_exists v).mp ⟨⟨S,hm,hs,hn⟩⟩).2
    exact ⟨y,(cycle_full_iff u v).mpr ⟨all_three_vertices_conj h k,hr.trans hv.symm⟩,hm⟩

variable [Fintype K]

theorem full_six_class_size (u : CubeFiber K h) (C : SixClasses u.val) :
    Nat.card C.val = 4*(Fintype.card K-1)^2 := by
  rw [six_class_size u,full_three_vertex_size,show 8 = 2*4 by rfl,mul_assoc,
    Nat.mul_div_cancel_left _ (by decide : 0 < 2)]

theorem full_six_profile (u : CubeFiber K h) (hr : cycleLabel u = unitColor K) :
    let g := Nat.gcd 2 (Fintype.card K-1)
    sixGlobalProfile u.val = (g^2,g^2 * (4*(Fintype.card K-1)^2)) := by
  have hc : IsConj h.val h.val⁻¹ := all_three_vertices_conj h (invVertex h)
  dsimp only
  rw [sixGlobalProfile,global_six_product u,global_six_classes u hc hr,
    full_three_vertex_size,show 8 = 2*4 by rfl,mul_assoc 2 4,
    Nat.mul_div_cancel_left _ (by decide : 0 < 2)]

theorem full_six_char_three (u : CubeFiber K h) (ht : ringChar K = 3) :
    sixGlobalProfile u.val = (4,16*(Fintype.card K-1)^2) := by
  rw [global_six_char_three u (all_three_vertices_conj h (invVertex h)) ht,
    full_three_vertex_size]

theorem full_six_char_two (u : CubeFiber K h) (hr : cycleLabel u = unitColor K)
    (ht : ringChar K = 2) : sixGlobalProfile u.val = (1,4*(Fintype.card K-1)^2) := by
  rw [global_six_char_two u (all_three_vertices_conj h (invVertex h)) hr ht,
    full_three_vertex_size,show 8 = 2*4 by rfl,mul_assoc,
    Nat.mul_div_cancel_left _ (by decide : 0 < 2)]

#print axioms all_three_vertices_conj
#print axioms full_meeting_iff
#print axioms full_six_class_size
#print axioms full_six_profile
#print axioms full_six_char_three
#print axioms full_six_char_two

end Effective
end ChebyshevLocal
