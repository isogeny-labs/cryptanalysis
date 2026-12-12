import GroundedVoltage

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {ι : Type*} [Fintype ι] [DecidableEq ι]

def principalDeletion (A : Matrix ι ι ℚ) (p : ι → Prop) :=
  A.submatrix (fun i : {i // ¬ p i} => i.val) (fun j : {j // ¬ p j} => j.val)

theorem det_pinned_rows (A B : Matrix ι ι ℚ) (p : ι → Prop) [DecidablePred p]
    (hpin : ∀ i, p i → B i = Pi.single i 1)
    (hkeep : ∀ i, ¬ p i → B i = A i) :
    B.det = (principalDeletion A p).det := by
  let e := Equiv.sumCompl p
  let C := A.submatrix (fun i : {i // ¬ p i} => i.val) (fun j : {j // p j} => j.val)
  have he : B.submatrix e e = Matrix.fromBlocks 1 0 C (principalDeletion A p) := by
    apply Matrix.ext
    rintro (i|i) (j|j)
    · rw [Matrix.submatrix_apply,Matrix.fromBlocks_apply₁₁]
      change B i.val j.val = _
      rw [hpin _ i.property]
      by_cases hij : i = j
      · subst j
        simp
      · have hn : j.val ≠ i.val := fun h => hij (Subtype.ext h.symm)
        rw [Pi.single_eq_of_ne hn,Matrix.one_apply_ne hij]
    · rw [Matrix.submatrix_apply,Matrix.fromBlocks_apply₁₂]
      change B i.val j.val = 0
      have hn : j.val ≠ i.val := fun h => j.property (h.symm ▸ i.property)
      rw [hpin _ i.property,Pi.single_eq_of_ne hn]
    · rw [Matrix.submatrix_apply,Matrix.fromBlocks_apply₂₁]
      change B i.val j.val = A i.val j.val
      rw [hkeep _ i.property]
    · rw [Matrix.submatrix_apply,Matrix.fromBlocks_apply₂₂]
      change B i.val j.val = A i.val j.val
      rw [hkeep _ i.property]
  rw [← Matrix.det_submatrix_equiv_self e B,he,Matrix.det_fromBlocks_zero₁₂,
    Matrix.det_one,one_mul]

theorem det_two_pins (A : Matrix ι ι ℚ) (a b : ι) :
    ((A.updateRow b (Pi.single b 1)).updateRow a (Pi.single a 1)).det =
      (principalDeletion A (fun i => i = a ∨ i = b)).det := by
  apply det_pinned_rows
  · intro i hi
    by_cases ha : i = a
    · subst i
      rw [Matrix.updateRow_self]
    · rw [Matrix.updateRow_ne ha]
      have hb : i = b := hi.resolve_left ha
      subst i
      rw [Matrix.updateRow_self]
  · intro i hi
    rw [Matrix.updateRow_ne (show i ≠ a from fun h => hi (.inl h)),
      Matrix.updateRow_ne (show i ≠ b from fun h => hi (.inr h))]

#print axioms det_pinned_rows
#print axioms det_two_pins

end Effective
end ChebyshevLocal
