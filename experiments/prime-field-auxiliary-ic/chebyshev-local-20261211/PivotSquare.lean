import PivotMonotone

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

variable {s t : Finset (TargetBlock h U)} {a b : TargetBlock h U}

variable (ha : a ∉ s) (hb : b ∉ s) (hne : a ≠ b)

include hc hr hu hb hne in
theorem pivot_increment :
    insertPivot (insert a s) b * (insertPivot (insert b s) a - insertPivot s a) =
      (setFlux (insert b (insert a s)) a b)^2 := by
  have hn : b ∉ insert a s := by simp [hne.symm,hb]
  have he := flux_single_update hc hr hu (p := fun i => i ∈ insert a s)
    (q := fun i => i ∈ insert b (insert a s)) (mem_insert_self a s)
    (fun _ hi => mem_insert_of_mem hi) (mem_insert_self b _) hn
    (fun _ hi hi' => (mem_insert.mp hi).resolve_right hi')
  have hpos := insert_pivot_positive hc hr hu (Finset.insert_nonempty a s) hn
  have hentry := congrArg (fun M => M a a) he
  change setFlux (insert b (insert a s)) a a - insertPivot s a =
    setFlux (insert b (insert a s)) a b *
      (setFlux (insert b (insert a s)) a b / insertPivot (insert a s) b) at hentry
  rw [← mul_div_assoc,← sq,eq_div_iff hpos.ne'] at hentry
  rw [mul_comm]
  unfold insertPivot
  rw [Finset.insert_comm a b]
  exact hentry

include hc hr hu ha hb hne in
theorem determinant_square :
    boundaryDet (insert a s) * boundaryDet (insert b s) -
      boundaryDet s * boundaryDet (insert b (insert a s)) =
      (boundaryDet (insert b (insert a s)) * setFlux (insert b (insert a s)) a b)^2 := by
  have hn : b ∉ insert a s := by simp [hne.symm,hb]
  have hm : a ∉ insert b s := by simp [hne,ha]
  have he := boundary_det_insert hc hr hu hm
  rw [Finset.insert_comm a b] at he
  rw [boundary_det_insert hc hr hu ha,boundary_det_insert hc hr hu hn,he,mul_pow,
    ← pivot_increment hc hr hu hb hne]
  ring

include hc hr hu ha hb hne in
theorem determinant_square_equality :
    boundaryDet (insert a s) * boundaryDet (insert b s) =
      boundaryDet s * boundaryDet (insert b (insert a s)) ↔
      setFlux (insert b (insert a s)) a b = 0 := by
  have hn := (boundary_det_positive hc hr hu (Finset.insert_nonempty b (insert a s))).ne'
  rw [← sub_eq_zero,determinant_square hc hr hu ha hb hne,sq_eq_zero_iff,
    mul_eq_zero,or_iff_right hn]

#print axioms pivot_increment
#print axioms determinant_square
#print axioms determinant_square_equality

end Effective
end ChebyshevLocal
