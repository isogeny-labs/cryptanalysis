import CentralizerOrbits

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def vertexConj (w : H) (x : Effective H K) :=
  MulAut.conj (sectionMap H K w) x

theorem vertex_conj_projection (w : H) (x : Effective H K) :
    projection H K (vertexConj w x) = w * projection H K x * w⁻¹ := by
  simp [vertexConj,MulAut.conj_apply,projection_section]

theorem vertex_conj_square (w : H) (x : Effective H K) (hx : x^2 = 1) :
    (vertexConj w x)^2 = 1 := by
  rw [vertexConj,← map_pow,hx,map_one]

theorem vertex_conj_diagonal (w : H) (x : Effective H K) :
    diagonalPart (vertexConj w x) = relabelDiag K w.val (diagonalPart x) := by
  let a := diagonalPart x
  let h := projection H K x
  have he : diagonalMap H K a * sectionMap H K h = x := factorization x
  have ht : diagonalMap H K (transportDiag w a) * sectionMap H K (w*h*w⁻¹) =
      vertexConj w x := by
    rw [vertexConj,MulAut.conj_apply,← he,← mul_assoc,section_diagonal,map_mul,map_mul,map_inv]
    simp only [mul_assoc]
  exact ((unique_factors _ _ _).mp ht).1.symm

theorem vertex_central_orbit {h : H} (hn : h ≠ 1) (x : SquareFiber K h)
    (w : H) (hw : w*h = h*w) : diagOrbit (vertexConj w x.val) = diagOrbit x.val := by
  have hp : projection H K (vertexConj w x.val) = h := by
    rw [vertex_conj_projection,x.property.1,hw,mul_inv_cancel_right]
  let y : SquareFiber K h := ⟨vertexConj w x.val,hp,vertex_conj_square w _ x.property.2⟩
  have hc : w.val⁻¹*h.val = h.val*w.val⁻¹ := by
    have he : w.val*h.val = h.val*w.val := congrArg Subtype.val hw
    exact (Commute.inv_left (show Commute w.val h.val from he)).eq
  have hh : h.val ≠ 1 := fun he => hn (Subtype.ext he)
  have hd : (squareEquiv K h y).val = relabelDiag K w.val⁻¹⁻¹ (squareEquiv K h x).val := by
    rw [inv_inv]
    exact vertex_conj_diagonal w x.val
  obtain ⟨e,he⟩ := central_shift _ hh _ _ _ hc hd
  exact diagOrbit_eq.mpr ⟨e,(lift_shift x y e).mpr he⟩

theorem conjugate_projection {x y : Effective H K} (he : IsConj x y) :
    IsConj (projection H K x) (projection H K y) := by
  obtain ⟨z,rfl⟩ := isConj_iff.mp he
  exact isConj_iff.mpr ⟨projection H K z,by rw [map_mul,map_mul,map_inv]⟩

theorem same_fiber_conj {h : H} (hn : h ≠ 1) (x y : SquareFiber K h) :
    IsConj x.val y.val ↔ diagOrbit y.val = diagOrbit x.val := by
  rw [isConj_iff]
  constructor
  · rintro ⟨z,hz⟩
    have hw : projection H K z*h = h*projection H K z := by
      have he := congrArg (projection H K) hz
      rw [map_mul,map_mul,map_inv,x.property.1,y.property.1] at he
      exact mul_inv_eq_iff_eq_mul.mp he
    rw [← vertex_central_orbit hn x _ hw,diagOrbit_eq]
    refine ⟨diagonalPart z,?_⟩
    change diagConj _ (vertexConj _ _) = y.val
    rw [← hz,diagConj,vertexConj,MulAut.conj_apply]
    conv => rhs; rw [← factorization z]
    simp only [mul_assoc,mul_inv_rev]
  · intro he
    obtain ⟨e,he⟩ := diagOrbit_eq.mp he
    exact ⟨diagonalMap H K e,he⟩

#print axioms vertex_conj_projection
#print axioms vertex_conj_square
#print axioms vertex_conj_diagonal
#print axioms vertex_central_orbit
#print axioms conjugate_projection
#print axioms same_fiber_conj

end Effective
end ChebyshevLocal
