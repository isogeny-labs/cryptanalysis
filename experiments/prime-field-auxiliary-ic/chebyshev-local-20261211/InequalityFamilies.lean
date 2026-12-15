import DeletionInequality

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

def DeletionInequalityLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :=
  (∀ (s t : Finset (TargetBlock h U)), s ⊆ t → ∀ a, insertPivot s a ≤ insertPivot t a) ∧
  (∀ (s : Finset (TargetBlock h U)) (a b : TargetBlock h U), a ∉ s → b ∉ s → a ≠ b →
    let r := insert b (insert a s)
    let x := boundaryDet (insert a s) * boundaryDet (insert b s)
    let y := boundaryDet s * boundaryDet r
    x - y = (boundaryDet r * setFlux r a b)^2 ∧
    (x = y ↔ setFlux r a b = 0)) ∧
  (∀ (s t : Finset (TargetBlock h U)), (s ∩ t).Nonempty →
    boundaryDet (s ∩ t) * boundaryDet (s ∪ t) ≤ boundaryDet s * boundaryDet t)

include hc hr hu in
theorem quotient_deletion_inequality : DeletionInequalityLaw h U := by
  refine ⟨fun _ _ hst => insert_pivot_monotone hc hr hu hst,?_,
    fun _ _ hi => determinant_log_submodular hc hr hu hi⟩
  intro s a b ha hb hne
  exact ⟨determinant_square hc hr hu ha hb hne,
    determinant_square_equality hc hr hu ha hb hne⟩

include hc in
theorem small_deletion_inequality (D : Subgroup Kˣ) :
    DeletionInequalityLaw h (smallBlock D) :=
  quotient_deletion_inequality hc (small_rule D) (g := 1) (by rw [one_mul,small_order])

include hc in
theorem large_deletion_inequality (D : Subgroup Kˣ) :
    DeletionInequalityLaw h (largeBlock D) :=
  quotient_deletion_inequality hc (large_rule D) (large_order D)

#print axioms quotient_deletion_inequality
#print axioms small_deletion_inequality
#print axioms large_deletion_inequality

end Effective
end ChebyshevLocal
