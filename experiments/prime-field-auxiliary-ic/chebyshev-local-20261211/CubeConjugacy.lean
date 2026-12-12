import CubeNormalForms

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h k : ThreeVertex H}

theorem cycle_model_move (r : CubeSign K) (w : H) (hw : w*h.val*w⁻¹ = k.val) :
    vertexConj w (cubeModel h r) = cubeModel k r := by
  apply (splitCoords H K).injective
  apply Prod.ext
  · change diagonalPart (vertexConj _ _) = diagonalPart _
    rw [vertex_conj_diagonal,(model_coords _ _).1,(model_coords _ _).1,scalar_relabel]
  · change projection H K (vertexConj _ _) = projection H K _
    rw [vertex_conj_projection,(model_coords _ _).2,(model_coords _ _).2,hw]

theorem cube_model_iff (r t : CubeSign K) :
    IsConj (cubeModel h r) (cubeModel k t) ↔ IsConj h.val k.val ∧ r = t := by
  constructor
  · intro he
    obtain ⟨z,hz⟩ := isConj_iff.mp he
    have hp := congrArg (projection H K) hz
    rw [map_mul,map_mul,map_inv,(model_coords _ _).2,(model_coords _ _).2] at hp
    refine ⟨isConj_iff.mpr ⟨_,hp⟩,model_unique k r t (diagonalPart z) ?_⟩
    rw [← cycle_model_move r _ hp,diagConj,vertexConj,MulAut.conj_apply,← hz]
    conv => rhs; rw [← factorization z]
    simp only [mul_assoc,mul_inv_rev]
  · rintro ⟨hp,rfl⟩
    obtain ⟨w,hw⟩ := isConj_iff.mp hp
    exact isConj_iff.mpr ⟨sectionMap H K w,cycle_model_move _ _ hw⟩

theorem cycle_isConj (x : CubeFiber K h) :
    IsConj (cubeModel h (cycleLabel x)) x.val :=
  isConj_iff.mpr ⟨diagonalMap H K (cycleWitness x),cycle_witness x⟩

theorem cycle_full_iff (x : CubeFiber K h) (y : CubeFiber K k) :
    IsConj x.val y.val ↔ IsConj h.val k.val ∧ cycleLabel x = cycleLabel y := by
  rw [← cube_model_iff]
  exact ⟨fun he => (cycle_isConj x).trans (he.trans (cycle_isConj y).symm),
    fun he => (cycle_isConj x).symm.trans (he.trans (cycle_isConj y))⟩

theorem cycle_same_fiber (x y : CubeFiber K h) :
    IsConj x.val y.val ↔ diagOrbit y.val = diagOrbit x.val := by
  rw [cycle_full_iff,cycle_label_iff]
  exact and_iff_right (IsConj.refl _)

theorem cycle_full_conjugator (x : CubeFiber K h) (y : CubeFiber K k) (w : H)
    (hw : w*h.val*w⁻¹ = k.val) (he : cycleLabel x = cycleLabel y) :
    let z := diagonalMap H K (cycleWitness y) * sectionMap H K w *
      (diagonalMap H K (cycleWitness x))⁻¹
    z*x.val*z⁻¹ = y.val := by
  have hx := cycle_witness x
  rw [he] at hx
  have hm := cycle_model_move (cycleLabel y) w hw
  have hy := cycle_witness y
  rw [← hm,diagConj,vertexConj,MulAut.conj_apply] at hy
  dsimp only
  rw [← hx,diagConj]
  simpa only [mul_inv_rev,inv_inv,mul_assoc,inv_mul_cancel_left,mul_inv_cancel_left,
    inv_mul_cancel,mul_one] using hy

#print axioms cycle_model_move
#print axioms cube_model_iff
#print axioms cycle_isConj
#print axioms cycle_full_iff
#print axioms cycle_same_fiber
#print axioms cycle_full_conjugator

end Effective
end ChebyshevLocal
