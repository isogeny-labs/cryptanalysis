import LaplacianKernel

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

def lapProduct (K : Type*) [Fintype K] (q g : ℕ) : ℚ :=
  (2 * (unitNumber K : ℚ)) ^ (3 * (q - 1)) *
    (3 * (unitNumber K : ℚ)) ^ (g * q ^ 2 - 1 - 3 * (q - 1))

def lapCofactor (K : Type*) [Fintype K] (q g : ℕ) : ℚ :=
  lapProduct K q g / (↑(g * q ^ 2) : ℚ)

theorem residual_value (q g : ℕ) :
    (residualPolynomial K q g).eval (joinValency K : ℚ) = lapProduct K q g := by
  have hn := unitNumber_pos K
  have hk : (joinValency K : ℚ) = 3 * ((unitNumber K : ℚ) - 1) := by
    change (↑(3 * (unitNumber K - 1) : ℕ) : ℚ) = _
    rw [Nat.cast_mul,Nat.cast_sub hn]
    norm_num
  have ha : (joinValency K : ℚ) - (unitNumber K - 3 : ℚ) = 2 * unitNumber K := by linarith
  have hb : (joinValency K : ℚ) + 3 = 3 * unitNumber K := by linarith
  rw [residualPolynomial,eval_mul,eval_pow,eval_sub,eval_X,eval_C,ha,eval_pow,eval_add,
    eval_X,eval_ofNat,hb]
  rfl

include hc hr hu in
theorem laplacian_column_sums :
    allEntries h U * (quotientLap h U).adjugate =
      lapProduct K (D.index / g) g • allEntries h U := by
  have ha := congrArg Matrix.transpose (constant_product h U)
  have ht : (allEntries h U).transpose = allEntries h U := rfl
  rw [Matrix.transpose_mul,Matrix.transpose_smul,ht,weight_symmetric hc hr hu] at ha
  rw [quotientLap,adjugate_specialize ha (quotient_factor hc hr hu),residual_value]

include hc hr hu in
theorem laplacian_adjugate :
    (quotientLap h U).adjugate = lapCofactor K (D.index / g) g • allEntries h U := by
  apply Matrix.ext
  intro a b
  obtain ⟨c,hcst⟩ := adjugate_column hc hr hu b
  have hs := congrArg (fun M => M a b) (laplacian_column_sums hc hr hu)
  simp only [Matrix.mul_apply,allEntries,Matrix.of_apply,hcst,one_mul,Finset.sum_const,
    Finset.card_univ,nsmul_eq_mul,Matrix.smul_apply,smul_eq_mul,mul_one] at hs
  rw [target_factorization hc hr hu,← (rule_factorization hr hu).2.2,mul_comm _ g] at hs
  have hn : 0 < g * (D.index / g)^2 :=
    Nat.mul_pos (rule_factorization hr hu).1 (pow_pos (quotient_index_positive hr hu) _)
  rw [hcst,Matrix.smul_apply,allEntries,Matrix.of_apply,smul_eq_mul,mul_one,lapCofactor]
  exact (eq_div_iff (by exact_mod_cast hn.ne')).mpr ((mul_comm _ _).trans hs)

#print axioms residual_value
#print axioms laplacian_column_sums
#print axioms laplacian_adjugate

end Effective
end ChebyshevLocal
