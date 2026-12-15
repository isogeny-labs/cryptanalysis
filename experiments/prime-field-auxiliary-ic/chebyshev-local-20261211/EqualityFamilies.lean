import DeletionEquality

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

theorem determinant_nested (hn : s ⊆ t ∨ t ⊆ s) :
    boundaryDet s * boundaryDet t = boundaryDet (s ∩ t) * boundaryDet (s ∪ t) := by
  rcases hn with hst | hts
  · rw [Finset.inter_eq_left.mpr hst,Finset.union_eq_right.mpr hst]
  · rw [Finset.inter_eq_right.mpr hts,Finset.union_eq_left.mpr hts,mul_comm]

include hc hr hu in
theorem determinant_incomparable (hi : (s ∩ t).Nonempty) (hst : ¬ s ⊆ t) (hts : ¬ t ⊆ s) :
    (s \ t).Nonempty ∧ (t \ s).Nonempty ∧
    ((boundaryDet s * boundaryDet t = boundaryDet (s ∩ t) * boundaryDet (s ∪ t) ∧
      ∀ i ∈ s \ t, ∀ j ∈ t \ s, setFlux (s ∪ t) i j = 0) ∨
     (boundaryDet (s ∩ t) * boundaryDet (s ∪ t) < boundaryDet s * boundaryDet t ∧
      ∃ i ∈ s \ t, ∃ j ∈ t \ s, setFlux (s ∪ t) i j < 0)) := by
  refine ⟨Finset.sdiff_nonempty.mpr hst,Finset.sdiff_nonempty.mpr hts,?_⟩
  rcases (determinant_log_submodular hc hr hu hi).eq_or_lt with h | h
  · exact Or.inl ⟨h.symm,(determinant_equality hc hr hu hi).mp h.symm⟩
  · exact Or.inr ⟨h,(determinant_strict hc hr hu hi).mp h⟩

def DeletionEqualityLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :=
  ∀ (s t : Finset (TargetBlock h U)),
    (s ⊆ t → ∀ a, a ∉ t → (insertPivot s a = insertPivot t a ↔
      ∀ j ∈ t \ s, setFlux (insert a t) a j = 0)) ∧
    ((s ∩ t).Nonempty →
      let x := boundaryDet s * boundaryDet t
      let y := boundaryDet (s ∩ t) * boundaryDet (s ∪ t)
      (x = y ↔ ∀ i ∈ s \ t, ∀ j ∈ t \ s, setFlux (s ∪ t) i j = 0) ∧
      (y < x ↔ ∃ i ∈ s \ t, ∃ j ∈ t \ s, setFlux (s ∪ t) i j < 0))

include hc hr hu in
theorem quotient_deletion_equality : DeletionEqualityLaw h U := by
  intro s t
  exact ⟨fun hst _ ha => insert_pivot_equality hc hr hu hst ha,
    fun hi => ⟨determinant_equality hc hr hu hi,determinant_strict hc hr hu hi⟩⟩

include hc in
theorem small_deletion_equality (D : Subgroup Kˣ) : DeletionEqualityLaw h (smallBlock D) :=
  quotient_deletion_equality hc (small_rule D) (g := 1) (by rw [one_mul,small_order])

include hc in
theorem large_deletion_equality (D : Subgroup Kˣ) : DeletionEqualityLaw h (largeBlock D) :=
  quotient_deletion_equality hc (large_rule D) (large_order D)

#print axioms determinant_nested
#print axioms determinant_incomparable
#print axioms quotient_deletion_equality
#print axioms small_deletion_equality
#print axioms large_deletion_equality

end Effective
end ChebyshevLocal
