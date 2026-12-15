import QuotientDimensions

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

variable (hq : 5 ≤ Fintype.card K)

def inverseScale (K : Type*) [Fintype K] : ℚ :=
  (joinValency K : ℚ) * ((joinValency K : ℚ) - 6)

def inverseNumerator (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    QuotientMatrix h U :=
  (joinValency K : ℚ) • weightMatrix h U -
    ((joinValency K : ℚ) * ((unitNumber K : ℚ) - 6)) • (1 : QuotientMatrix h U) -
    (6 * (Nat.card U : ℚ)) • allEntries h U

def walkInverse (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    QuotientMatrix h U :=
  (inverseScale K)⁻¹ • inverseNumerator h U

omit [Field K] in
include hq in
theorem inverse_scale_pos : 0 < inverseScale K := by
  have hk : 6 < joinValency K := by unfold joinValency; omega
  have he : (6 : ℚ) < joinValency K := by exact_mod_cast hk
  exact mul_pos (by linarith : 0 < (joinValency K : ℚ)) (sub_pos.mpr he)

include hc hr in
theorem scaled_product :
    weightMatrix h U * inverseNumerator h U =
      inverseScale K • (1 : QuotientMatrix h U) := by
  rw [inverseNumerator,mul_sub,mul_sub,Matrix.mul_smul,Matrix.mul_smul,
    Matrix.mul_smul,mul_one,rational_square hc hr,constant_product]
  apply Matrix.ext
  intro a b
  simp only [Matrix.smul_apply,Matrix.add_apply,Matrix.sub_apply,smul_eq_mul,inverseScale]
  ring

include hc hr hq in
theorem weight_times_inverse :
    weightMatrix h U * walkInverse h U = 1 := by
  rw [walkInverse,Matrix.mul_smul,scaled_product hc hr,smul_smul,
    inv_mul_cancel₀ (inverse_scale_pos hq).ne',one_smul]

include hc hr hu in
theorem inverse_symmetric : (walkInverse h U).transpose = walkInverse h U := by
  have hj : (allEntries h U).transpose = allEntries h U := rfl
  simp only [walkInverse,inverseNumerator,Matrix.transpose_smul,Matrix.transpose_sub,
    Matrix.transpose_one,weight_symmetric hc hr hu,hj]

include hc hr hu hq in
theorem inverse_times_weight :
    walkInverse h U * weightMatrix h U = 1 := by
  have he := congrArg Matrix.transpose (weight_times_inverse hc hr hq)
  rw [Matrix.transpose_mul,inverse_symmetric hc hr hu,weight_symmetric hc hr hu,
    Matrix.transpose_one] at he
  exact he

#print axioms inverse_scale_pos
#print axioms scaled_product
#print axioms weight_times_inverse
#print axioms inverse_symmetric
#print axioms inverse_times_weight

end Effective
end ChebyshevLocal
