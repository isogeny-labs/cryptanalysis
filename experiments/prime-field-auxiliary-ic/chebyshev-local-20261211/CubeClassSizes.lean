import CubeConjugacy

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def cycleFixedEquiv (K : Type*) [Field K] : Kˣ × Kˣ ≃ ↥(fixedDiagonal K (cycleRep 3)) where
  toFun z := ⟨(z.1,z.2,z.2,z.2),(cycle_three_action _ _ _ _).1⟩
  invFun d := (d.val.1,d.val.2.1)
  left_inv _ := rfl
  right_inv d := by
    obtain ⟨⟨u,a,b,c⟩,hd⟩ := d
    change relabelDiag K (cycleRep 3) (u,a,b,c) = (u,a,b,c) at hd
    rw [(cycle_three_action _ _ _ _).1,Prod.mk.injEq,Prod.mk.injEq,Prod.mk.injEq] at hd
    obtain ⟨_,rfl,rfl,_⟩ := hd
    rfl

-- A projection fiber of a conjugacy class is a translate of the original slice.
theorem class_by_slices [Fintype K] (x : Effective H K) (h : H)
    (hp : projection H K x = h)
    (hs : ∀ y, y ∈ diagOrbit x ↔ IsConj x y ∧ projection H K y = h) :
    conjSize x = conjSize h * Nat.card (diagOrbit x) := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  let f := fun y : {y // IsConj x y} => (⟨projection H K y.val,by
    have he := conjugate_projection y.property
    rwa [hp] at he⟩ : {k // IsConj h k})
  apply card_fibers f
  rintro ⟨k,hk⟩
  obtain ⟨w,rfl⟩ := isConj_iff.mp hk
  symm
  apply Nat.card_congr
  refine Equiv.trans ?_ ((Equiv.subtypeSubtypeEquivSubtypeInter (IsConj x)
    (fun y => projection H K y = w*h*w⁻¹)).symm.trans ?_)
  · refine Equiv.subtypeEquiv (MulAut.conj (sectionMap H K w)).toEquiv ?_
    intro y
    change y ∈ diagOrbit x ↔ IsConj x (vertexConj w y) ∧ projection H K (vertexConj w y) = w*h*w⁻¹
    have hc : IsConj y (vertexConj w y) := isConj_iff.mpr ⟨sectionMap H K w,rfl⟩
    rw [hs,vertex_conj_projection,mul_left_inj,mul_right_inj]
    exact and_congr_left' ⟨fun he => he.trans hc,fun he => he.trans hc.symm⟩
  · apply Equiv.subtypeEquivRight
    intro y
    rw [iff_comm,Subtype.ext_iff]

variable {h : ThreeVertex H} [Fintype K]

theorem cube_fixed_card (h : ThreeVertex H) :
    Nat.card (fixedDiagonal K h.val.val) = (Fintype.card K-1)^2 := by
  rw [fixed_row,three_vertex_row,Nat.card_congr (cycleFixedEquiv K).symm,
    Nat.card_prod,Nat.card_units,Nat.card_eq_fintype_card (α := K),pow_two]

theorem cube_diag_size (x : CubeFiber K h) :
    Nat.card (diagOrbit x.val) = (Fintype.card K-1)^2 := by
  have he := conj_orbit_stabilizer x.val
  rw [x.property.1,cube_fixed_card] at he
  have ht : 0 < Fintype.card K-1 := Nat.sub_pos_of_lt Fintype.one_lt_card
  apply Nat.eq_of_mul_eq_mul_right (pow_pos ht 2)
  rw [he,← pow_add]

theorem cube_class_size (x : CubeFiber K h) :
    conjSize x.val = conjSize h.val * (Fintype.card K-1)^2 := by
  rw [← cube_diag_size x]
  apply class_by_slices _ _ x.property.1
  intro y
  constructor
  · rintro ⟨e,rfl⟩
    exact ⟨isConj_iff.mpr ⟨diagonalMap H K e,rfl⟩,(conj_projection _ _).trans x.property.1⟩
  · rintro ⟨hc,hp⟩
    have hs := hc.pow 3
    rw [x.property.2,isConj_one_right] at hs
    exact diagOrbit_eq.mp ((cycle_same_fiber x ⟨y,hp,hs⟩).mp hc)

#print axioms class_by_slices
#print axioms cube_fixed_card
#print axioms cube_diag_size
#print axioms cube_class_size

end Effective
end ChebyshevLocal
