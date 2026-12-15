import TripleFamilies

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {ι : Type*} [Fintype ι] [DecidableEq ι]

def principalPart (A : Matrix ι ι ℚ) (p : ι → Prop) :=
  A.submatrix (fun i : {i // p i} => i.val) (fun j : {j // p j} => j.val)

def pinRows (A : Matrix ι ι ℚ) (p : ι → Prop) [DecidablePred p] : Matrix ι ι ℚ :=
  Matrix.of fun i j => if p i then (1 : Matrix ι ι ℚ) i j else A i j

theorem pin_rows_det (A : Matrix ι ι ℚ) (p : ι → Prop) [DecidablePred p] :
    (pinRows A p).det = (principalDeletion A p).det := by
  apply det_pinned_rows
  · intro i hi
    funext j
    simp [pinRows,hi,Matrix.one_apply,Pi.single_apply,eq_comm]
  · intro i hi
    funext j
    simp [pinRows,hi]

theorem complementary_pins (A : Matrix ι ι ℚ) (p : ι → Prop) [DecidablePred p]
    (ha : IsUnit A.det) :
    (pinRows A p).det = A.det * (principalPart A⁻¹ p).det := by
  let e := Equiv.sumCompl p
  let B := pinRows A p * A⁻¹
  have hb (i j : ι) : B i j = if p i then A⁻¹ i j else (1 : Matrix ι ι ℚ) i j := by
    by_cases hi : p i
    · simp only [B,Matrix.mul_apply,pinRows,Matrix.of_apply,ite_eq_left hi]
      exact congrArg (fun M => M i j) (one_mul A⁻¹)
    · simp only [B,Matrix.mul_apply,pinRows,Matrix.of_apply,ite_eq_right hi]
      exact congrArg (fun M => M i j) (Matrix.mul_nonsing_inv A ha)
  let C := (A⁻¹).submatrix (fun i : {i // p i} => i.val) (fun j : {j // ¬p j} => j.val)
  have he : B.submatrix e e = Matrix.fromBlocks (principalPart A⁻¹ p) C 0 1 := by
    apply Matrix.ext
    rintro (i|i) (j|j)
    · change B i.val j.val = A⁻¹ i.val j.val
      rw [hb,ite_eq_left i.property]
    · change B i.val j.val = A⁻¹ i.val j.val
      rw [hb,ite_eq_left i.property]
    · change B i.val j.val = 0
      have hn : i.val ≠ j.val := fun h => i.property (h.symm ▸ j.property)
      rw [hb,ite_eq_right i.property,Matrix.one_apply_ne hn]
    · rw [Matrix.submatrix_apply,Matrix.fromBlocks_apply₂₂]
      change B i.val j.val = _
      rw [hb,ite_eq_right i.property]
      simp [Matrix.one_apply,Subtype.ext_iff]
  have hd : B.det = (principalPart A⁻¹ p).det := by
    rw [← Matrix.det_submatrix_equiv_self e B,he,Matrix.det_fromBlocks_zero₂₁,
      Matrix.det_one,mul_one]
  rw [← hd,mul_comm,← Matrix.det_mul]
  simp only [B,Matrix.mul_assoc,Matrix.nonsing_inv_mul A ha,mul_one]

#print axioms pin_rows_det
#print axioms complementary_pins

end Effective
end ChebyshevLocal
