import LiftPairs

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

theorem reverse_ratio {G : Type*} [Group G] {x z : G} (y : G) (hx : z*x*z⁻¹ = x⁻¹) :
    z*y*z⁻¹ = y⁻¹ ↔ (x*z)*(y*x⁻¹)*(x*z)⁻¹ = (y*x⁻¹)⁻¹ := by
  have he : (x*z)*(y*x⁻¹)*(x*z)⁻¹ = x*(z*y*z⁻¹)*(z*x*z⁻¹)⁻¹*x⁻¹ := by group
  rw [he,hx,inv_inv,mul_inv_cancel_right,mul_inv_rev,inv_inv,mul_right_inj]

theorem rotate_reverse {G : Type*} [Group G] {x z : G} (hx : z*x*z⁻¹ = x⁻¹) (a : G)
    (ha : Commute a x) : (a*z)*x*(a*z)⁻¹ = x⁻¹ := by
  rw [show (a*z)*x*(a*z)⁻¹ = a*(z*x*z⁻¹)*a⁻¹ by group,hx,
    ha.inv_right.eq,mul_inv_cancel_right]

theorem diagonal_ratio (x y : CubeFiber K h) :
    diagonalMap H K (diagonalPart y.val * (diagonalPart x.val)⁻¹) = y.val*x.val⁻¹ := by
  have hy := factorization y.val
  have hx := factorization x.val
  rw [y.property.1] at hy
  rw [x.property.1] at hx
  rw [map_mul,map_inv]
  conv => rhs; rw [← hy,← hx,mul_inv_rev]
  simp [mul_assoc]

theorem both_reverse_iff (x y : CubeFiber K h) (z : Inverters x.val) :
    z.val*y.val*z.val⁻¹ = y.val⁻¹ ↔
      relabelDiag K (h.val * projection H K z.val).val
        (diagonalPart y.val * (diagonalPart x.val)⁻¹) =
          (diagonalPart y.val * (diagonalPart x.val)⁻¹)⁻¹ := by
  rw [reverse_ratio _ z.property.2,← diagonal_ratio x y,diagonal_conjugate_all,
    map_mul,x.property.1,← map_inv,diagonal_injective.eq_iff]
  rfl

theorem joint_ratio_iff (x y : OrientedLift K h) :
    (jointInverters x.val y.val).Nonempty ↔
      ∃ w : VertexReversers h, relabelDiag K w.val.val
        (diagonalPart y.val.val * (diagonalPart x.val.val)⁻¹) =
          (diagonalPart y.val.val * (diagonalPart x.val.val)⁻¹)⁻¹ := by
  constructor
  · rintro ⟨z,ho,hx,hy⟩
    let u : Inverters x.val.val := ⟨z,ho,hx⟩
    exact ⟨⟨_,rotate_reverse (project_inverter x.val u) h.val (Commute.refl _)⟩,
      (both_reverse_iff x.val y.val u).mp hy⟩
  · rintro ⟨w,hw⟩
    have he := rotate_reverse w.property h.val⁻¹ (Commute.refl h.val).inv_left
    let z : Inverters x.val.val := ⟨_,cycle_reverser x.val
      ((six_exists x.val).mp x.property).2 _ he⟩
    refine ⟨z.val,z.property.1,z.property.2,(both_reverse_iff x.val y.val z).mpr ?_⟩
    have hz : projection H K z.val = h.val⁻¹*w.val := by
      change projection H K (cycleReverser _ _) = _
      simp [cycleReverser,map_mul,map_inv,projection_diagonal,projection_section]
    rw [hz,mul_inv_cancel_left]
    exact hw

#print axioms reverse_ratio
#print axioms rotate_reverse
#print axioms diagonal_ratio
#print axioms both_reverse_iff
#print axioms joint_ratio_iff

end Effective
end ChebyshevLocal
