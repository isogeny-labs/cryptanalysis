import ProjectedSizes

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def vertexCommuters (P : FourPerm → Prop) [DecidablePred P] (s : FourPerm) :=
  (univ.filter fun i => P (vertexIndex i) ∧
    ∀ j, vertexIndex i (s j) = s (vertexIndex i j)).card

theorem vertex_commuters (P : FourPerm → Prop) [DecidablePred P]
    (hm : ∀ s, s ∈ H ↔ P s) (h : H) : centralOrder h = vertexCommuters P h.val := by
  let f := fun s : FourPerm => ∀ j, s (h.val j) = h.val (s j)
  have he : ↥(Subgroup.centralizer ({h} : Set H)) ≃
      {i // P (vertexIndex i) ∧ f (vertexIndex i)} := by
    refine Equiv.trans ?_ ((Equiv.subtypeSubtypeEquivSubtypeInter (fun s => s ∈ H) f).trans ?_)
    · apply Equiv.subtypeEquivRight
      intro w
      rw [Subgroup.mem_centralizer_singleton_iff,Subtype.ext_iff,Equiv.ext_iff]
      rfl
    · symm
      exact Equiv.subtypeEquiv (Equiv.ofBijective _ vertex_bijective)
        (fun i => and_congr_left' (hm _).symm)
  rw [centralOrder,Nat.card_congr he,Nat.card_eq_fintype_card,Fintype.card_subtype]
  rfl

theorem klein_order : Nat.card kleinSubgroup = 4 := by
  rw [Nat.card_eq_fintype_card,klein_card]

theorem matching_order : Nat.card matchingSubgroup = 8 := by
  rw [Nat.card_eq_fintype_card,matching_card]

theorem all_vertex_order : Nat.card (⊤ : Subgroup FourPerm) = 24 := by
  rw [Nat.card_congr (Subgroup.topEquiv (G := FourPerm)).toEquiv,
    Nat.card_eq_fintype_card,Fintype.card_perm]
  decide +kernel

theorem klein_vertex_orders (h : KleinPerm) :
    conjSize h = 1 ∧ centralOrder h = 4 := by
  have ht : ∀ i, keepsPairs (vertexIndex i) → vertexCommuters keepsPairs (vertexIndex i) = 4 := by
    decide +kernel
  obtain ⟨i,hi⟩ := vertex_bijective.2 h.val
  have he : centralOrder h = 4 := by
    rw [vertex_commuters keepsPairs klein_mem,← hi]
    exact ht i (hi.symm ▸ (klein_mem _).mp h.property)
  rw [class_formula,he,klein_order]
  decide

set_option maxHeartbeats 3000000 in
theorem matching_vertex_orders (h : MatchingPerm) (hn : h ≠ 1) :
    (conjSize h,centralOrder h) = if h.val = doubleSwap then (1,8) else (2,4) := by
  have ht : ∀ i, preservesFirst (vertexIndex i) → (¬∀ j, vertexIndex i j = j) →
      vertexCommuters preservesFirst (vertexIndex i) =
        if (∀ j, vertexIndex i j = doubleSwap j) then 8 else 4 := by decide +kernel
  obtain ⟨i,hi⟩ := vertex_bijective.2 h.val
  have he : centralOrder h = if h.val = doubleSwap then 8 else 4 := by
    rw [vertex_commuters preservesFirst matching_mem,← hi]
    simp only [Equiv.ext_iff]
    apply ht i (hi.symm ▸ (matching_mem _).mp h.property)
    rw [hi]
    exact fun he => hn (Subtype.ext (Equiv.ext he))
  rw [class_formula,he,matching_order]
  split <;> decide

set_option maxHeartbeats 3000000 in
theorem full_vertex_orders (h : ↥(⊤ : Subgroup FourPerm))
    (hr : vertexRow h.val = 1 ∨ vertexRow h.val = 2) :
    (conjSize h,centralOrder h) = if vertexRow h.val = 1 then (6,4) else (3,8) := by
  have ht : ∀ i, (vertexRow (vertexIndex i) = 1 ∨ vertexRow (vertexIndex i) = 2) →
      vertexCommuters (fun _ => True) (vertexIndex i) =
        if vertexRow (vertexIndex i) = 1 then 4 else 8 := by decide +kernel
  obtain ⟨i,hi⟩ := vertex_bijective.2 h.val
  have he : centralOrder h = if vertexRow h.val = 1 then 4 else 8 := by
    rw [vertex_commuters (fun _ => True) (fun _ => iff_of_true (Subgroup.mem_top _) trivial),← hi]
    exact ht i (hi.symm ▸ hr)
  rw [class_formula,he,all_vertex_order]
  split <;> decide

#print axioms vertex_commuters
#print axioms klein_order
#print axioms matching_order
#print axioms all_vertex_order
#print axioms klein_vertex_orders
#print axioms matching_vertex_orders
#print axioms full_vertex_orders

end Effective
end ChebyshevLocal
