import ComplementFamilies
import Mathlib.LinearAlgebra.Matrix.PosDef

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {D S : Subgroup Kˣ} {U : Subgroup ↥(productTriples K)}
variable (hc : IsConj h.val h.val⁻¹) {g : ℕ} [Fintype K]

open WalkMode

variable (hr : CoordinateRule U D S) (hu : Nat.card U = g * (Nat.card D)^2)
variable {i j : WalkMode}

variable {a b : TargetBlock h U}

def lapEnergy (v : QuotientVector h U) : ℚ :=
  dotProduct v ((quotientLap h U).mulVec v)

theorem lap_row_difference (v : QuotientVector h U) (a : TargetBlock h U) :
    (quotientLap h U).mulVec v a =
      ∑ b, weightMatrix h U a b * (v a - v b) := by
  have hs : ∑ b, weightMatrix h U a b = (joinValency K : ℚ) := by
    simp only [weightMatrix,Matrix.of_apply,← Nat.cast_sum,weight_sum]
  rw [quotientLap,Matrix.sub_mulVec,Matrix.scalar_apply,← Matrix.smul_one_eq_diagonal,
    Matrix.smul_mulVec,Matrix.one_mulVec]
  simp only [Pi.sub_apply,Pi.smul_apply,smul_eq_mul,Matrix.mulVec,dotProduct,
    mul_sub,Finset.sum_sub_distrib,← Finset.sum_mul,hs]

include hc hr hu in
theorem lap_energy_identity (v : QuotientVector h U) :
    lapEnergy v = (∑ a, ∑ b, weightMatrix h U a b * (v a - v b)^2) / 2 := by
  let t (a b : TargetBlock h U) := v a * (weightMatrix h U a b * (v a - v b))
  have he : lapEnergy v = ∑ a, ∑ b, t a b := by
    simp only [lapEnergy,dotProduct,lap_row_difference,Finset.mul_sum,t]
  have he' : lapEnergy v = ∑ a, ∑ b, t b a := he.trans Finset.sum_comm
  rw [eq_div_iff (by norm_num : (2 : ℚ) ≠ 0),mul_two]
  exact (congrArg₂ (· + ·) he he').trans (by
    rw [← Finset.sum_add_distrib]
    apply Finset.sum_congr rfl
    intro i _
    rw [← Finset.sum_add_distrib]
    apply Finset.sum_congr rfl
    intro j _
    have ht : weightMatrix h U j i = weightMatrix h U i j :=
      congrArg (fun M => M i j) (weight_symmetric hc hr hu)
    unfold t
    rw [ht]
    ring)

include hc hr hu in
theorem lap_energy_nonneg (v : QuotientVector h U) : 0 ≤ lapEnergy v := by
  rw [lap_energy_identity hc hr hu]
  apply div_nonneg _ (by norm_num)
  refine Finset.sum_nonneg fun i _ => Finset.sum_nonneg fun j _ => ?_
  exact mul_nonneg (Nat.cast_nonneg _) (sq_nonneg _)

#print axioms lap_row_difference
#print axioms lap_energy_identity
#print axioms lap_energy_nonneg

end Effective
end ChebyshevLocal
