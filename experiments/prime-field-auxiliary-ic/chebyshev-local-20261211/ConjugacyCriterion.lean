import ProjectedConjugacy

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h k : H}

def moveLift (x : SquareFiber K h) (w : H) (hw : w*h*w⁻¹ = k) : SquareFiber K k :=
  ⟨vertexConj w x.val,by rw [vertex_conj_projection,x.property.1,hw],
    vertex_conj_square _ _ x.property.2⟩

theorem move_isConj (x : SquareFiber K h) (w : H) (hw : w*h*w⁻¹ = k) :
    IsConj x.val (moveLift x w hw).val :=
  isConj_iff.mpr ⟨sectionMap H K w,rfl⟩

theorem projected_criterion (hk : k ≠ 1) (x : SquareFiber K h) (y : SquareFiber K k)
    (w : H) (hw : w*h*w⁻¹ = k) :
    IsConj x.val y.val ↔ liftLabel (moveLift x w hw) = liftLabel y := by
  have hm := move_isConj x w hw
  rw [lift_label_iff,eq_comm (a := diagOrbit _),← same_fiber_conj hk]
  exact ⟨fun he => hm.symm.trans he,fun he => hm.trans he⟩

theorem move_independent (hk : k ≠ 1) (x : SquareFiber K h)
    (v w : H) (hv : v*h*v⁻¹ = k) (hw : w*h*w⁻¹ = k) :
    liftLabel (moveLift x v hv) = liftLabel (moveLift x w hw) :=
  (projected_criterion hk x _ v hv).mp (move_isConj x w hw)

theorem projected_iff (hk : k ≠ 1) (x : SquareFiber K h) (y : SquareFiber K k) :
    IsConj x.val y.val ↔ ∃ (w : H) (hw : w*h*w⁻¹ = k),
      liftLabel (moveLift x w hw) = liftLabel y := by
  constructor
  · intro he
    have hh := conjugate_projection he
    rw [x.property.1,y.property.1] at hh
    obtain ⟨w,hw⟩ := isConj_iff.mp hh
    exact ⟨w,hw,(projected_criterion hk x y w hw).mp he⟩
  · rintro ⟨w,hw,hl⟩
    exact (projected_criterion hk x y w hw).mpr hl

def projectedConjugator (hk : k ≠ 1) (x : SquareFiber K h) (y : SquareFiber K k)
    (w : H) (hw : w*h*w⁻¹ = k) (he : IsConj x.val y.val) :
    {z : Effective H K // z*x.val*z⁻¹ = y.val} := by
  let e := liftConjugator (moveLift x w hw) y ((projected_criterion hk x y w hw).mp he)
  refine ⟨diagonalMap H K e.val * sectionMap H K w,?_⟩
  have ht := e.property
  simp only [diagConj,moveLift,vertexConj,MulAut.conj_apply,mul_assoc] at ht
  simpa only [mul_inv_rev,mul_assoc] using ht

#print axioms projectedConjugator

#print axioms move_isConj
#print axioms projected_criterion
#print axioms move_independent
#print axioms projected_iff

end Effective
end ChebyshevLocal
