import CharpolyFamilies

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

open Polynomial

variable {ι : Type*} [Fintype ι] [DecidableEq ι]
variable {A J : Matrix ι ι ℚ} {k : ℚ} {p : ℚ[X]}

theorem constant_charmatrix (ha : J * A = k • J) :
    J.map C * A.charmatrix = (X - C k) • J.map C := by
  rw [Matrix.charmatrix,Matrix.scalar_apply,← Matrix.smul_one_eq_diagonal,
    Matrix.mul_sub,Matrix.mul_smul,Matrix.mul_one,RingHom.mapMatrix_apply,
    ← Matrix.map_mul,ha,sub_smul]
  congr 1
  ext i j
  simp [Matrix.smul_apply]

theorem adjugate_polynomial (ha : J * A = k • J) (hp : A.charpoly = (X - C k) * p) :
    J.map C * A.charmatrix.adjugate = p • J.map C := by
  have he := congrArg (fun B => B * A.charmatrix.adjugate) (constant_charmatrix ha)
  rw [Matrix.mul_assoc,Matrix.mul_adjugate,Matrix.mul_smul,Matrix.mul_one,
    Matrix.smul_mul,← Matrix.charpoly,hp,mul_smul] at he
  apply Matrix.ext
  intro i j
  apply mul_left_cancel₀ (X_sub_C_ne_zero k)
  exact congrArg (fun B => B i j) he.symm

theorem adjugate_specialize (ha : J * A = k • J) (hp : A.charpoly = (X - C k) * p) :
    J * (Matrix.scalar ι k - A).adjugate = p.eval k • J := by
  let f := evalRingHom k
  have hj : f.mapMatrix (J.map C) = J := by
    ext i j
    simp [f]
  have hm : f.mapMatrix A.charmatrix = Matrix.scalar ι k - A := by
    ext i j
    by_cases he : i = j
    · subst j
      simp [f,Matrix.charmatrix_apply_eq]
    · simp [f,he]
  have he := congrArg f.mapMatrix (adjugate_polynomial ha hp)
  rw [map_mul,hj,RingHom.map_adjugate,hm] at he
  rw [he]
  ext i j
  simp [f,Matrix.smul_apply]

#print axioms constant_charmatrix
#print axioms adjugate_polynomial
#print axioms adjugate_specialize

end Effective
end ChebyshevLocal
