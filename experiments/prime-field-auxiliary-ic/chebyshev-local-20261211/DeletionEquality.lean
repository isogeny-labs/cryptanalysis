import EqualityStep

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

include hc hr hu in
theorem common_equality (hs : s.Nonempty) (hst : s ⊆ t)
    (u : Finset (TargetBlock h U)) (hd : Disjoint u t) :
    boundaryDet s * boundaryDet (t ∪ u) = boundaryDet (s ∪ u) * boundaryDet t ↔
      ∀ i ∈ u, ∀ j ∈ t \ s, setFlux (t ∪ u) i j = 0 := by
  induction u using Finset.induction_on with
  | empty => simp
  | @insert a u hau ih =>
    obtain ⟨hat,hut⟩ := Finset.disjoint_insert_left.mp hd
    have hn : a ∉ t ∪ u := by simp [hat,hau]
    have ht : (t ∪ u).Nonempty := (hs.mono hst).mono Finset.subset_union_left
    have sub := Finset.union_subset_union hst (Finset.Subset.refl u)
    have hdiff : (t ∪ u) \ (s ∪ u) = t \ s := by
      ext i
      simp only [Finset.mem_sdiff,Finset.mem_union]
      have hi : i ∈ u → i ∉ t := fun h => Finset.disjoint_left.mp hut h
      tauto
    rw [Finset.union_insert,Finset.union_insert,common_equality_step hc hr hu hs hst u hut hn,
      ih hut,insert_pivot_equality hc hr hu sub hn,hdiff]
    constructor
    · rintro ⟨prev,fresh⟩ i hi j hj
      rcases Finset.mem_insert.mp hi with rfl | hi
      · exact fresh j hj
      · rw [set_flux_unchanged hc hr hu ht hn j (fresh j hj) i]
        exact prev i hi j hj
    · intro hz
      have fresh := hz a (Finset.mem_insert_self a u)
      refine ⟨?_,fresh⟩
      intro i hi j hj
      rw [← set_flux_unchanged hc hr hu ht hn j (fresh j hj) i]
      exact hz i (Finset.mem_insert_of_mem hi) j hj

include hc hr hu in
theorem determinant_equality (hi : (s ∩ t).Nonempty) :
    boundaryDet s * boundaryDet t = boundaryDet (s ∩ t) * boundaryDet (s ∪ t) ↔
      ∀ i ∈ s \ t, ∀ j ∈ t \ s, setFlux (s ∪ t) i j = 0 := by
  have he := common_equality hc hr hu hi Finset.inter_subset_right (s \ t) Finset.sdiff_disjoint
  have h1 : t ∪ (s \ t) = s ∪ t := by
    ext i
    simp only [Finset.mem_union,Finset.mem_sdiff]
    tauto
  have h2 : (s ∩ t) ∪ (s \ t) = s := by
    ext i
    simp only [Finset.mem_union,Finset.mem_sdiff,Finset.mem_inter]
    tauto
  have h3 : t \ (s ∩ t) = t \ s := by
    ext i
    simp only [Finset.mem_sdiff,Finset.mem_inter]
    tauto
  rwa [h1,h2,h3,eq_comm] at he

include hc hr hu in
theorem determinant_strict (hi : (s ∩ t).Nonempty) :
    boundaryDet (s ∩ t) * boundaryDet (s ∪ t) < boundaryDet s * boundaryDet t ↔
      ∃ i ∈ s \ t, ∃ j ∈ t \ s, setFlux (s ∪ t) i j < 0 := by
  constructor
  · intro hlt
    have hz := mt (determinant_equality hc hr hu hi).mpr hlt.ne'
    push Not at hz
    obtain ⟨i,hi',j,hj,hn⟩ := hz
    have hne : i ≠ j := by
      rintro rfl
      exact (Finset.mem_sdiff.mp hi').2 (Finset.mem_sdiff.mp hj).1
    have hu' : (s ∪ t).Nonempty :=
      (hi.mono Finset.inter_subset_left).mono Finset.subset_union_left
    exact ⟨i,hi',j,hj,lt_of_le_of_ne (set_flux_nonpos hc hr hu hu' hne) hn⟩
  · rintro ⟨i,hi',j,hj,hneg⟩
    apply lt_of_le_of_ne (determinant_log_submodular hc hr hu hi)
    intro he
    exact hneg.ne ((determinant_equality hc hr hu hi).mp he.symm i hi' j hj)

#print axioms common_equality
#print axioms determinant_equality
#print axioms determinant_strict

end Effective
end ChebyshevLocal
