import AdjugateSpecialization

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

open Polynomial

def quotientLap (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    QuotientMatrix h U := Matrix.scalar _ (joinValency K : ℚ) - weightMatrix h U

include hc hr hu in
theorem laplacian_kernel (v : QuotientVector h U) :
    (quotientLap h U).mulVec v = 0 ↔ ∃ c : ℚ, ∀ a, v a = c := by
  rw [quotientLap,Matrix.sub_mulVec,Matrix.scalar_apply,← Matrix.smul_one_eq_diagonal,
    Matrix.smul_mulVec,Matrix.one_mulVec,sub_eq_zero]
  constructor
  · intro hv
    have he := fix_walk_space hc hr hu (i := constant) (v := v) hv.symm
    refine ⟨((Nat.card U : ℚ) / (unitNumber K : ℚ)^2) * ∑ b, v b,fun a => ?_⟩
    have ha := congrFun he.symm a
    simpa [projector,meanProjector,allEntries,Matrix.mulVec,dotProduct,Finset.mul_sum] using ha
  · rintro ⟨c,he⟩
    funext a
    simp only [Pi.smul_apply,smul_eq_mul,Matrix.mulVec,dotProduct,he,weightMatrix,
      Matrix.of_apply,← Finset.sum_mul,← Nat.cast_sum,weight_sum]

def residualPolynomial (K : Type*) [Fintype K] (q g : ℕ) : ℚ[X] :=
  (X - C ((unitNumber K : ℚ) - 3)) ^ (3 * (q - 1)) *
    (X + 3) ^ (g * q ^ 2 - 1 - 3 * (q - 1))

include hc hr hu in
theorem quotient_factor :
    (weightMatrix h U).charpoly =
      (X - C (joinValency K : ℚ)) * residualPolynomial K (D.index / g) g := by
  rw [← Matrix.charpoly_toLin',← show quotientOp h U = (weightMatrix h U).toLin' by rfl,
    quotient_charpoly hc hr hu,mul_assoc]
  rfl

include hc hr hu in
theorem laplacian_singular : (quotientLap h U).det = 0 := by
  rw [quotientLap,← Matrix.eval_charpoly,quotient_factor hc hr hu,eval_mul,eval_sub,
    eval_X,eval_C,sub_self,zero_mul]

include hc hr hu in
theorem adjugate_column (b : TargetBlock h U) :
    ∃ c : ℚ, ∀ a, (quotientLap h U).adjugate a b = c := by
  apply (laplacian_kernel hc hr hu (fun a => (quotientLap h U).adjugate a b)).mp
  funext a
  change (quotientLap h U * (quotientLap h U).adjugate) a b = 0
  rw [Matrix.mul_adjugate,laplacian_singular hc hr hu,zero_smul]
  rfl

#print axioms laplacian_kernel
#print axioms quotient_factor
#print axioms laplacian_singular
#print axioms adjugate_column

end Effective
end ChebyshevLocal
