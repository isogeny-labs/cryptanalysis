import Higher
import Mathlib.LinearAlgebra.Matrix.Rank
import Mathlib.LinearAlgebra.Matrix.ToLinearEquiv

noncomputable section
namespace ChebyshevLocal
open Matrix
open scoped Classical
variable {K : Type*} [Field K]

def hollow (a b c d e f : K) : Matrix Idx Idx K :=
  !![0,a,b,c; a,0,d,e; b,d,0,f; c,e,f,0]

def midMatrix (q : Six K) := hollow (q 5) (q 4) (q 3) (q 2) (q 1) (q 0)

def Triangle (A : Matrix Idx Idx K) : Prop :=
  ∃ i j k, A i j ≠ 0 ∧ A i k ≠ 0 ∧ A j k ≠ 0

theorem mid_rank (q : Six K) : Module.finrank K (plane q) = (midMatrix q).rank := by
  have he : middle q = (midMatrix q).mulVecLin := by
    ext b i
    fin_cases i <;> simp [midMatrix, hollow, middle, mulVec, dotProduct, Fin.sum_univ_four]
  unfold plane
  rw [he]
  rfl

theorem hollow_det (a b c d e f : K) :
    (hollow a b c d e f).det = (a*f - b*e - c*d)^2 - 4*(b*d)*(c*e) := by
  rw [det_succ_row_zero, Fin.sum_univ_four]
  simp [hollow, det_fin_three, Fin.succAbove]
  ring

theorem singular_upper (A : Matrix Idx Idx K) (hd : A.det = 0) : A.rank ≤ 3 := by
  obtain ⟨v,hv,hz⟩ := Matrix.exists_mulVec_eq_zero_iff.mpr hd
  have hk : Module.finrank K (LinearMap.ker A.mulVecLin) ≠ 0 := by
    intro h
    have hm : v ∈ LinearMap.ker A.mulVecLin := hz
    rw [Submodule.finrank_eq_zero.mp h, Submodule.mem_bot] at hm
    exact hv hm
  have he := A.mulVecLin.finrank_range_add_finrank_ker
  rw [Module.finrank_fintype_fun_eq_card, Fintype.card_fin] at he
  unfold Matrix.rank
  omega

theorem edge_lower (A : Matrix Idx Idx K) (hs : ∀ i j, A i j = A j i)
    (hz : ∀ i, A i i = 0) (i j : Idx) (ha : A i j ≠ 0) : 2 ≤ A.rank := by
  let t : Fin 2 → Idx := ![i,j]
  have h : (A.submatrix t t).det ≠ 0 := by
    rw [det_fin_two]
    simp [t,hz,ha,hs j i]
  have hl := A.rank_submatrix_le t t
  rw [rank_of_det_ne_zero h, Fintype.card_fin] at hl
  exact hl

theorem triangle_lower (h₂ : (2 : K) ≠ 0) (A : Matrix Idx Idx K)
    (hs : ∀ i j, A i j = A j i) (hz : ∀ i, A i i = 0) (ht : Triangle A) :
    3 ≤ A.rank := by
  obtain ⟨i,j,k,ha,hb,hc⟩ := ht
  let t : Fin 3 → Idx := ![i,j,k]
  have he : (A.submatrix t t).det = 2 * A i j * A i k * A j k := by
    rw [det_fin_three]
    simp [t,hz,hs j i,hs k i,hs k j]
    ring
  have hl := A.rank_submatrix_le t t
  rw [rank_of_det_ne_zero (he ▸ (show 2 * A i j * A i k * A j k ≠ 0 from
    mul_ne_zero (mul_ne_zero (mul_ne_zero h₂ ha) hb) hc)), Fintype.card_fin] at hl
  exact hl

theorem pivot_upper (a b c d e f : K) (ha : a ≠ 0) (hb : b*d = 0)
    (hc : c*e = 0) (hd : (hollow a b c d e f).det = 0) :
    (hollow a b c d e f).rank ≤ 2 := by
  rw [hollow_det,hb,mul_zero,zero_mul,sub_zero] at hd
  have hf : a*f - b*e - c*d = 0 := (pow_eq_zero_iff (by decide : 2 ≠ 0)).mp hd
  let U : Matrix Idx (Fin 2) K := !![a,0;0,a;d,b;e,c]
  let V : Matrix (Fin 2) Idx K := !![0,a,b,c;a,0,d,e]
  have h : a • hollow a b c d e f = U * V := by
    ext i j
    fin_cases i <;> fin_cases j <;> simp [hollow,U,V,Matrix.mul_apply,Fin.sum_univ_two] <;>
      first | ring1 | linear_combination hf | linear_combination -2*hb | linear_combination -2*hc
  rw [← Matrix.rank_smul_of_mem_nonZeroDivisors _ (mem_nonZeroDivisors_of_ne_zero ha), h]
  exact le_trans (rank_mul_le_left U V) (by simpa using U.rank_le_card_width)

theorem by_edge (A : Matrix Idx Idx K) (hs : ∀ i j, A i j = A j i)
    (hz : ∀ i, A i i = 0) (hd : A.det = 0) (ht : ¬Triangle A)
    (i j : Idx) (ha : A i j ≠ 0) : A.rank = 2 := by
  apply le_antisymm _ (edge_lower A hs hz i j ha)
  have hn : i ≠ j := by rintro rfl; exact ha (hz i)
  obtain ⟨p,hi,hj⟩ := order_pair i j hn
  let B := A.submatrix p p
  have he : B 0 1 ≠ 0 := by simpa [B,hi,hj] using ha
  have hm (k : Idx) : B 0 k * B 1 k = 0 := by
    by_contra h
    exact ht ⟨p 0,p 1,p k,he,left_ne_zero_of_mul h,right_ne_zero_of_mul h⟩
  have hb : B = hollow (B 0 1) (B 0 2) (B 0 3) (B 1 2) (B 1 3) (B 2 3) := by
    ext r s
    fin_cases r <;> fin_cases s <;> simp [B,hollow,hz] <;> apply hs
  have hdet : B.det = 0 := (det_submatrix_equiv_self p A).trans hd
  rw [← A.rank_submatrix p p]
  change B.rank ≤ 2
  rw [hb] at hdet ⊢
  exact pivot_upper _ _ _ _ _ _ he (hm 2) (hm 3) hdet

theorem matrix_symm (q : Six K) (i j : Idx) : midMatrix q i j = midMatrix q j i := by
  fin_cases i <;> fin_cases j <;> rfl

theorem matrix_diag (q : Six K) (i : Idx) : midMatrix q i i = 0 := by
  fin_cases i <;> rfl

theorem matrix_edge (q : Six K) (hq : q ≠ 0) : ∃ i j, midMatrix q i j ≠ 0 := by
  by_contra h
  push Not at h
  apply hq
  funext k
  fin_cases k
  · exact h 2 3
  · exact h 1 3
  · exact h 1 2
  · exact h 0 3
  · exact h 0 2
  · exact h 0 1

def discriminant (q : Six K) : K :=
  (q 5*q 0 - q 4*q 1 - q 3*q 2)^2 - 4*(q 4*q 2)*(q 3*q 1)

theorem middle_criterion (h₂ : (2 : K) ≠ 0) (q : Six K) (hq : q ≠ 0) :
    Module.finrank K (plane q) =
      if discriminant q ≠ 0 then 4 else if Triangle (midMatrix q) then 3 else 2 := by
  rw [mid_rank]
  have he : (midMatrix q).det = discriminant q := hollow_det _ _ _ _ _ _
  split
  · rename_i h
    apply rank_of_det_ne_zero
    rwa [he]
  · rename_i h
    have hd : (midMatrix q).det = 0 := he.trans (not_not.mp h)
    split
    · rename_i ht
      exact le_antisymm (singular_upper _ hd)
        (triangle_lower h₂ _ (matrix_symm q) (matrix_diag q) ht)
    · rename_i ht
      obtain ⟨i,j,ha⟩ := matrix_edge q hq
      exact by_edge _ (matrix_symm q) (matrix_diag q) hd ht i j ha

#print axioms mid_rank
#print axioms hollow_det
#print axioms singular_upper
#print axioms edge_lower
#print axioms triangle_lower
#print axioms pivot_upper
#print axioms by_edge
#print axioms matrix_symm
#print axioms matrix_diag
#print axioms matrix_edge
#print axioms middle_criterion

end ChebyshevLocal
