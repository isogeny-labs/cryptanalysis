import TriangleFrames

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {x y z w : OrientedLift K h}
variable {i j k : Fin 3}

def weightRatio (x y : OrientedLift K h) (i : Fin 3) :=
  weightAt y i * (weightAt x i)⁻¹

theorem weight_prod (x : OrientedLift K h) (hij : i ≠ j) (hik : i ≠ k) (hjk : j ≠ k) :
    weightAt x i * weightAt x j * weightAt x k = 1 := by
  have he : weightAt x 0 * weightAt x 1 * weightAt x 2 = 1 := mul_inv_cancel _
  fin_cases i <;> fin_cases j <;> fin_cases k <;>
    first | exact (hij rfl).elim | exact (hik rfl).elim | exact (hjk rfl).elim |
      exact Eq.trans (by ac_rfl : _ = weightAt x 0 * weightAt x 1 * weightAt x 2) he

theorem ratio_prod (x y : OrientedLift K h) (hij : i ≠ j) (hik : i ≠ k) (hjk : j ≠ k) :
    weightRatio x y i * weightRatio x y j * weightRatio x y k = 1 := by
  calc
    _ = (weightAt y i * weightAt y j * weightAt y k) *
        (weightAt x i * weightAt x j * weightAt x k)⁻¹ := by
      simp only [weightRatio,mul_inv_rev]
      ac_rfl
    _ = 1 := by rw [weight_prod y hij hik hjk,weight_prod x hij hik hjk,inv_one,mul_one]

theorem ratio_equal : weightRatio x y i = weightRatio x z i ↔ weightAt y i = weightAt z i :=
  mul_left_inj _

theorem ratio_unit : weightRatio x y i = 1 ↔ weightAt x i = weightAt y i :=
  mul_inv_eq_one.trans eq_comm

theorem edge_reciprocal (f : TriangleFrame x y z i j k) :
    weightRatio x y j * weightRatio x y k = 1 := by
  have hp := ratio_prod x y f.ij f.ik f.jk
  rwa [ratio_unit.mpr f.xy,one_mul] at hp

theorem triangle_ratio (f : TriangleFrame x y z i j k) :
    weightRatio x z i = weightRatio x y j := by
  have hp := ratio_prod x z f.ij f.ik f.jk
  rw [ratio_unit.mpr f.xz,mul_one,ratio_equal.mpr f.yz.symm] at hp
  exact mul_right_cancel (hp.trans (edge_reciprocal f).symm)

theorem opposite_ratio (f : TriangleFrame x y z i j k)
    (hk : weightAt x k = weightAt w k) (hj : weightAt y j = weightAt w j) :
    weightRatio x w i = weightRatio x y k := by
  have hp := ratio_prod x w f.ij f.ik f.jk
  rw [ratio_unit.mpr hk,mul_one,ratio_equal.mpr hj.symm,mul_comm] at hp
  exact mul_left_cancel (hp.trans (edge_reciprocal f).symm)

theorem opposite_vertices (f : TriangleFrame x y z i j k)
    (hk : weightAt x k = weightAt w k) (hj : weightAt y j = weightAt w j) :
    w ≠ x ∧ w ≠ y ∧ w ≠ z := by
  refine ⟨?_,?_,?_⟩
  · rintro rfl
    exact f.ij (weight_unique f.tri.xy.1 f.xy hj.symm)
  · rintro rfl
    exact f.ik (weight_unique f.tri.xy.1 f.xy hk)
  · rintro rfl
    exact f.jk (weight_unique f.tri.xz.1 f.xz hk)

#print axioms weight_prod
#print axioms ratio_prod
#print axioms ratio_equal
#print axioms ratio_unit
#print axioms edge_reciprocal
#print axioms triangle_ratio
#print axioms opposite_ratio
#print axioms opposite_vertices

end Effective
end ChebyshevLocal
