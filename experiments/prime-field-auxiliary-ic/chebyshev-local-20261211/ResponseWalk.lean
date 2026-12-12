import ResponseEdges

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
theorem response_walk_compl (u : Finset (TargetBlock h U)) :
    ∀ i j, i ∈ uᶜ → j ∈ uᶜ → i ≠ j →
    (setFlux uᶜ i j < 0 ↔ InteriorWalk (weightMatrix h U) uᶜ i j) := by
  induction u using Finset.induction_on with
  | empty =>
    intro i j _ _ hne
    have hall : ∀ k : TargetBlock h U, k ∈ (∅ : Finset (TargetBlock h U))ᶜ := by simp
    rw [response_full_edge hc hr hu hall hne]
    exact ⟨fun h => .edge h,fun hw => walk_full hw hall⟩
  | @insert a u ha ih =>
    intro i j hi hj hne
    have hn : a ∉ (insert a u)ᶜ := by simp
    have hi' : i ≠ a := fun h => hn (h ▸ hi)
    have hj' : a ≠ j := fun h => hn (h.symm ▸ hj)
    have he : insert a (insert a u)ᶜ = uᶜ := by
      ext k
      by_cases h : k = a
      · subst k
        simp [ha]
      · simp [h]
    have hui : i ∈ uᶜ := he ▸ Finset.mem_insert_of_mem hi
    have huj : j ∈ uᶜ := he ▸ Finset.mem_insert_of_mem hj
    have hua : a ∈ uᶜ := Finset.mem_compl.mpr ha
    rw [response_insert hc hr hu hi hj hne hn,walk_insert hn,he,
      ih i j hui huj hne,ih i a hui hua hi',ih a j hua huj hj']

include hc hr hu in
theorem response_walk (ha : a ∈ s) (hb : b ∈ s) (hne : a ≠ b) :
    setFlux s a b < 0 ↔ InteriorWalk (weightMatrix h U) s a b := by
  have he := response_walk_compl hc hr hu sᶜ a b
  rw [compl_compl] at he
  exact he ha hb hne

include hc hr hu in
theorem response_no_walk (ha : a ∈ s) (hb : b ∈ s) (hne : a ≠ b) :
    setFlux s a b = 0 ↔ ¬ InteriorWalk (weightMatrix h U) s a b := by
  rw [← response_walk hc hr hu ha hb hne,not_lt]
  exact ⟨fun h => h.ge,fun h => le_antisymm (set_flux_nonpos hc hr hu ⟨a,ha⟩ hne) h⟩

#print axioms response_walk_compl
#print axioms response_walk
#print axioms response_no_walk

end Effective
end ChebyshevLocal
