import CofactorFamilies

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

def greenMatrix (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    QuotientMatrix h U :=
  (2 * (unitNumber K : ℚ))⁻¹ • projector h U plus +
    (3 * (unitNumber K : ℚ))⁻¹ • projector h U minus

include hc hr hu in
theorem green_symmetric : (greenMatrix h U).transpose = greenMatrix h U := by
  rw [greenMatrix,Matrix.transpose_add,Matrix.transpose_smul,Matrix.transpose_smul,
    projector_symmetric hc hr hu,projector_symmetric hc hr hu]

include hc hr in
theorem lap_mode (i : WalkMode) :
    quotientLap h U * projector h U i =
      ((joinValency K : ℚ) - walkRoot K i) • projector h U i := by
  rw [quotientLap,Matrix.scalar_apply,← Matrix.smul_one_eq_diagonal,sub_mul,
    Matrix.smul_mul,one_mul,projector_eigen hc hr,sub_smul]

include hc hr in
theorem lap_green :
    quotientLap h U * greenMatrix h U = 1 - projector h U constant := by
  have hn : (unitNumber K : ℚ) ≠ 0 := by exact_mod_cast (unitNumber_pos K).ne'
  have hp : (joinValency K : ℚ) - walkRoot K plus = 2 * unitNumber K := by
    rw [valency_rat,walkRoot]; ring
  have hm : (joinValency K : ℚ) - walkRoot K minus = 3 * unitNumber K := by
    rw [valency_rat,walkRoot]; ring
  rw [greenMatrix,mul_add,Matrix.mul_smul,Matrix.mul_smul,lap_mode hc hr,
    lap_mode hc hr,hp,hm,inv_smul_smul₀ (by positivity),inv_smul_smul₀ (by positivity),
    ← projector_sum h U]
  abel

include hc hr hu in
theorem green_lap :
    greenMatrix h U * quotientLap h U = 1 - projector h U constant := by
  have he := congrArg Matrix.transpose (lap_green hc hr)
  rw [Matrix.transpose_mul,green_symmetric hc hr hu,Matrix.transpose_sub,
    Matrix.transpose_one,projector_symmetric hc hr hu,quotientLap,Matrix.transpose_sub,
    Matrix.scalar_apply,Matrix.diagonal_transpose,weight_symmetric hc hr hu] at he
  exact he

#print axioms green_symmetric
#print axioms lap_mode
#print axioms lap_green
#print axioms green_lap

end Effective
end ChebyshevLocal
